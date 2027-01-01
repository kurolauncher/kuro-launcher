//! Small Windows tasks done through the system's own functions. Doing them with
//! a hidden PowerShell or cmd is what malware does: antivirus programs flag it.

use std::ffi::c_void;
use std::path::Path;
use std::time::Duration;

use windows::core::{w, GUID, PCWSTR, PWSTR};
use windows::Win32::Foundation::{CloseHandle, GlobalFree, HANDLE, HWND, POINT, WAIT_OBJECT_0};
use windows::Win32::Security::Cryptography::{CertGetNameStringW, CERT_NAME_SIMPLE_DISPLAY_TYPE};
use windows::Win32::Security::WinTrust::{
    WTHelperGetProvCertFromChain, WTHelperGetProvSignerFromChain, WTHelperProvDataFromStateData, WinVerifyTrust,
    WINTRUST_ACTION_GENERIC_VERIFY_V2, WINTRUST_DATA, WINTRUST_DATA_0, WINTRUST_FILE_INFO, WTD_CHOICE_FILE,
    WTD_REVOKE_NONE, WTD_STATEACTION_CLOSE, WTD_STATEACTION_VERIFY, WTD_UI_NONE,
};
use windows::Win32::Storage::FileSystem::{GetFileVersionInfoSizeW, GetFileVersionInfoW, VerQueryValueW, VS_FIXEDFILEINFO};
use windows::Win32::System::DataExchange::{CloseClipboard, EmptyClipboard, OpenClipboard, SetClipboardData};
use windows::Win32::System::Memory::{GlobalAlloc, GlobalLock, GlobalUnlock, GMEM_MOVEABLE};
use windows::Win32::System::Threading::WaitForSingleObject;
use windows::Win32::UI::Shell::{ShellExecuteExW, DROPFILES, SEE_MASK_NOASYNC, SEE_MASK_NOCLOSEPROCESS, SHELLEXECUTEINFOW};
use windows::Win32::UI::WindowsAndMessaging::{SW_SHOWMINNOACTIVE, SW_SHOWNORMAL};

fn wide(text: &str) -> Vec<u16> {
    text.encode_utf16().chain([0]).collect()
}

/// A program started by `shell_run`.
pub struct Process(HANDLE);

impl Process {
    /// True once it has exited.
    pub fn wait(&self, timeout: Duration) -> bool {
        unsafe { WaitForSingleObject(self.0, timeout.as_millis().min(u128::from(u32::MAX - 1)) as u32) == WAIT_OBJECT_0 }
    }
}

impl Drop for Process {
    fn drop(&mut self) {
        unsafe {
            let _ = CloseHandle(self.0);
        }
    }
}

/// Starts a program like a double-click: Windows asks for administrator rights
/// if the program needs them, or always with `admin`. `args` is passed as is.
/// None when Windows gives no process to follow. An error when refused.
pub fn shell_run(program: &str, args: &str, dir: Option<&Path>, admin: bool) -> Result<Option<Process>, String> {
    shell_run_as(program, args, dir, admin, admin)
}

/// `quiet`: minimized, and without taking the keyboard from the window in use.
pub fn shell_run_as(program: &str, args: &str, dir: Option<&Path>, admin: bool, quiet: bool) -> Result<Option<Process>, String> {
    let (file, params) = (wide(program), wide(args));
    let dir = dir.map(|d| wide(&d.to_string_lossy()));
    let mut info = SHELLEXECUTEINFOW {
        cbSize: std::mem::size_of::<SHELLEXECUTEINFOW>() as u32,
        fMask: SEE_MASK_NOCLOSEPROCESS | SEE_MASK_NOASYNC,
        lpVerb: if admin { w!("runas") } else { w!("open") },
        lpFile: PCWSTR(file.as_ptr()),
        lpParameters: PCWSTR(params.as_ptr()),
        lpDirectory: dir.as_ref().map_or(PCWSTR::null(), |d| PCWSTR(d.as_ptr())),
        nShow: if quiet { SW_SHOWMINNOACTIVE.0 } else { SW_SHOWNORMAL.0 },
        ..Default::default()
    };
    unsafe { ShellExecuteExW(&mut info) }.map_err(|e| e.message())?;
    Ok((!info.hProcess.is_invalid()).then_some(Process(info.hProcess)))
}

/// Splits an uninstall command from the registry into program and arguments:
/// `"C:\a b\uninstall.exe" /X`, or the same without quotes.
pub fn split_command(command: &str) -> (String, String) {
    let command = command.trim();
    if let Some((program, args)) = command.strip_prefix('"').and_then(|rest| rest.split_once('"')) {
        return (program.to_string(), args.trim().to_string());
    }
    let end = command.to_ascii_lowercase().find(".exe").map_or(command.len(), |i| i + 4);
    (command[..end].to_string(), command[end..].trim().to_string())
}

const CF_UNICODETEXT: u32 = 13;
const CF_HDROP: u32 = 15;

