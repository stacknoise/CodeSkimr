# Quellen und Zugangsdaten

## Quellen

| Quelle         | Wie                                                                                                                                                                                                                                                                                                                                                        |
| -------------- | ---------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------- |
| Ordner         | ein absoluter Pfad; wird an Ort und Stelle gescannt. Einen Watch-Modus gibt es (`codeskimr scan <Ordner> --watch`).                                                                                                                                                                                                                                        |
| Git-Repository | eine Adresse (`https://…`, `ssh://…`, `git@host:org/repo` oder mit der Endung `.git`) und ein Branch (Vorgabe `main`). CodeSkimr legt einen flachen Klon (Tiefe 1) dieses einen Branches im eigenen Cache-Ordner `git/` im Datenordner an und scannt ihn. Ein zweiter Scan aktualisiert die Kopie; schlägt die Aktualisierung fehl, bleibt die alte Kopie. |

Eine Git-Quelle lässt sich nicht beobachten (`CLI-102`).

Wo der Klon und die lokale Projektdatei eines Git-Projekts liegen, zeigt die Projektseite im Reiter „Übersicht“ in der Karte „Speicherorte“. Jeder Pfad lässt sich mit „Pfad kopieren“ übernehmen. Ein Ort, den es noch nicht gibt (zum Beispiel der Klon vor dem ersten Scan), steht mit dem Hinweis „noch nicht vorhanden“ da. Für Ordner-Projekte gibt es die Karte nicht, ihr Ordner ist der, den Sie angegeben haben.

## Geheimnisse gehören nie in eine Adresse

Eine Adresse mit Benutzername und Passwort, einem Token, einer Query oder einem Fragment (zum Beispiel `https://user:token@host/repo` oder `…?token=abc`) wird **mit `PRJ-101` abgelehnt**, mit einer zweiten Zeile, die den Grund nennt. Die Datenbank würde sie speichern und das Programm ausgeben. Ein bloßer SSH-Benutzername (`git@host:org/repo`) ist in Ordnung. Cache-Ordner heißen nach einem Hash, die Adresse steht also auch in keinem Pfad und keinem Fehler.

Kurz gesagt: Ordner und öffentliche Repositories brauchen nichts. Für ein privates Repository hinterlegen Sie Zugangsdaten im Schlüsselspeicher Ihres Systems, nie in der Adresse.

### Beispiel

Sie tragen `https://git.example.com/team/shop.git` ein und der Scan scheitert mit einem Anmeldefehler. Statt `https://name:token@…` in die Adresse zu schreiben, legen Sie eine Zugangsangabe an, zum Beispiel `work-git`, mit Benutzername und Token. Sie liegt im Schlüsselspeicher Ihres Systems, und das Projekt nennt nur ihren Namen.

## Zugangsdaten

Für ein Repository, das eine Anmeldung verlangt, legen Sie eine **Zugangsangabe** ab: einen Benutzernamen und ein Geheimnis (ein Passwort oder ein Token) unter einem Namen Ihrer Wahl, zum Beispiel `work-github`. Sie liegt im Schlüsselspeicher Ihres Betriebssystems (Windows-Anmeldeinformationsverwaltung, macOS-Schlüsselbund, Linux Secret Service) unter dem Dienstnamen `codeskimr`. Ein Projekt merkt sich nur den **Namen** seiner Zugangsangabe, nie das Geheimnis.

### Token oder Passwort ablegen

```
codeskimr credential set work-github --user alice
```

Das Geheimnis wird ohne Anzeige vom Terminal gelesen. Ohne Terminal wird es von der Standardeingabe gelesen, was sich für Skripte eignet:

```
printf %s "$TOKEN" | codeskimr credential set work-github --user alice
```

Es gibt absichtlich **keine Option für das Geheimnis**, damit es nie in Ihrem Shell-Verlauf, einer Prozessliste oder einem Umgebungsauszug landet. Ein leeres Geheimnis wird abgelehnt (`CLI-103`). Ein erneutes `set` mit demselben Namen ersetzt die Zugangsangabe. Geheimnisse von der Standardeingabe sind auf 64 KiB begrenzt.

