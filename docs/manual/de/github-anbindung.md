# GitHub anbinden

Damit CodeSkimr private Repositories von GitHub lesen kann, melden Sie sich einmal mit einer OAuth-App an. Sie geben dabei kein Passwort ein und legen kein Client-Geheimnis ab: CodeSkimr zeigt einen kurzen Code, Sie bestätigen ihn bei GitHub, und das Token landet im Schlüsselspeicher Ihres Systems. Öffentliche Repositories brauchen das alles nicht.

## Die OAuth-App bei GitHub anlegen

Das tun Sie einmal. Die App gehört Ihrem Konto oder Ihrer Organisation und gilt für alle Ihre Projekte.

Legen Sie eine **OAuth App** an, keine **GitHub App**. Beide stehen in den Developer settings nebeneinander, sind aber verschieden: Nur die OAuth App kennt den Bereich `repo`.

1. Öffnen Sie auf github.com Ihre **Settings**, dann **Developer settings** und **OAuth Apps**. Für eine Organisation finden Sie denselben Weg in den Settings der Organisation.
2. Wählen Sie **New OAuth App**.
3. Tragen Sie einen Namen ein, zum Beispiel `CodeSkimr`, und als Homepage-URL eine beliebige Adresse, zum Beispiel `http://localhost`.
4. Unter **Redirect URIs** ist ein Eintrag Pflicht, wird aber nicht benutzt. Tragen Sie bei **Redirect URI** `http://localhost` ein und lassen Sie „Allow wildcard matching“ aus.
5. Setzen Sie den Haken bei **Enable Device Flow**. Ohne ihn lehnt GitHub die Anmeldung ab.
6. **Nehmen Sie den Haken bei „Expire user access tokens“ heraus.** GitHub setzt ihn vorab. Mit dem Haken läuft das Token nach kurzer Zeit ab, und die Erneuerung verlangt bei GitHub ein Client Secret, das CodeSkimr nicht kennt. Ohne den Haken gilt das Token, bis Sie es widerrufen.
7. Registrieren Sie die App mit „Register application“.
8. Kopieren Sie die **Client ID**. Sie ist öffentlich und kein Geheimnis. Ein Client Secret brauchen Sie nicht und sollten Sie nicht erzeugen.

## Mit GitHub anmelden

![Anmelden mit GitHub oder GitLab](../../screenshots/credential-login/ui-form-petrol.png)

Die Anmeldung speichert ein Token unter einem Namen Ihrer Wahl, zum Beispiel `work-github`. Ein Projekt merkt sich nur diesen Namen, nie das Token.

### So öffnen

- Oberfläche: Einstellungen, Reiter „Zugänge“, Knopf „Mit GitHub oder GitLab anmelden“.
- Konsole: `codeskimr credential login work-github --provider github --client-id <Client-ID>`

### Bedienung

- **Anbieter** wählen Sie „GitHub“. Die Adresse lassen Sie leer; sie ist nur für selbst betriebene Server gedacht.
- **Name der Zugangsdaten** vergeben Sie frei. Gibt es den Namen schon, ersetzt die Anmeldung die alten Zugangsdaten.
- **Client-ID der OAuth-App** fügen Sie aus Schritt 8 oben ein.
- „Anmelden“ zeigt einen Code und eine Seite. „Seite öffnen“ bringt Sie zu GitHub, „Code kopieren“ legt den Code in die Zwischenablage. Geben Sie den Code bei GitHub ein und bestätigen Sie.
- Ein Zähler zeigt, wie lange der Code noch gilt. „Im Hintergrund weiter“ schließt das Fenster; die Anmeldung wird trotzdem fertig und steht in der Liste „Anmeldungen“, wo „Fenster öffnen“ sie wieder zeigt. „Abbrechen“ speichert nichts.
- Danach wählen Sie im Fenster „Neues Projekt“ im Feld **Zugangsdaten** den Namen, oder Sie scannen auf der Konsole mit `codeskimr scan https://github.com/org/privat --credential work-github`. Bei einem Projekt, das es schon gibt, wählen Sie den Namen auf der Projektseite in der Karte **Zugangsdaten** mit „Zugangsdaten wählen“.

### Was Sie ablesen können

