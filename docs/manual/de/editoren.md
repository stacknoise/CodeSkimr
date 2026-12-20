# Editoren verbinden

CodeSkimr lässt sich mit VS Code und Visual Studio verbinden, damit der Editor Verwendungen, Regeln und Funde zeigt, die er selbst nicht kennt. Jeder Editor bekommt dafür einen eigenen Schlüssel, der nur lesen darf und sich jederzeit entziehen lässt.

## Editoren

Der Reiter „Editoren“ der Einstellungen verbindet einen Editor mit einem Kurzcode und listet die verbundenen Editoren.

### So öffnen

Öffnen Sie **Einstellungen** und wählen Sie den Reiter **Editoren** neben „MCP“.

### Aufbau

Oben stehen der Titel und der Knopf **Editor verbinden**. Darunter erscheint, solange eine Kopplung läuft, der Code mit seiner Restzeit. Die Tabelle **Verbundene Editoren** hat die Spalten Editor, Rechner, Verbunden, Zuletzt genutzt und Aktionen. Ohne verbundenen Editor steht dort „Keine Daten verfügbar“. Unter der Tabelle steht, was ein Editor darf und was nicht.

### Bedienung

- **Editor verbinden** erzeugt einen Code aus acht Zeichen, in zwei Vierergruppen. Der Code gilt 120 Sekunden und einmal; ein Zähler zeigt die Restzeit.
- Geben Sie den Code im Editor mit dem Befehl „CodeSkimr: Verbinden“ ein. Sobald der Editor verbunden ist, verschwindet der Code und der Editor steht in der Tabelle.
- **Neuen Code erzeugen** ersetzt den Code. Der alte Code gilt dann nicht mehr. Ist der Code abgelaufen, erzeugen Sie auf demselben Weg einen neuen.
- **Schließen** blendet den Code aus; er bleibt trotzdem bis zum Ablauf gültig.
- **Trennen** in einer Zeile fragt nach und entzieht dem Editor den Schlüssel. Der Editor verliert den Zugriff mit seiner nächsten Anfrage.
- Ein Klick auf einen Spaltenkopf sortiert die Tabelle; die Spalten lassen sich am Griff des Kopfes verbreitern.

### Was Sie ablesen können

| Frage                                       | Antwort                                                                                                         |
| ------------------------------------------- | --------------------------------------------------------------------------------------------------------------- |
| Welche Editoren dürfen CodeSkimr lesen?     | Die Tabelle „Verbundene Editoren“, ein Eintrag je Schlüssel.                                                    |
| Auf welchem Rechner läuft ein Editor?       | Die Spalte „Rechner“.                                                                                           |
| Wird ein Editor noch benutzt?               | Die Spalte „Zuletzt genutzt“, auf die Minute genau; „nie“ heißt, der Editor hat den Schlüssel noch nie benutzt. |
| Wie viel Zeit bleibt für die Eingabe?       | Der Zähler unter dem Code.                                                                                      |
| Was darf ein verbundener Editor?            | Der Hinweis unter der Tabelle: lesen, aber nichts ändern, keinen Quelltext lesen und keinen Scan starten.      |

### Beispiel

Sie arbeiten an einem neuen Laptop. Sie drücken **Editor verbinden**, lesen den Code „K7QM-29XA“ ab und geben ihn in VS Code ein. Nach wenigen Sekunden steht „VS Code 1.9x“ mit dem Rechnernamen des Laptops in der Tabelle. Wenn Sie den Laptop abgeben, drücken Sie in dieser Zeile **Trennen** und bestätigen die Frage.

### Grenzen

- Es sind höchstens 16 Editoren gleichzeitig verbunden; für einen weiteren trennen Sie zuerst einen anderen.
- Nach mehreren falschen Codes pausiert die Kopplung für einige Minuten; die Meldung nennt den Fehlercode.
- Der Schlüssel gilt nur für Abfragen auf diesem Rechner (`127.0.0.1`); entfernte Fenster (SSH, WSL, Container) sind nicht vorgesehen.
