# CodeSkimr {{VERSION}}

Diese Version ist für Windows (x86_64) und Linux (x86_64) gebaut. Für macOS (Apple Silicon) gibt es derzeit kein Paket (pausiert, Issue 2147). Was sich gegenüber der letzten Version geändert hat, steht in `CHANGELOG.md` und im Handbuch.

## Installieren

Pro System eine einzelne Datei (Oberfläche und Sprachpakete stecken darin), dazu eine `.sha256`-Datei. Das Handbuch liegt im Repository unter `docs/manual/de/`.

**Windows (PowerShell):** `codeskimr-{{VERSION}}-windows-x86_64.exe` herunterladen und starten: `.\codeskimr-{{VERSION}}-windows-x86_64.exe`. Windows SmartScreen warnt, weil die Datei noch nicht signiert ist: „Weitere Informationen“, dann „Trotzdem ausführen“. Prüfsumme: `Get-FileHash .\codeskimr-{{VERSION}}-windows-x86_64.exe -Algorithm SHA256` und mit der `.sha256`-Datei vergleichen.

**Linux:** `chmod +x codeskimr-{{VERSION}}-linux-x86_64`, dann `./codeskimr-{{VERSION}}-linux-x86_64`. Prüfsumme: `sha256sum -c codeskimr-{{VERSION}}-linux-x86_64.sha256`. Linux braucht einen Secret Service (GNOME Keyring oder KWallet); ohne ihn bricht `codeskimr serve` mit `SEC-601` ab.

Das Programm startet den lokalen Server und öffnet den Browser. Unter Windows läuft es danach im Infobereich (Tray): Das Konsolenfenster schließt sich, das Symbol hat das Menü „CodeSkimr öffnen“, „Log anzeigen“ und „CodeSkimr beenden“. Unter Linux (und mit `--console`) **lass das Fenster offen, solange du CodeSkimr benutzt:** Schließt du es, endet der Server, und die Oberfläche im Browser zeigt „Nicht verbunden“. Herkunft prüfen (optional): `gh attestation verify <Datei> --repo stacknoise/CodeSkimr` zeigt, dass GitHub die Datei aus diesem Repository gebaut hat.

## Erste Schritte

Projekt anlegen und scannen: Handbuch unter `docs/manual/de/projekte-und-scan.md`. Die Daten liegen unter `%LOCALAPPDATA%\codeskimr` (Windows) bzw. `~/.local/share/codeskimr` (Linux); Löschen des Ordners setzt alles zurück.

Rückmeldungen bitte als Issue im Repository `stacknoise/CodeSkimr`.