fn set_clipboard(format: u32, bytes: &[u8]) -> Result<(), String> {
    unsafe {
        // Another program can hold the clipboard for a moment.
        let mut opened = OpenClipboard(HWND::default());
        for _ in 0..10 {
            if opened.is_ok() {
                break;
            }
            std::thread::sleep(Duration::from_millis(30));
            opened = OpenClipboard(HWND::default());
        }
        opened.map_err(|e| e.message())?;
        let put = || -> windows::core::Result<()> {
            EmptyClipboard()?;
            let memory = GlobalAlloc(GMEM_MOVEABLE, bytes.len())?;
            let target = GlobalLock(memory);
            if target.is_null() {
                let _ = GlobalFree(memory);
                return Err(windows::core::Error::from_win32());
            }
            std::ptr::copy_nonoverlapping(bytes.as_ptr(), target.cast::<u8>(), bytes.len());
            let _ = GlobalUnlock(memory);
            // Windows owns the memory from here, unless it refused it.
            if let Err(e) = SetClipboardData(format, HANDLE(memory.0)) {
                let _ = GlobalFree(memory);
                return Err(e);
            }
            Ok(())
        };
        let result = put();
        let _ = CloseClipboard();
        result.map_err(|e| e.message())
    }
}

fn utf16_bytes(text: &[u16]) -> Vec<u8> {
    text.iter().flat_map(|c| c.to_le_bytes()).collect()
}

pub fn copy_text(text: &str) -> Result<(), String> {
    set_clipboard(CF_UNICODETEXT, &utf16_bytes(&wide(text)))
}

/// Header, then the path, then an empty one: what Explorer puts there on Ctrl+C.
fn file_drop(path: &str) -> Vec<u8> {
    let header = DROPFILES {
        pFiles: std::mem::size_of::<DROPFILES>() as u32,
        pt: POINT::default(),
        fNC: false.into(),
        fWide: true.into(),
    };
    let mut bytes =
        unsafe { std::slice::from_raw_parts((&raw const header).cast::<u8>(), std::mem::size_of::<DROPFILES>()) }.to_vec();
    bytes.extend(utf16_bytes(&wide(path)));
    bytes.extend([0, 0]);
    bytes
}

/// Copies the file itself, ready to paste in Discord or a folder.
pub fn copy_file(path: &str) -> Result<(), String> {
    set_clipboard(CF_HDROP, &file_drop(path))
}

/// "310.2.1.0", from the file's properties.
pub fn file_version(path: &Path) -> Option<String> {
    let file = wide(&path.to_string_lossy());
    unsafe {
        let size = GetFileVersionInfoSizeW(PCWSTR(file.as_ptr()), None);
        if size == 0 {
            return None;
        }
        let mut data = vec![0u8; size as usize];
        GetFileVersionInfoW(PCWSTR(file.as_ptr()), 0, size, data.as_mut_ptr().cast()).ok()?;
        let mut info: *mut c_void = std::ptr::null_mut();
        let mut len = 0u32;
        let found = VerQueryValueW(data.as_ptr().cast(), w!("\\"), &mut info, &mut len).as_bool();
        if !found || info.is_null() || (len as usize) < std::mem::size_of::<VS_FIXEDFILEINFO>() {
            return None;
        }
        let v = std::ptr::read_unaligned(info.cast::<VS_FIXEDFILEINFO>());
        let (ms, ls) = (v.dwFileVersionMS, v.dwFileVersionLS);
        Some(format!("{}.{}.{}.{}", ms >> 16, ms & 0xffff, ls >> 16, ls & 0xffff))
    }
}

/// (what it is, who made it), from the file's properties.
pub fn file_texts(path: &Path) -> Option<(String, String)> {
    let file = wide(&path.to_string_lossy());
    unsafe {
        let size = GetFileVersionInfoSizeW(PCWSTR(file.as_ptr()), None);
        if size == 0 {
            return None;
        }
        let mut data = vec![0u8; size as usize];
        GetFileVersionInfoW(PCWSTR(file.as_ptr()), 0, size, data.as_mut_ptr().cast()).ok()?;
        let query = |what: &str| -> Option<(*const c_void, usize)> {
            let (mut found, mut len) = (std::ptr::null_mut::<c_void>(), 0u32);
            let what = wide(what);
            let ok = VerQueryValueW(data.as_ptr().cast(), PCWSTR(what.as_ptr()), &mut found, &mut len).as_bool();
            (ok && !found.is_null() && len > 0).then_some((found.cast_const(), len as usize))
        };
        let (lang, _) = query(r"\VarFileInfo\Translation").filter(|(_, len)| *len >= 4)?;
        let [lang, page] = std::ptr::read_unaligned(lang.cast::<[u16; 2]>());
        let text = |name: &str| {
            let (at, len) = query(&format!(r"\StringFileInfo\{lang:04x}{page:04x}\{name}"))?;
            let text = std::slice::from_raw_parts(at.cast::<u16>(), len);
            let text = String::from_utf16_lossy(text);
            Some(text.trim_end_matches('\0').trim().to_string()).filter(|t| !t.is_empty())
        };
        // Some leave the description empty or write the name of the file there.
        let name = text("FileDescription").filter(|d| !d.to_lowercase().ends_with(".exe")).or_else(|| text("ProductName"));
        Some((name.unwrap_or_default(), text("CompanyName").unwrap_or_default()))
    }
}

