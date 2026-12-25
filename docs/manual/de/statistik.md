# Statistik

Die Statistik stellt die Symbole des geöffneten Projekts in Ranglisten: welche am meisten verwendet werden, für welche keine Verwendung gefunden wurde, welche Funktionen am komplexesten, am größten und am stärksten gekoppelt sind. Der Eintrag in der Navigationsleiste ist verfügbar, sobald ein Projekt geöffnet ist.

![Die Übersicht der Statistik](../../screenshots/stats-petrol.png)

## Übersicht

Vier Kennzahlen (Symbole, Verwendungen, Symbole ohne Verwendung, Funktionen über dem Komplexitäts-Grenzwert) und vier Karten mit den ersten fünf Zeilen einer Rangliste. Ein Klick auf eine Zeile öffnet das Symbol im Explorer; „Alle ansehen“ öffnet die ganze Rangliste. Das Dropdown **Sprache** über den Kennzahlen schränkt Kennzahlen und Karten auf eine Sprache des Projekts ein; auch die Zahl der Symbole in der ersten Kennzahl zählt dann nur diese Sprache.

## Die Ranglisten

Die Ranglisten ordnen die Symbole des Projekts nach einem Maß: wie oft sie verwendet werden, ob sie ungenutzt scheinen, wie komplex, wie groß und wie stark gekoppelt sie sind.

### So öffnen

Öffnen Sie in der linken Leiste **Statistiken** (verfügbar, sobald ein Projekt geöffnet ist). Auf der Übersicht öffnet „Alle ansehen“ an einer Karte die ganze Rangliste; „Alle ansehen“ auf einer Karte mit Typen öffnet die Rangliste auf Typen eingeschränkt.

### Aufbau

| Reiter          | Zeigt                                                      | Sortiert nach                                      |
| --------------- | ---------------------------------------------------------- | -------------------------------------------------- |
| Meist verwendet | Typen und Funktionen, die andere verwenden                 | sicheren Verwendungen (oder allen, der Obergrenze) |
| Ohne Verwendung | Symbole, für die der Scan keine Verwendung gefunden hat    | Einschätzung, dann Datei und Name                  |
| Komplexität     | Funktionen und Methoden                                    | zyklomatischer Komplexität                         |
| Größe           | Typen und Funktionen                                       | Codezeilen                                         |
| Kopplung        | Typen und Funktionen, die den Wert haben (praktisch Typen) | Zahl der anderen, von denen sie abhängen (Ce)      |

### Bedienung

- Filter: Art (alle, Typen, Funktionen; nicht im Reiter Komplexität, der nur Funktionen enthält) und Sprache.
- Wählen Sie eine Zeile, zeigt die Spalte rechts ihre Zahlen.
- `Enter` oder ein Doppelklick öffnet das Symbol im Explorer, `U` zeigt seine Verwendungen, die Pfeiltasten bewegen die Auswahl.
- „Tests einbeziehen“ oben rechts zählt auch Testcode: Er erscheint in den Listen, und Aufrufe aus Testcode zählen als Verwendungen. Es ist standardmäßig aus, weil Testfunktionen vom Testprogramm aufgerufen werden und von niemandem sonst: Sie würden die Liste der Symbole ohne Verwendung füllen.

### Was Sie ablesen können

| Frage                                       | Antwort                                                                                                                  |
| ------------------------------------------- | ------------------------------------------------------------------------------------------------------------------------ |
| Was darf ich auf keinen Fall kaputt machen? | „Meist verwendet“: Hier stehen die Symbole, auf denen am meisten aufbaut.                                                |
| Was kann weg?                               | „Ohne Verwendung“, dann prüfen Sie jeden Eintrag (siehe unten, warum „keine Verwendung“ nicht immer „toter Code“ heißt). |
| Was ist schwer zu verstehen oder zu testen? | „Komplexität“: Funktionen mit vielen Verzweigungen.                                                                      |
| Wo wächst der Code?                         | „Größe“.                                                                                                                 |
| Was hängt an zu vielem?                     | „Kopplung“: Typen, die von vielen anderen abhängen und deshalb oft brechen.                                              |

### Beispiel