### Mit GitHub oder GitLab anmelden (ohne Passwort)

Für GitHub steht die ganze Anleitung, auch das Anlegen der OAuth-App, im Kapitel [GitHub anbinden](github-anbindung.md).

```
codeskimr credential login work-github --provider github --client-id <id>
codeskimr credential login work-gitlab --provider gitlab --client-id <id> --host https://gitlab.example.com
```

Das ist der OAuth Device Flow: Der Befehl gibt eine Webseite und einen kurzen Code aus, Sie öffnen die Seite im Browser, geben den Code ein und bestätigen, und der Befehl speichert das Token. Sie brauchen die `--client-id` einer beim Anbieter registrierten OAuth-Anwendung; sie ist kein Geheimnis. `--host` wählt eine selbst betriebene Installation und muss eine HTTPS-Adresse sein. Das Token bekommt den kleinsten Bereich, den das Lesen braucht (GitHub `repo`, GitLab `read_repository`). Schließen Sie die Anmeldung im Browser nicht ab, scheitert der Befehl mit `NET-601`.

GitHub-Tokens einer OAuth-Anwendung laufen nicht ab. GitLab-Tokens laufen nach zwei Stunden ab. `credential login` bewahrt auch das Refresh-Token auf, das die Plattform mitschickt, im Schlüsselspeicher neben dem Token; wird eine Git-Quelle mit `SEC-401` abgelehnt, tauscht CodeSkimr es einmal gegen ein neues Token und wiederholt den Abruf. Lehnt die Plattform das Refresh-Token ab (widerrufen oder Anwendung entfernt), führen Sie `credential login` erneut aus. Ein Token, das Sie mit `credential set` gespeichert haben, hat kein Refresh-Token und wird nie erneuert.

### Zugangsangabe entfernen

```
codeskimr credential delete work-github
```

Ein Name, den es nicht gibt, ist kein Fehler. Der Name `installation-token` gehört dem lokalen Server und wird abgelehnt.

### Verwenden

```
codeskimr scan https://github.com/org/private-repo --credential work-github
```

`--credential` gilt nur für Git-Quellen; für einen Ordner ergibt es `PRJ-101`. Ohne `--credential` gibt es keine Anmeldung: der Credential-Helper Ihres Systems wird nicht gefragt, es funktionieren also nur öffentliche Repositories. **Es gibt nie eine Eingabeaufforderung im Terminal**, ein Server oder eine MCP-Sitzung kann also nicht an einer Anmeldefrage hängen bleiben; ist keine Anmeldung verfügbar, scheitert der Scan mit `SRC-401`.

### Im Browser

![Anmelden mit GitHub oder GitLab](../../screenshots/credential-login/ui-form-petrol.png)

Auf der Projektseite hat das Fenster „Neues Projekt“ ein Feld **Zugangsdaten**. „Neue Zugangsdaten speichern“ öffnet drei Felder (Name, Benutzername, Token oder Passwort); das Geheimnis ist ein Passwortfeld, geht in den Schlüsselspeicher des Rechners, auf dem der Server läuft, und wird sofort aus der Seite entfernt. Der neue Name ist für das nächste Projekt vorgewählt. Angeboten werden nur Namen, die ein Projekt schon benutzt oder die Sie in diesem Tab gespeichert haben; der Browser liest nie ein gespeichertes Geheimnis zurück. Die Anmeldung per OAuth gibt es ebenfalls in der Oberfläche: Einstellungen, Reiter „Zugänge“, Knopf „Mit GitHub oder GitLab anmelden“. Schritt für Schritt steht sie im Kapitel [GitHub anbinden](github-anbindung.md).

Bei einem Projekt, das es schon gibt, wählen Sie die Zugangsdaten nachträglich: Auf der Projektseite, Reiter „Übersicht“, zeigt die Karte **Zugangsdaten** den aktuellen Namen. „Zugangsdaten wählen“ öffnet ein Fenster mit den gespeicherten Namen und dem Eintrag „Keine (nur öffentliches Repository)“; „Speichern“ übernimmt die Wahl für den nächsten Scan. Gespeichert wird nur der Name, das Geheimnis bleibt im Schlüsselspeicher. Die Unterprojekte eines Hauptprojekts nutzen immer dieselben Zugangsdaten wie das Hauptprojekt; die Karte erscheint deshalb nur beim Hauptprojekt. Während ein Scan läuft, lässt sich die Wahl nicht ändern. Ein Ordnerprojekt hat keine Zugangsdaten und keine Karte.