/// Who signed a file, when its signature is valid.
pub fn file_signer(path: &Path) -> Option<String> {
    let file_name = wide(&path.to_string_lossy());
    let mut file = WINTRUST_FILE_INFO {
        cbStruct: std::mem::size_of::<WINTRUST_FILE_INFO>() as u32,
        pcwszFilePath: PCWSTR(file_name.as_ptr()),
        ..Default::default()
    };
    let mut data = WINTRUST_DATA {
        cbStruct: std::mem::size_of::<WINTRUST_DATA>() as u32,
        dwUIChoice: WTD_UI_NONE,
        fdwRevocationChecks: WTD_REVOKE_NONE,
        dwUnionChoice: WTD_CHOICE_FILE,
        Anonymous: WINTRUST_DATA_0 { pFile: &mut file },
        dwStateAction: WTD_STATEACTION_VERIFY,
        ..Default::default()
    };
    let mut action: GUID = WINTRUST_ACTION_GENERIC_VERIFY_V2;
    unsafe {
        let valid = WinVerifyTrust(HWND::default(), &mut action, (&raw mut data).cast()) == 0;
        let signer = valid.then(|| signer_name(data.hWVTStateData)).flatten();
        data.dwStateAction = WTD_STATEACTION_CLOSE;
        WinVerifyTrust(HWND::default(), &mut action, (&raw mut data).cast());
        signer
    }
}

/// Only with the state of a successful WinVerifyTrust, before it is closed.
unsafe fn signer_name(state: HANDLE) -> Option<String> {
    unsafe {
        let provider = WTHelperProvDataFromStateData(state);
        if provider.is_null() {
            return None;
        }
        let signer = WTHelperGetProvSignerFromChain(provider, 0, false, 0);
        if signer.is_null() {
            return None;
        }
        let cert = WTHelperGetProvCertFromChain(signer, 0);
        if cert.is_null() || (*cert).pCert.is_null() {
            return None;
        }
        let mut name = [0u16; 256];
        let len = CertGetNameStringW((*cert).pCert, CERT_NAME_SIMPLE_DISPLAY_TYPE, 0, None, Some(&mut name));
        // The length counts the final zero.
        (len > 1).then(|| PWSTR(name.as_mut_ptr()).to_string().ok()).flatten()
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn splits_uninstall_commands() {
        let split = |c: &str| split_command(c);
        assert_eq!(split(r#""C:\Kuro app\uninstall.exe" /S"#), (r"C:\Kuro app\uninstall.exe".into(), "/S".into()));
        assert_eq!(split(r#""C:\Kuro\uninstall.exe""#), (r"C:\Kuro\uninstall.exe".into(), String::new()));
        assert_eq!(split("MsiExec.exe /X{ABC}"), ("MsiExec.exe".into(), "/X{ABC}".into()));
        assert_eq!(split(r"C:\My Apps\un.exe /a"), (r"C:\My Apps\un.exe".into(), "/a".into()));
    }

    #[test]
    fn file_drop_layout() {
        let bytes = file_drop("C:\\a");
        assert_eq!(&bytes[..4], &20u32.to_le_bytes());
        assert_eq!(bytes.len(), 20 + 5 * 2 + 2);
        assert_eq!(&bytes[20..22], &[b'C', 0]);
        assert_eq!(&bytes[bytes.len() - 4..], &[0; 4]);
    }

    #[test]
    fn reads_versions_and_signers() {
        let system = std::env::var("SystemRoot").unwrap();
        let version = file_version(&Path::new(&system).join(r"System32\kernel32.dll")).unwrap();
        assert_eq!(version.split('.').filter(|n| n.parse::<u32>().is_ok()).count(), 4, "{version}");
        let (name, company) = file_texts(&Path::new(&system).join(r"explorer.exe")).unwrap();
        assert!(!name.is_empty() && company.contains("Microsoft"), "{name} {company}");
        // This test program has neither.
        let own = std::env::current_exe().unwrap();
        assert_eq!(file_signer(&own), None);
        assert_eq!(file_version(Path::new("nope.dll")), None);
    }

    /// PresentMon, when the FPS test already downloaded it on this PC.
    #[test]
    #[ignore]
    fn signer_real() {
        let exe = Path::new(&std::env::var("APPDATA").unwrap()).join(r"com.personal.steamlauncher\tools\PresentMon-2.6.1-x64.exe");
        println!("{:?} {:?}", file_signer(&exe), file_version(&exe));
        assert!(file_signer(&exe).unwrap().contains("Intel"));
    }
}