`PriceCalculator.Total` steht in „Meist verwendet“ auf Platz 2 und in „Komplexität“ auf Platz 3. Das ist die gefährlichste Kombination: viele hängen daran, und es ist schwer zu ändern. Schreiben Sie erst Tests, dann teilen Sie die Funktion.

## Sicher und „bis“

Verwendungen sind immer zwei Zahlen, zum Beispiel „28 sicher, bis 73“. Stufe 1 liest den Quelltext. Eine Verwendung ist sicher, wenn der Name zweifelsfrei aufgelöst werden konnte. Die anderen sind wahrscheinlich: Sie können zu einem gleichnamigen Symbol gehören. Die zweite Zahl ist deshalb eine Obergrenze. Mit Stufe 2 (siehe [Sprach-Indexer](indexer.md)) bestätigt der Compiler die Verwendungen, und die beiden Zahlen rücken zusammen.

Gezählt werden nur direkte Verwendungen, und eines Symbols durch sich selbst zählt nicht. Ob eine Verwendung zählt, hängt vom Symbol ab, aus dem sie kommt.

Aufrufe aus Testcode zählen nur mit „Tests einbeziehen“. Als Testcode gelten:

- Testdateien,
- Ordner und Module mit den Namen der Testordner, zum Beispiel `mod tests` in einer Rust-Produktionsdatei,
- Funktionen und Klassen, die das Sprachpaket an ihren Attributen oder Namen als Test erkennt, zum Beispiel `#[test]` und `#[cfg(test)]` in Rust, `@Test` in Java und Kotlin, `[Fact]` in C# und Klassen von `unittest.TestCase` in Python.

Eine Funktion, die nur ihre eigenen Tests aufrufen, steht ohne dieses Häkchen unter „Ohne Verwendung“ und taucht nicht unter „Meist verwendet“ auf. Mit dem Häkchen zählen auch die Aufrufe aus Tests, und Hilfsfunktionen der Tests, die viele Tests aufrufen, gelten als verwendet.

## „Ohne Verwendung“ heißt nicht toter Code

Der Scan sieht keine Aufrufe über Makros oder Reflection, keine Einstiegspunkte, die ein Framework oder das Betriebssystem aufruft (`main`, Handler), und keine Verwender in anderen Projekten. Jede Zeile hat deshalb eine Einschätzung:

