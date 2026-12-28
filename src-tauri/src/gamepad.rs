//! Controller support (Xbox, PlayStation, Switch Pro and generic pads via gilrs).
//!
//! A background thread reads every connected pad and turns its input into
//! high-level UI actions ("up", "confirm", "back"...) emitted to the frontend
//! as `gamepad-action` events. Navigation is only forwarded while the Kuro
//! window has focus, so playing a game with the pad never clicks around in the
//! launcher. The "home" shortcut (Guide button, or View + Menu held together)
//! brings Kuro to the front from anywhere.

use std::sync::atomic::{AtomicBool, Ordering};
use std::sync::Mutex;
use std::time::{Duration, Instant};

use gilrs::{Axis, Button, EventType, Gilrs};
use serde::Serialize;
use tauri::{AppHandle, Emitter, Manager};

static ENABLED: AtomicBool = AtomicBool::new(true);
static HOME_SHORTCUT: AtomicBool = AtomicBool::new(true);
static CONNECTED: AtomicBool = AtomicBool::new(false);

/// The pad used last, for the button hints on screen.
static KIND: Mutex<Option<PadKind>> = Mutex::new(None);

const STICK_THRESHOLD: f32 = 0.55;
const REPEAT_DELAY: Duration = Duration::from_millis(380);
const REPEAT_RATE: Duration = Duration::from_millis(140);

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize)]
#[serde(rename_all = "snake_case")]
pub enum PadAction {
    Up,
    Down,
    Left,
    Right,
    Confirm,
    Back,
    Favorite,
    Secondary,
    PrevTab,
    NextTab,
    Menu,
    Home,
}

/// Which letters or shapes are printed on the buttons.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize)]
#[serde(rename_all = "snake_case")]
pub enum PadKind {
    /// A B X Y, also for pads of other brands: nearly all copy this layout.
    Xbox,
    Playstation,
    Nintendo,
}

/// By USB vendor, else by the name the system gives the pad.
fn pad_kind(vendor: Option<u16>, name: &str) -> PadKind {
    let name = name.to_ascii_lowercase();
    let has = |words: &[&str]| words.iter().any(|w| name.contains(w));
    match vendor {
        Some(0x054c) => PadKind::Playstation,
        Some(0x057e) => PadKind::Nintendo,
        Some(0x045e) => PadKind::Xbox,
        // "Wireless Controller" alone is what a DualShock 4 calls itself.
        _ if name == "wireless controller" || has(&["dualsense", "dualshock", "playstation", "ps3", "ps4", "ps5"]) => {
            PadKind::Playstation
        }
        _ if has(&["nintendo", "joy-con", "switch pro"]) => PadKind::Nintendo,
        _ => PadKind::Xbox,
    }
}

pub fn kind() -> Option<PadKind> {
    *KIND.lock().unwrap_or_else(|e| e.into_inner())
}

fn set_kind(app: &AppHandle, kind: Option<PadKind>) {
    let mut current = KIND.lock().unwrap_or_else(|e| e.into_inner());
    if *current != kind {
        *current = kind;
        let _ = app.emit("gamepad-kind", kind);
    }
}

fn kind_of(pad: gilrs::Gamepad) -> PadKind {
    pad_kind(pad.vendor_id(), pad.os_name())
}

#[derive(Debug, Clone, Serialize)]
struct PadEventPayload {
    action: PadAction,
    /// True for auto-repeat while a direction is held.
    repeat: bool,
}

pub fn apply_settings(enabled: bool, home_shortcut: bool) {
    ENABLED.store(enabled, Ordering::Relaxed);
    HOME_SHORTCUT.store(home_shortcut, Ordering::Relaxed);
}

pub fn is_connected() -> bool {
    CONNECTED.load(Ordering::Relaxed)
}

/// Maps a button press to a UI action (None for buttons handled elsewhere).
pub fn button_action(button: Button) -> Option<PadAction> {
    Some(match button {
        Button::DPadUp => PadAction::Up,
        Button::DPadDown => PadAction::Down,
        Button::DPadLeft => PadAction::Left,
        Button::DPadRight => PadAction::Right,
        Button::South => PadAction::Confirm,
        Button::East => PadAction::Back,
        Button::North => PadAction::Favorite,
        Button::West => PadAction::Secondary,
        Button::LeftTrigger => PadAction::PrevTab,
        Button::RightTrigger => PadAction::NextTab,
        Button::Start => PadAction::Menu,
        Button::Mode => PadAction::Home,
        _ => return None,
    })
}

/// Direction of the left stick, if pushed past the threshold.
/// gilrs reports Y as positive when pushed up.
pub fn stick_direction(x: f32, y: f32) -> Option<PadAction> {
    if x.abs() < STICK_THRESHOLD && y.abs() < STICK_THRESHOLD {
        return None;
    }
    Some(if x.abs() > y.abs() {
        if x > 0.0 {
            PadAction::Right
        } else {
            PadAction::Left
        }
    } else if y > 0.0 {
        PadAction::Up
    } else {
        PadAction::Down
    })
}

fn is_direction(a: PadAction) -> bool {
    matches!(a, PadAction::Up | PadAction::Down | PadAction::Left | PadAction::Right)
}

fn main_window_focused(app: &AppHandle) -> bool {
    app.get_webview_window("main")
        .and_then(|w| w.is_focused().ok())
        .unwrap_or(false)
}

fn bring_to_front(app: &AppHandle) {
    if let Some(w) = app.get_webview_window("main") {
        let _ = w.unminimize();
        let _ = w.show();
        let _ = w.set_focus();
    }
}