| Frage                                   | Antwort                                                                                                                                                                                                                                                                     |
| --------------------------------------- | --------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------- |
| Wartet CodeSkimr noch auf mich?         | Der Zustand „wartet auf Freigabe“ mit Code, Seite und Restzeit. Danach „Angemeldet“, „Anmeldung fehlgeschlagen“ oder „abgebrochen“.                                                                                                                                         |
| Ist der Zugang gespeichert?             | „Angemeldet“ nennt den Namen. Projekte wählen ihn im Feld „Zugangsdaten“.                                                                                                                                                                                                   |
| Warum ist die Anmeldung fehlgeschlagen? | Der Anbieter war nicht erreichbar, hat abgelehnt, oder der Code ist abgelaufen (`NET-601`).                                                                                                                                                                                 |
| Wo liegen die Dateien des Repositorys?  | Als flacher Klon (nur ein Branch, nur der neueste Stand) in `%LOCALAPPDATA%\codeskimr\git\`, in einem Ordner mit einem Hash als Namen je Adresse und Branch. Mit `--data-dir` oder `CODESKIMR_DATA_DIR` verlegen Sie den Datenordner. Ein neuer Scan aktualisiert den Klon. |
| Welche Rechte hat das Token?            | Den Bereich `repo`. GitHub kennt für private Repositories keinen kleineren Lesebereich.                                                                                                                                                                                     |
| Läuft das Token ab?                     | Nein, wenn „Expire user access tokens“ aus ist. Es gilt, bis Sie es bei GitHub widerrufen oder die App löschen.                                                                                                                                                             |

### Beispiel

Sie wollen `https://github.com/firma/shop` scannen, ein privates Repository. Sie legen bei GitHub die App `CodeSkimr` an, setzen „Enable Device Flow“ und kopieren die Client ID. In den Einstellungen melden Sie sich als `work-github` an, öffnen die Seite, geben den Code ein und bestätigen. Im Fenster „Neues Projekt“ tragen Sie die Adresse ein, wählen im Feld „Zugangsdaten“ den Namen `work-github` und scannen.

### Grenzen

- Das Token gilt für alles, was Ihr GitHub-Konto mit dem Bereich `repo` lesen darf, nicht nur für ein Repository.
- Ist „Expire user access tokens“ an, läuft das Token ab und CodeSkimr kann es bei GitHub nicht erneuern. Dann hilft nur, den Haken zu entfernen und neu anzumelden.
- Setzt Ihre Organisation „OAuth App access restrictions“ ein, muss ein Inhaber die App einmal freigeben. Sonst lehnt GitHub den Abruf ab (`SEC-401`).
- Das Token liegt im Schlüsselspeicher des Rechners, auf dem CodeSkimr läuft. Läuft der Server auf einem anderen Rechner, gilt es dort.
- Mehr als vier Anmeldungen gleichzeitig und zwei mit demselben Namen lehnt CodeSkimr ab.
- Wer keine OAuth-App anlegen möchte, kann stattdessen ein Personal Access Token hinterlegen (`codeskimr credential set`, siehe [Quellen und Zugangsdaten](quellen-und-zugangsdaten.md#token-oder-passwort-ablegen)).

## Probleme

| Meldung                             | Was geschah                                                     | Was tun                                                                                                |
| ----------------------------------- | --------------------------------------------------------------- | ------------------------------------------------------------------------------------------------------ |
| `NET-601`                           | die Anmeldung wurde nicht rechtzeitig bei GitHub bestätigt      | Anmeldung wiederholen und den Code gleich eingeben                                                     |
| Fehlermeldung von GitHub beim Start | der Device Flow ist für die App nicht eingeschaltet             | in den Einstellungen der OAuth-App „Enable Device Flow“ ankreuzen                                      |
| `SEC-401` nach einiger Zeit         | „Expire user access tokens“ war an und das Token ist abgelaufen | Haken in den Einstellungen der App entfernen und neu anmelden                                          |
| `SEC-401`                           | GitHub hat das Token abgelehnt                                  | Organisation um Freigabe der App bitten, oder neu anmelden, wenn die App oder das Token entfernt wurde |
| `SEC-601`                           | kein Schlüsselspeicher verfügbar                                | unter Linux einen Secret Service starten, zum Beispiel GNOME Keyring                                   |

Weitere Codes stehen unter [Fehlercodes](fehler.md). Zugangsdaten für andere Server und das Ablegen eines Tokens ohne OAuth beschreibt [Quellen und Zugangsdaten](quellen-und-zugangsdaten.md).
