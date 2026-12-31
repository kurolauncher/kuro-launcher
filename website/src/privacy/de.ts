import type { PrivacyText } from ".";

export const privacy: PrivacyText = {
  seoTitle: "Datenschutzerklärung | Kuro Launcher",
  seoDescription:
    "Was Kuro Launcher und kurolauncher.xyz erfassen, warum, wer es erhält und wie du es abschaltest: Nutzungsstatistiken, Microsoft Clarity und geteilte Clips.",
  title: "Datenschutz",
  updated: "Zuletzt aktualisiert: 31. Dezember 2026",
  markdown: `Kuro braucht kein Konto. Deine Bibliothek, Clips und Einstellungen bleiben auf deinem PC, außer du teilst selbst etwas. Die App sendet einige Nutzungsstatistiken nur, wenn du zustimmst, und diese Website misst ihre Besuche.

Diese Seite gilt für die Kuro-App und kurolauncher.xyz. Beide werden vom Kuro-Launcher-Team betrieben, das du auf [Discord](https://discord.gg/mnvFkqQ7j) erreichst.

## Nutzungsstatistiken der App

Ohne dein Ja wird nichts gesendet. Kuro fragt einmal, beim ersten Start oder nach einem Update von einer älteren Version. Vor Version 2.1 wurden diese Statistiken gesendet, solange du sie nicht abgeschaltet hast.

Sie zeigen uns, wie viele Leute Kuro nutzen, welche Versionen, und was wir verbessern sollten. Jede Nachricht enthält:

- eine zufällige ID für deine Installation, die mit keinem Namen, keiner E-Mail und keinem Spielkonto verknüpft ist
- die Kuro-Version, dein System (Windows, macOS oder Linux) und deinen Update-Kanal
- den Start von Kuro und danach ein Signal pro Tag, solange es läuft
- die Spiele, die du über Kuro startest, mit Titel, und den Launcher, aus dem sie stammen
- den Titel jedes Spiels, das Kuro laufen sieht, auch wenn du es anderswo gestartet hast, und die gespielten Minuten. Spiele, die du aus deinem Discord-Status ausblendest, werden nicht gesendet.
- wann ein Clip gespeichert wird, ob automatisch, und für welches Spiel. Der Clip selbst wird nie gesendet.

Unser Server ergänzt Datum, Uhrzeit und dein Land. Das Land wird aus deiner IP-Adresse abgeleitet, die wir nicht speichern.

Wenn du die Seite eines Spiels öffnest, fragt Kuro unseren Server außerdem, wie lange man zum Durchspielen braucht. Das beginnt, sobald du die Frage oben beantwortet hast, auch wenn du die Statistiken abgelehnt hast. Diese Anfrage enthält den Titel oder die Steam-Nummer des Spiels, ohne deine Installations-ID. Unser Server holt die Antwort von IGDB, das nichts über dich erfährt.

**So änderst du deine Meinung:** Einstellungen → Erweitert. „Nutzungsstatistiken teilen“ schaltet die Statistiken ein oder aus, und „Zeit bis zum Ende eines Spiels“ hat einen eigenen Schalter.

Die Summen auf dieser Website, etwa aktive Spieler und Spielstarts, stammen aus diesen Statistiken. Sie zeigen nie einen einzelnen Spieler.

## Was auf deinem PC bleibt

Deine Bibliothek, dein Spielverlauf, deine Clips, Screenshots und Einstellungen liegen auf deinem Computer. Sprachbefehle nutzen die Windows-Spracherkennung offline, deine Stimme wird also nicht an uns gesendet.

## Dienste, die die App kontaktiert

Kuro verbindet sich direkt mit anderen Diensten, um zu funktionieren. Wie jede Website, die du besuchst, sehen sie deine IP-Adresse, und es gelten ihre eigenen Datenschutzregeln.

- **Spiele-Stores und Publisher** wie Steam, Epic Games, Riot Games und Roblox für Cover, News, Preise, Erfolge und Statistiken. Wenn du einen Steam-Schlüssel hinzufügst, wird er nur bei Steam verwendet.
- **Riot Games für VALORANT-Clips**, nur wenn du diese Option einschaltest. Sie ist standardmäßig aus. Nach einem Match nutzt Kuro dann deine Riot-Sitzung, um den Matchverlauf zu lesen und deine Clips zu korrigieren. Deine Sitzung wird nur an Riot gesendet, nie an uns. Riot hat diese Nutzung nicht genehmigt, ein Risiko für dein Konto ist also möglich.
- **Andere Spieledatenbanken** wie ProtonDB, SteamGridDB und CheapShark für Kompatibilität, Bilder und Angebote.
- **GitHub**, um Kuro und seine Updates herunterzuladen.
- **Discord**, um dein aktuelles Spiel in deinem Profil anzuzeigen. Das kannst du in den Einstellungen von Kuro abschalten.

## Wenn du einen Clip teilst

Ein Clip verlässt deinen PC nur, wenn du auf die Schaltfläche zum Teilen oder für Discord klickst.

- **Freigabelink:** Die Datei geht an Litterbox und bleibt dort bis zu 72 Stunden. Antwortet Litterbox nicht, geht sie für etwa 3 Stunden an Uguu. Jeder mit dem Link kann den Clip ansehen.
- **Streamable:** Wenn du dein Streamable-Konto hinzugefügt hast, gehen Clips stattdessen dorthin und bleiben, bis du sie löschst. Dein Passwort wird auf deinem PC gespeichert, unter Windows verschlüsselt.
- **Discord:** Die Datei geht in den Kanal, den du eingerichtet hast.

## Diese Website

Mit **Microsoft Clarity** sehen wir, wie die Website genutzt wird, und beheben, was nicht funktioniert. Clarity zeichnet besuchte Seiten, Klicks, Scrollen und Mausbewegungen, Geräte- und Browsertyp sowie dein Land auf. Damit können wir einen Besuch erneut abspielen. Die Website hat kein Formular und fragt nie nach deinem Namen oder deiner E-Mail.

Laut Microsoft bewahrt Clarity Aufzeichnungen 30 Tage auf, Heatmaps und einige Aufzeichnungen bis zu 9 Monate. Clarity nutzt Cookies, um wiederkehrende Besucher zu erkennen.

- **Im Europäischen Wirtschaftsraum, im Vereinigten Königreich und in der Schweiz** lädt Clarity nur, wenn du zustimmst. Dein Land erfahren wir von Cloudflare und speichern es nicht.
- **In anderen Ländern** lädt Clarity mit der Seite.

Deine Antwort bleibt sechs Monate in deinem Browser gespeichert. Du kannst sie jederzeit unten auf jeder Seite über „Besuchsaufzeichnung“ ändern: Wenn du ablehnst, stoppt Clarity und seine Cookies werden gelöscht.

Wenn Global Privacy Control in deinem Browser aktiv ist, laden wir Clarity nicht, außer du stimmst selbst zu. Die Website funktioniert ohne Clarity genauso. Siehe auch die [Datenschutzerklärung von Microsoft](https://www.microsoft.com/privacy/privacystatement).

Die Website und unser Statistikserver laufen bei **Cloudflare**, das IP-Adressen verarbeitet, um Seiten auszuliefern und Angriffe abzuwehren. Downloads kommen von **GitHub**.

## Warum wir diese Daten nutzen und wie lange

Die Nutzungsstatistiken der App und, wo wir danach fragen, Clarity beruhen auf deiner Einwilligung, die du jederzeit widerrufen kannst. Im Übrigen stützen wir uns auf unser berechtigtes Interesse, zu verstehen, wie Kuro und die Website genutzt werden, und beides zu verbessern. Wir verkaufen diese Daten nicht und zeigen keine Werbung.

Wir löschen jede Nutzungsstatistik nach 13 Monaten und den Eintrag deiner Installation 13 Monate, nachdem du Kuro zuletzt genutzt hast. Danach behalten wir nur Gesamtzahlen, etwa die Anzahl der Spielstarts. Du kannst die Löschung deiner Daten jederzeit verlangen.

Microsoft, Cloudflare und GitHub können Daten außerhalb deines Landes verarbeiten, auch in den USA.

## Deine Rechte

Je nach Wohnort kannst du Auskunft, Berichtigung oder Löschung deiner Daten verlangen oder ihrer Nutzung widersprechen. In der Europäischen Union kannst du dich auch bei deiner Datenschutzbehörde beschweren.

Da die Statistiken keinen Namen enthalten, brauchen wir deine Installations-ID, um deine zu finden. Unter Windows ist es der Wert \`install_id\` in dieser Datei:

\`%APPDATA%\\com.personal.steamlauncher\\launcher_data.json\`

Schick ihn einem Teammitglied per Direktnachricht auf [Discord](https://discord.gg/mnvFkqQ7j), nicht in einem öffentlichen Kanal. Schick nur diesen Wert: Die Datei enthält auch deine anderen Einstellungen.

## Änderungen

Wenn sich ändert, was wir erfassen, aktualisieren wir diese Seite und ihr Datum. Der [Quellcode von Kuro ist öffentlich](https://github.com/Kurolauncher/kuro-launcher), du kannst also prüfen, was die App sendet.`,
};