### Was CodeSkimr mit dem Geheimnis tut

- Es wird in dem Moment aus dem Schlüsselspeicher gelesen, in dem eine Anfrage es braucht, an die Git-Anmeldung gereicht und danach aus dem Speicher gelöscht. Nichts wird zwischengespeichert, protokolliert oder in Datenbank oder Cache-Ordner geschrieben.
- Es wird nur an den Server geschickt, auf den die Quelle zeigt. Nach einer Weiterleitung auf einen anderen Host wird nichts geschickt.
- Git weigert sich, Zugangsdaten über einfaches `http://` zu schicken; nehmen Sie `https://` oder SSH.

## Installations-Token

Ein zweites Geheimnis gibt es: das **Installations-Token** (`csk_` und 64 Hexziffern). Es schützt alles, was Zustand ändert oder Quelltext liefert, und den MCP-Endpunkt, damit andere Programme auf Ihrem Rechner den lokalen Server nicht nutzen können. Es entsteht beim ersten `codeskimr serve`, liegt im selben Schlüsselspeicher (Eintrag `installation-token`), wird von keinem Befehl angezeigt und nie protokolliert. `codeskimr open` gibt dem Browser statt des Tokens einen einmaligen Startcode (60 Sekunden gültig, einmal verwendbar); die Browser-Oberfläche behält das Token nur in ihrem Tab.

## Probleme

| Code      | Was geschah                                                                                                                    | Was tun                                                                                                                                                                                           |
| --------- | ------------------------------------------------------------------------------------------------------------------------------ | ------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------- |
| `SRC-401` | die Gegenstelle verlangt eine Anmeldung, und keine ist verfügbar                                                               | Zugangsangabe anlegen ([siehe oben](#zugangsdaten)) und mit `--credential` angeben, oder prüfen, ob das Repository öffentlich ist                                                                 |
| `SEC-201` | die genannte Zugangsangabe ist nicht im Schlüsselspeicher                                                                      | mit `credential set` oder `credential login` anlegen                                                                                                                                              |
| `SEC-202` | der Schlüsselspeicher-Eintrag ist beschädigt                                                                                   | mit `credential delete` löschen und neu anlegen                                                                                                                                                   |
| `NET-601` | die Anmeldung im Browser wurde nicht abgeschlossen                                                                             | `credential login` wiederholen und rechtzeitig bestätigen                                                                                                                                         |
| `CLI-103` | es konnte kein Geheimnis gelesen werden, oder es war leer                                                                      | das Geheimnis per Pipe übergeben oder am Prompt eingeben                                                                                                                                          |
| `SEC-401` | die Gegenstelle hat die Zugangsangabe abgelehnt (GitHub antwortet so auch bei ungültigem Token für ein verborgenes Repository) | Benutzername, Geheimnis und Rechte des Tokens prüfen; Tokens laufen ab (GitLab-OAuth-Tokens nach zwei Stunden; ein Token aus `credential login` wird automatisch erneuert, sonst erneut anmelden) |
| `SEC-402` | der Schlüsselspeicher hat den Zugriff verweigert                                                                               | Zugriff in der Systemabfrage erlauben                                                                                                                                                             |
| `SEC-601` | kein Schlüsselspeicher verfügbar                                                                                               | unter Linux einen Secret Service starten (zum Beispiel GNOME Keyring); `serve` braucht ihn                                                                                                        |
| `SRC-202` | der Branch existiert auf der Gegenstelle nicht                                                                                 | den Namen bei `--branch` prüfen                                                                                                                                                                   |
| `SRC-601` | Netzwerk- oder Gegenstellenfehler                                                                                              | später erneut versuchen; Verbindung prüfen                                                                                                                                                        |