- **sehr wahrscheinlich ungenutzt**: nicht öffentlich, in einer Sprache mit genauen Verwendungen. Hier lohnt der erste Blick.
- **öffentlich**: kann von außerhalb des Projekts verwendet werden.
- **unsicher**: Die Verwendungen dieser Sprache sind eine Näherung (Python, C#, Kotlin).

Konstruktoren und Member, die ein anderes Member überschreiben oder implementieren, werden gar nicht aufgeführt: Sie werden über ihren Typ oder über das Member aufgerufen, für das sie stehen, und das kann die Zahl der direkten Verwendungen nicht zeigen. Das gilt auch, wenn die Basis außerhalb des Projekts liegt (`override` in TypeScript), wenn ein Member nur durch seinen Namen ein Member der Basisklasse ersetzt, und für Klassen, die alle Methoden einer Schnittstelle haben, etwa ein Python-`Protocol`. Ebenfalls nicht aufgeführt werden die Methoden, die ein Framework beim Namen aufruft, zum Beispiel `connectedCallback` und `render` bei Web Components und Lit. Dateien mit der Endung `.testing.ts` gelten als Testcode.

Symbole, die nur Testcode benutzt, tragen die Begründung „nur getestet“; sie sind nicht tot, aber im Produktionscode ohne Verwendung, und lassen sich mit dem Filter „Nur getestet“ einzeln anzeigen. Neben der Einschätzung steht die **Begründung** der Zeile, zum Beispiel „privat, keine Verwendung in der Klasse oder Datei“ oder „öffentlich: Nutzer außerhalb des Projekts möglich“.

Prüfen Sie, bevor Sie löschen.

### Symbole bewusst behalten (Ausnahmeliste)

Der Knopf mit der Pinnadel („Bewusst behalten“) in einer Zeile fragt nach einem Grund und schreibt das Symbol in die Ausnahmeliste.

- Die Symbole der Liste bleiben aus der Rangliste heraus und sind standardmäßig ausgeblendet.
- Die Auswahl „Ausgenommene ausblenden“ über der Tabelle holt sie als erste Zeilen der Tabelle zurück, mit der Marke „ausgenommen“ und der Regel als Text.
- Zwei Symbolknöpfe in so einer Zeile zeigen die Regel (Auge) und heben den Eintrag wieder auf (Pfeil).
- Der Knopf schreibt einen Eintrag mit dem qualifizierten Namen und dem Grund, gefolgt vom Datum, damit die Liste wie ein Protokoll liest.
- Ein Symbol, dessen Name `*` oder `?` enthält, lässt sich nicht per Knopf behalten (der Eintrag würde mehr abdecken). Einen solchen Eintrag schreiben Sie von Hand.

Was bleiben soll, können Sie auch direkt in der `.codeskimr.toml` des Projekts eintragen, damit alle im Team dasselbe sehen:

```toml
[[unused.ignore]]
paths = ["Data/Migrations/**"]
reason = "vom Migrationswerkzeug aufgerufen"

[[unused.ignore]]
symbols = ["*.DesignTimeFactory"]
reason = "nur für dotnet ef"
```

`paths` sind Muster auf den Dateipfad, `symbols` Muster auf den qualifizierten Namen (`*` steht für beliebig viele Zeichen, `?` für genau eins). Mit beiden Listen müssen beide passen. Der Grund ist Pflicht. Solche Symbole stehen nicht mehr in der Zahl und der Liste; sie erscheinen nur, wenn „Ausgenommene ausblenden“ abgewählt ist, ganz oben in der Tabelle, mit der Regel zum Ansehen. Das gilt für Ordner-Projekte; ein Git-Projekt hat keine Projektdatei.

## Komplexität

Die Diagramme haben eine feste Höchstbreite, und der Text „Über dem Grenzwert“ steht links neben der Grenzlinie. Das Histogramm zeigt, wie viele Funktionen welche Komplexität haben; die Balken über dem Grenzwert (standardmäßig 10, `metrics.cyclomatic_medium_max`) sind markiert. Das Bild „Hotspots“ stellt die komplexesten Funktionen ihren Verwendungen gegenüber: Eine Funktion oben rechts ist komplex und viel verwendet, eine Änderung dort ist riskant. Der Punkt steht bei den sicheren Verwendungen, der Strich reicht bis zur Obergrenze.

## Hotspots

Der Reiter „Hotspots“ zeigt, welche Dateien sich oft ändern und zugleich komplex sind. Hier sammeln sich Fehler und Aufwand.

![Der Reiter Hotspots mit der Dateikarte und dem Seitenfenster](../../screenshots/hotspots/hotspots-petrol.png)

### So öffnen

Öffnen Sie **Statistiken** und wählen Sie den Reiter „Hotspots“.

### Aufbau

- Jede Datei ist eine Blase: Je weiter rechts sie steht, desto öfter hat sie sich im gewählten Zeitraum geändert; je höher sie steht, desto komplexer ist ihre schwerste Funktion; je größer sie ist, desto mehr Zeilen hat sie.
- Im roten Feld oben rechts liegen die Hotspots: Dateien, die sich in mindestens einem Fünftel der Scans geändert haben und deren Komplexität über dem Grenzwert liegt (`metrics.cyclomatic_medium_max`).
- Bei der Quelle „Scans“ heißt „geändert“: Die Datei hatte in einem Scan anderen Inhalt als im Scan davor. Ein Scan ohne Änderung zählt für keine Datei, und eine umbenannte oder verschobene Datei beginnt einen neuen Verlauf.
- Liest das Projekt seinen Git-Verlauf (Reiter „Git-Verlauf“ des Projekts), erscheint das Dropdown **Quelle** und beginnt mit „Git-Verlauf“: Dann ist eine Änderung ein Commit der letzten 1, 3, 6 oder 12 Monate, die Komplexität ist die des neuesten Scans, und im roten Feld liegen Dateien mit mindestens so vielen Commits wie Monaten (mindestens 3), deren Komplexität über dem Grenzwert liegt. Große Sammelcommits (über 30 Dateien) zählen nicht; Bots und reine Formatierungs-Commits werden noch nicht ausgenommen. Der Verlauf der Komplexität über die Scans gehört zur Quelle „Scans“. Ohne Git-Verlauf nutzt der Reiter die Scans wie bisher.
- Dateien, die sich im Zeitraum nicht geändert haben, stehen nicht in der Liste und nicht im Bild.
- Der Verlauf der Dateien wird mit jedem Scan gesammelt und bleibt erhalten, auch wenn alte Snapshots gelöscht werden.
- Das Bild erscheint, sobald mindestens fünf Scans ihn festgehalten haben. Bis dahin sagt der Reiter, wie viele es sind.

### Bedienung

- Als Zeitraum stehen die letzten 10, 30 oder 100 Scans zur Wahl, ebenso die Ansicht „Karte“ oder „Tabelle“, jeweils als Dropdown. Das Dropdown **Sprache** zeigt nur die Dateien einer Programmiersprache des Projekts. Gibt es weniger Scans als gewählt, nennt der Text darüber die tatsächliche Zahl („alle 8 bisherigen Scans“).
- „Tabelle“ zeigt dieselben Dateien als sortierbare Liste mit den Änderungen, der Komplexität jetzt und zu Beginn des Zeitraums, den Zeilen und dem Trend („wird schwerer“, „wird leichter“, „unverändert“).
- Die Spalte rechts zeigt die Zahlen der gewählten Datei, ihren Rang und die Komplexität über die Scans als Verlauf mit Achsen: ein Punkt je Scan (Datum im Tooltip, Wert am Punkt), gefüllt, wenn sich die Datei in diesem Scan geändert hat.
- Der Name einer Datei öffnet ihren ersten Typ im Explorer. Hat die Datei keinen Typ, ist der Name ausgegraut und der Tooltip nennt den Grund.

### Was Sie ablesen können

| Frage                                   | Antwort                                                                                                                 |
| --------------------------------------- | ----------------------------------------------------------------------------------------------------------------------- |
| Wo lohnt sich Aufräumen zuerst?         | Bei den Blasen im roten Feld: Sie ändern sich ständig und sind schwer zu verstehen, dort entstehen die meisten Fehler.  |
| Wo ist es ruhig?                        | Links unten liegen Dateien, die sich selten ändern und einfach sind; sie brauchen keine Aufmerksamkeit.                 |
| Was ist komplex, aber selten angefasst? | Eine komplexe Datei links oben ändert sich selten: Sie ist ein Risiko, wenn man sie anfassen muss, aber kein Brandherd. |
| Was ist oft geändert, aber einfach?     | Eine einfache Datei rechts ändert sich oft, etwa eine Konfiguration; das ist meist harmlos.                             |
| Wird die Lage besser oder schlechter?   | Der Trend in der Tabelle.                                                                                               |

### Beispiel

`order_service.rs` steht rechts oben, geändert in 14 von 30 Scans, Komplexität 31 gegenüber einem Grenzwert von 10, und der Trend sagt „wird schwerer“. Das ist der beste Kandidat, um die schwerste Funktion in kleinere zu teilen, bevor das nächste Vorhaben sie wieder anfasst.

## Änderungskopplung

Der Reiter „Änderungskopplung“ zeigt, welche Dateien sich in denselben Scans ändern, obwohl kein Code sie verbindet. In solchen versteckten Abhängigkeiten wird eine Änderung an der einen Stelle leicht an der anderen vergessen.

### So öffnen

Öffnen Sie **Statistiken** und wählen Sie den Reiter „Änderungskopplung“.

### Aufbau

- Jede Zeile ist ein Dateipaar. „Gemeinsame Scans“ zählt die Scans, in denen beide Dateien anderen Inhalt hatten als im Scan davor. „Kopplung“ ist der Anteil der Scans der seltener geänderten Datei, in denen sich auch die andere geändert hat.
- „Abhängigkeit im Code“ sagt, ob die Dateien aufeinander verweisen. „Versteckt“ heißt: Keine Verweise verbinden sie, in keiner Richtung, auch nicht über Brücken.
- Liest das Projekt seinen Git-Verlauf (Reiter „Git-Verlauf“ des Projekts), erscheint das Dropdown **Quelle** und beginnt mit „Git-Verlauf“: Die Paare kommen dann aus den Commits der letzten 3, 6, 12 oder 24 Monate, „Gemeinsame Commits“ zählt die Commits, die beide Dateien geändert haben, und die Schalter für große Scans und Programm-Updates entfallen. Diese Variante findet auch Paare mit Texten, Konfiguration und Datenbank-Skripten. Commits mit mehr als 30 Dateien bleiben außen vor; Bots werden noch nicht ausgenommen. Ohne Git-Verlauf oder mit der Quelle „Scans“ arbeitet der Reiter wie unten beschrieben.
- Die Quelle der Variante „Scans“ ist der Verlauf der Dateien, den jeder Scan festhält. Sie liest den Verlauf von Git nicht. Ein Scan kann mehrere Commits bündeln, deshalb können zwei Dateien gekoppelt wirken, die nur nacheinander geändert wurden: Lesen Sie die Liste als Hinweis, nicht als Beweis. Je öfter ein Projekt gescannt wird, desto genauer wird sie.
- Scans, in denen viele Dateien geändert wurden (ab 30), und Scans nach einem Programm-Update bleiben außen vor, weil sie alles miteinander koppeln würden; Scans mit mehr als 100 geänderten Dateien bleiben immer außen vor. Ein Paar braucht mindestens fünf gemeinsame Scans.

### Bedienung

- Als Zeitraum stehen die letzten 30, 100 oder 300 Scans zur Wahl, als Mindestzahl gemeinsamer Scans 3, 5, 10 oder 20. Das Dropdown **Sprache** schränkt die Paare auf Dateien einer Programmiersprache des Projekts ein.
- „Nur ohne Abhängigkeit im Code“ zeigt nur die versteckten Paare. Zwei weitere Schalter schalten das Auslassen großer Scans und von Scans nach einem Update ein und aus.
- Die Spalten lassen sich sortieren. Der Name einer Datei öffnet ihren ersten Typ im Explorer.
- Die Spalte rechts zeigt die Zahlen des gewählten Paares und seine letzten gemeinsamen Scans mit der Zahl der Dateien, die sich darin geändert haben.

### Was Sie ablesen können

| Frage                                                    | Antwort                                                                                                                                     |
| -------------------------------------------------------- | ------------------------------------------------------------------------------------------------------------------------------------------- |
| Welche Dateien hängen ohne den Code zusammen?            | Die Paare mit „versteckt“ und hoher Kopplung: Sie wurden in den meisten Scans gemeinsam geändert.                                           |
| Welche Paare sind zu erwarten?                           | Paare mit „Abhängigkeit“: Die Dateien verweisen aufeinander, gemeinsame Änderungen sind natürlich.                                          |
| Wie verlässlich ist die Liste?                           | Je mehr gemeinsame Scans und je mehr Scans insgesamt, desto verlässlicher; die Karte „Auflösung“ erinnert daran, dass je Scan gezählt wird. |
| Warum fehlt ein Paar, das ich für zusammengehörig halte? | Es hat weniger gemeinsame Scans als die Mindestzahl, oder die Scans, in denen es sich änderte, wurden als große Scans ausgelassen.          |

### Beispiel

`OrderService.cs` und `InvoiceTemplate.cs` haben sich in 37 der 43 Scans, in denen sich die Vorlage änderte, gemeinsam geändert, und kein Code verbindet sie. Wenn Sie die Bestellung ändern, prüfen Sie auch die Rechnungsvorlage.

## Wissensverteilung

Der Reiter „Wissensverteilung“ zeigt je Modul, wer die Zeilen geschrieben hat, die heute im Code stehen. Er beantwortet, wo Wissen nur bei einer Person liegt (der „Busfaktor“). Dazu muss der Git-Verlauf des Projekts eingeschaltet sein (Reiter „Git-Verlauf“ des Projekts) und ein Scan vorliegen.

### So öffnen

Öffnen Sie **Statistik** und wählen Sie den Reiter „Wissensverteilung“. Beim ersten Mal ist er leer: Drücken Sie **Wissensverteilung lesen**. Das Lesen läuft als Hintergrundprozess (siehe „Hintergrundprozesse“), macht für die Dateien des neuesten Scans nacheinander einen Blame und kann bei einem großen Projekt Minuten dauern. Es liest höchstens 3000 Dateien und höchstens 30 Minuten; stoppt es dort, gilt das Ergebnis als „unvollständig“ mit der Zahl der nicht gelesenen Dateien. Ein Abbruch oder ein Fehler lässt das letzte Ergebnis, wie es war. **Neu lesen** ersetzt es.

### Aufbau

- Ein Hinweis sagt, dass die Daten personenbezogen sind: Namen stehen nur in dieser Oberfläche, auf diesem Rechner. **Anzeige ändern** führt zur Einstellung des Projekts. Bei der Anzeige „Aus“ wird gar keine Person genannt, der Busfaktor und der Anteil der Zeilen ohne Person bleiben.
- Jede Zeile ist ein Modul (ein Namensraum; Dateien ohne Namensraum werden nach ihrem ersten Ordner als `(files)/<Ordner>` zusammengefasst). „Zeilen“ sind die Zeilen der gelesenen Dateien. Der Balken zeigt den Anteil jeder Person, dann die übrigen, dann die Zeilen ohne Person (älter als die Tiefe des Verlaufs, oder Bots).
- „Hauptautor“ ist die Person mit den meisten Zeilen im Modul samt Anteil. Ein Modul unter 200 Zeilen nennt keine Person; je Modul werden höchstens fünf Personen genannt, jede mit mindestens 5 %.
- „Busfaktor“ ist die kleinste Zahl von Personen, die zusammen mehr als die Hälfte der Zeilen halten. Der Hinweis lautet „nur eine Person“ bei 1, „knapp“ bei 2 und „Verlauf zu kurz“, wenn niemand die Hälfte der Zeilen hält.
- Die Farben stehen für den Rang im Modul (größter, zweiter, dritter Anteil), nie für eine Person: Die Oberfläche verfolgt keine Person von Modul zu Modul, und es gibt weder eine Liste von Personen noch eine Rangliste.
- Außerhalb dieser Oberfläche (Exporte, MCP, REST, Konsole) ist eine Person ein Schlüssel, der in jedem Modul ein anderer ist, auch wenn das Projekt Namen in Exporten erlaubt.
- Die Hinweise „unvollständig“ und „das Repository hat sich seither geändert“ sagen, wann Sie neu lesen sollten.

### Bedienung

- **Wissensverteilung lesen** und **Neu lesen** starten das Lesen; solange es läuft, ist der Knopf grau. Stoppen können Sie es in der Liste der Hintergrundprozesse.
- **Anzeige ändern** und **Einstellungen öffnen** führen zum Reiter „Git-Verlauf“ des Projekts, wo Anzeige und Tiefe des Verlaufs stehen.
- Die Spaltenbreiten lassen sich ziehen.

### Was Sie ablesen können

| Frage                            | Antwort                                                                                          |
| -------------------------------- | ------------------------------------------------------------------------------------------------ |
| Wo hält eine Person fast alles?  | Module mit dem Hinweis „nur eine Person“ und Busfaktor 1.                                        |
| Ist eine gute Verteilung echt?   | Prüfen Sie die Zeilen: Ein kleines Modul oder ein kurzer Verlauf sagt wenig („Verlauf zu kurz“). |
| Warum wird keine Person genannt? | Die Anzeige ist „Aus“, das Modul hat weniger als 200 Zeilen, oder niemand erreicht 5 %.          |

### Beispiel

Im Modul `Shop.Pricing` hält eine Person 88 % der Zeilen: Busfaktor 1, Hinweis „nur eine Person“. Planen Sie dort eine zweite Person ein, bevor die erste ausfällt.

### Grenzen

Der Anteil ist der Anteil der Zeilen, die `git blame` heute einer Person zuordnet. Die Ignorierliste `.git-blame-ignore-revs` und Bots werden noch nicht herausgefiltert; Dateien, deren Blame an eine Grenze stößt (zu groß, zu langsam), zählen nicht und erscheinen als „Dateien nicht gelesen“. Zeit und Tiefe des Verlaufs sind Einstellungen des Projekts.

## Code-Karte

Der Reiter „Code-Karte“ zeigt das ganze Projekt auf einen Blick. Jede Datei ist eine Fläche.

![Die Code-Karte der Dateien nach Zeilen und Komplexität](../../screenshots/code-map/code-map-petrol.png)

### So öffnen

Öffnen Sie **Statistiken** und wählen Sie den Reiter „Code-Karte“.

### Aufbau

- Die Karte öffnet mit der Übersicht: eine Fläche je Ordner (die ersten zwei Ordner des Pfads; eine Datei ohne Ordner steht in der Gruppe „.“), soweit Platz ist mit Name, Zeilen und Zahl der Dateien. Ihre Farbe ist die nach Zeilen gemittelte Komplexität ihrer Dateien.
- Ein Klick auf einen Ordner zeigt seinen Inhalt: die Unterordner als Rahmen mit ihren Dateien. Eine Überschrift, die nicht passt, wird gekürzt; ein Rahmen, der für eine Überschrift zu klein ist, hat keine, sein Tooltip nennt ihn.
- Kleine Dateien sind je Ordner zu einer schraffierten Fläche „+ n“ gebündelt; sie behält ihre Zeilen und die höchste Komplexität darunter. Ein Klick auf die Fläche (oder Eingabe auf der Tastatur) zeigt die gebündelten Dateien einzeln; im Pfad über der Karte erscheint dafür ein eigener Schritt, ein Klick darauf oder Esc geht zurück.
- Die Größe einer Fläche sind die Zeilen der Datei.
- Die Farbe ist die höchste zyklomatische Komplexität ihrer Funktionen und Methoden, in sechs Stufen im Verhältnis zum Grenzwert (`metrics.cyclomatic_medium_max`): je dunkler die Fläche, desto schwerer die Datei. Die Legende über dem Bild nennt die Stufen.
- Große Flächen zeigen den Dateinamen, der Tooltip jeder Fläche nennt die Datei mit Zeilen und Komplexität.
- Testdateien zählen mit.

### Bedienung

- Öffnen Sie einen Ordner mit einem Klick auf seine Fläche oder Überschrift oder mit Tab und `Enter`. Über der Karte steht der Weg dorthin als Brotkrumenleiste („Alle Ordner › src/api“), jeder Schritt außer dem letzten ist ein Link, `Esc` geht einen Ordner zurück, und das Dropdown „Ordner“ springt zu jedem Ordner.
- Wählen Sie eine Datei mit einem Klick oder mit Tab und `Enter`.
- Die Spalte rechts zeigt Datei, Zeilen, die Komplexität gegen den Grenzwert und die Ordnergruppe; der Knopf öffnet den ersten Typ der Datei im Explorer.
- Die Farbe „Verstöße“ ist ausgegraut; sie folgt in einer späteren Version.

### Was Sie ablesen können

| Frage                                           | Antwort                                                                                                                                                                              |
| ----------------------------------------------- | ------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------ |
| Wo liegt das Gewicht des Projekts?              | Große Flächen sind große Dateien; die Gruppen zeigen, welche Ordner den Hauptteil des Codes tragen.                                                                                  |
| Wo sitzt die Komplexität?                       | Dunkle Flächen sind Dateien mit einer schweren Funktion. Eine große, dunkle Fläche ist ein Kandidat zum Aufteilen, eine kleine dunkle Fläche meist eine einzelne knifflige Funktion. |
| Ist die Komplexität verteilt oder konzentriert? | Ein Ordner mit vielen hellen Flächen und einer dunklen sagt: Ein Ausreißer, kein Muster.                                                                                             |

### Beispiel

Im Ordner `src/billing` fällt eine dunkle Fläche auf, die doppelt so groß ist wie ihre Nachbarn. Ein Klick nennt `invoice.rs` mit 1 800 Zeilen und der Komplexität 27; der Knopf öffnet die Datei im Explorer, und Sie sehen, welche Funktion die Farbe verursacht.

### Grenzen

Gezeichnet werden nur die 2000 größten Dateien; ein Hinweis nennt die Zeilen der übrigen.