fn emit(app: &AppHandle, action: PadAction, repeat: bool) {
    if action == PadAction::Home {
        if HOME_SHORTCUT.load(Ordering::Relaxed) {
            bring_to_front(app);
            let _ = app.emit("gamepad-action", PadEventPayload { action, repeat });
        }
        return;
    }
    if main_window_focused(app) {
        let _ = app.emit("gamepad-action", PadEventPayload { action, repeat });
    }
}

pub fn start_gamepad_thread(app: AppHandle) {
    std::thread::spawn(move || {
        let mut gilrs = match Gilrs::new() {
            Ok(g) => g,
            Err(gilrs::Error::NotImplemented(g)) => g,
            Err(e) => {
                eprintln!("[gamepad] unavailable: {e}");
                return;
            }
        };
        CONNECTED.store(gilrs.gamepads().next().is_some(), Ordering::Relaxed);
        set_kind(&app, gilrs.gamepads().next().map(|(_, pad)| kind_of(pad)));

        // Held direction (d-pad or stick) and when it should repeat next.
        let mut held: Option<(PadAction, Instant)> = None;
        let mut stick = (0.0f32, 0.0f32);
        let mut select_down = false;
        let mut start_down = false;

        loop {
            // An event wakes it at once. The short wait is only to repeat a held direction.
            let wait = if held.is_some() { Duration::from_millis(50) } else { Duration::from_secs(5) };
            let event = gilrs.next_event_blocking(Some(wait));

            if let Some(ev) = event {
                // Kept up to date with navigation off too: Settings shows it.
                if matches!(ev.event, EventType::Connected | EventType::Disconnected) {
                    CONNECTED.store(gilrs.gamepads().next().is_some(), Ordering::Relaxed);
                    let _ = app.emit("gamepad-connection", is_connected());
                    set_kind(&app, gilrs.gamepads().next().map(|(_, pad)| kind_of(pad)));
                }
                if !ENABLED.load(Ordering::Relaxed) {
                    continue;
                }
                match ev.event {
                    EventType::ButtonPressed(button, _) => {
                        // Several pads: the hints follow the one in use.
                        set_kind(&app, Some(kind_of(gilrs.gamepad(ev.id))));
                        match button {
                            Button::Select => select_down = true,
                            Button::Start => start_down = true,
                            _ => {}
                        }
                        // View + Menu together = home shortcut (Xbox pads on
                        // Windows do not expose the Guide button).
                        if select_down && start_down {
                            emit(&app, PadAction::Home, false);
                            continue;
                        }
                        if let Some(action) = button_action(button) {
                            emit(&app, action, false);
                            if is_direction(action) {
                                held = Some((action, Instant::now() + REPEAT_DELAY));
                            }
                        }
                    }
                    EventType::ButtonReleased(button, _) => {
                        match button {
                            Button::Select => select_down = false,
                            Button::Start => start_down = false,
                            _ => {}
                        }
                        if let (Some(action), Some((h, _))) = (button_action(button), held) {
                            if action == h {
                                held = None;
                            }
                        }
                    }
                    EventType::AxisChanged(axis, value, _) => {
                        let before = stick_direction(stick.0, stick.1);
                        match axis {
                            Axis::LeftStickX => stick.0 = value,
                            Axis::LeftStickY => stick.1 = value,
                            _ => continue,
                        }
                        let after = stick_direction(stick.0, stick.1);
                        if after != before {
                            match after {
                                Some(dir) => {
                                    emit(&app, dir, false);
                                    held = Some((dir, Instant::now() + REPEAT_DELAY));
                                }
                                None => held = None,
                            }
                        }
                    }
                    _ => {}
                }
            }

            if let Some((dir, next)) = held {
                if Instant::now() >= next && ENABLED.load(Ordering::Relaxed) {
                    emit(&app, dir, true);
                    held = Some((dir, Instant::now() + REPEAT_RATE));
                }
            }
        }
    });
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn maps_buttons_and_stick() {
        assert_eq!(button_action(Button::South), Some(PadAction::Confirm));
        assert_eq!(button_action(Button::East), Some(PadAction::Back));
        assert_eq!(button_action(Button::RightTrigger), Some(PadAction::NextTab));
        assert_eq!(button_action(Button::Select), None);
        assert_eq!(stick_direction(0.1, 0.2), None);
        assert_eq!(stick_direction(0.9, 0.3), Some(PadAction::Right));
        assert_eq!(stick_direction(-0.2, 0.8), Some(PadAction::Up));
        assert_eq!(stick_direction(0.1, -0.7), Some(PadAction::Down));
    }

    #[test]
    fn pads_are_told_apart() {
        assert_eq!(pad_kind(Some(0x054c), "Wireless Controller"), PadKind::Playstation);
        assert_eq!(pad_kind(None, "Wireless Controller"), PadKind::Playstation);
        assert_eq!(pad_kind(None, "Xbox Wireless Controller"), PadKind::Xbox);
        assert_eq!(pad_kind(None, "Sony Interactive Entertainment DualSense Wireless Controller"), PadKind::Playstation);
        assert_eq!(pad_kind(Some(0x057e), "Pro Controller"), PadKind::Nintendo);
        assert_eq!(pad_kind(Some(0x2dc8), "8BitDo Ultimate"), PadKind::Xbox);
        assert_eq!(serde_json::to_string(&Some(PadKind::Playstation)).unwrap(), r#""playstation""#);
    }

    #[test]
    fn payload_serializes_snake_case() {
        let json = serde_json::to_string(&PadEventPayload {
            action: PadAction::NextTab,
            repeat: false,
        })
        .unwrap();
        assert_eq!(json, r#"{"action":"next_tab","repeat":false}"#);
    }
}
