import { useState } from "react";
import { open, save } from "@tauri-apps/plugin-dialog";
import { Download, Upload } from "./icons";
import { askConfirm } from "./ConfirmDialog";
import { api } from "../lib/tauri";
import { useI18n } from "../lib/i18n";

/** Choices kept by the window itself. A list: plugins also store things here, some private. */
const INTERFACE_KEYS = [
  "kuro_ui_design",
  "kuro_home_sort",
  "kuro_library_view",
  "kuro_library_grouped",
  "kuro_show_uninstalled_steam",
  "kuro.friendsDockCollapsed",
];

export function SettingsBackupRow() {
  const { pick } = useI18n();
  const [busy, setBusy] = useState(false);
  const [message, setMessage] = useState("");
  const filters = [{ name: "Kuro", extensions: ["json"] }];

  const run = async (work: () => Promise<string | null>) => {
    setBusy(true);
    setMessage("");
    try {
      setMessage((await work()) ?? "");
    } catch (e) {
      setMessage(String(e));
    } finally {
      setBusy(false);
    }
  };

  const exportFile = () =>
    run(async () => {
      const path = await save({ defaultPath: "kuro-sauvegarde.json", filters });
      if (!path) return null;
      const kept = INTERFACE_KEYS.flatMap((k) => {
        const value = localStorage.getItem(k);
        return value === null ? [] : [[k, value] as const];
      });
      await api.exportSettingsBackup(path, Object.fromEntries(kept));
      return pick("Sauvegarde enregistrée", "Backup saved", "Copia guardada", "Sicherung gespeichert", "Zapisano kopię");
    });

  const importFile = () =>
    run(async () => {
      const path = await open({ multiple: false, filters });
      if (typeof path !== "string") return null;
      const ok = await askConfirm({
        title: pick("Restaurer cette sauvegarde ?", "Restore this backup?", "¿Restaurar esta copia?", "Diese Sicherung wiederherstellen?", "Przywrócić tę kopię?"),
        text: pick(
          "Elle remplace tes réglages, collections, jeux ajoutés et temps de jeu actuels, puis Kuro redémarre. N'ouvre qu'un fichier que tu as créé toi-même.",
          "It replaces your current settings, collections, added games and playtime, then Kuro restarts. Only open a file you made yourself.",
          "Reemplaza tus ajustes, colecciones, juegos añadidos y tiempo de juego actuales, y Kuro se reinicia. Abre solo un archivo creado por ti.",
          "Sie ersetzt deine aktuellen Einstellungen, Sammlungen, hinzugefügten Spiele und Spielzeiten, dann startet Kuro neu. Öffne nur eine selbst erstellte Datei.",
          "Zastąpi obecne ustawienia, kolekcje, dodane gry i czas gry, po czym Kuro uruchomi się ponownie. Otwieraj tylko plik utworzony przez siebie."
        ),
        action: pick("Restaurer", "Restore", "Restaurar", "Wiederherstellen", "Przywróć"),
        danger: true,
      });
      if (!ok) return null;
      const { interface: kept } = await api.importSettingsBackup(path);
      for (const k of INTERFACE_KEYS) if (typeof kept[k] === "string") localStorage.setItem(k, kept[k]);
      await api.restartApp();
      return null;
    });

  const button =
    "inline-flex items-center gap-1.5 px-4 py-2 rounded-full bg-white/[0.08] hover:bg-white/[0.15] text-xs font-semibold text-white transition disabled:opacity-40";
  return (
    <div className="border-t border-white/10 pt-4 flex flex-wrap items-center justify-between gap-4">
      <div className="min-w-0 flex-1 basis-72">
        <div className="text-sm font-semibold text-white">
          {pick("Sauvegarde des réglages", "Settings backup", "Copia de los ajustes", "Einstellungen sichern", "Kopia ustawień")}
        </div>
        <div role="status" className="text-xs text-white/50 mt-0.5">
          {message ||
            pick(
              "Réglages, collections, jeux ajoutés et temps de jeu dans un fichier. Tes clés et mots de passe n'y sont pas.",
              "Settings, collections, added games and playtime in one file. Your keys and passwords are left out.",
              "Ajustes, colecciones, juegos añadidos y tiempo de juego en un archivo. Sin tus claves ni contraseñas.",
              "Einstellungen, Sammlungen, hinzugefügte Spiele und Spielzeit in einer Datei. Ohne Schlüssel und Passwörter.",
              "Ustawienia, kolekcje, dodane gry i czas gry w jednym pliku. Bez kluczy i haseł."
            )}
        </div>
      </div>
      <div className="flex gap-2">
        <button type="button" disabled={busy} onClick={() => void exportFile()} className={button}>
          <Download className="w-3.5 h-3.5" />
          {pick("Sauvegarder", "Back up", "Guardar copia", "Sichern", "Utwórz kopię")}
        </button>
        <button type="button" disabled={busy} onClick={() => void importFile()} className={button}>
          <Upload className="w-3.5 h-3.5" />
          {pick("Restaurer", "Restore", "Restaurar", "Wiederherstellen", "Przywróć")}
        </button>
      </div>
    </div>
  );
}
