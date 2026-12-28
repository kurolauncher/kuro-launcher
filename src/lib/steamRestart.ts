import { askConfirm } from "../components/ConfirmDialog";

type Pick = (fr: string, en: string, es: string, de: string, pl?: string) => string;

let accepted = false;

/** Starting or resuming a Steam download restarts Steam: said once per session. */
export async function confirmSteamRestart(pick: Pick): Promise<boolean> {
  if (accepted) return true;
  accepted = await askConfirm({
    title: pick("Redémarrer Steam ?", "Restart Steam?", "¿Reiniciar Steam?", "Steam neu starten?", "Uruchomić Steam ponownie?"),
    text: pick(
      "Pour lancer ce téléchargement, Steam doit redémarrer (environ 20 s). Les autres téléchargements reprennent ensuite.",
      "To start this download, Steam has to restart (about 20 s). Other downloads resume afterwards.",
      "Para iniciar esta descarga, Steam debe reiniciarse (unos 20 s). Las demás descargas continúan después.",
      "Für diesen Download muss Steam neu starten (etwa 20 s). Andere Downloads laufen danach weiter.",
      "Aby rozpocząć pobieranie, Steam musi się uruchomić ponownie (ok. 20 s). Pozostałe pobierania zostaną potem wznowione."
    ),
    action: pick("Redémarrer et télécharger", "Restart and download", "Reiniciar y descargar", "Neu starten und laden", "Uruchom i pobierz"),
  });
  return accepted;
}
