# Tests und Code

CodeSkimr kann Ihnen sagen, welche Tests ein Stück Code erreichen und welchen Code kein Test erreicht. Es arbeitet mit dem, was der Scan gefunden hat: den Aufrufen zwischen Symbolen und den Dateien, in denen Tests stehen. Es wird nichts ausgeführt und kein Git-Verlauf gelesen.

**Das ist keine Zeilenabdeckung.** „Erreicht“ heißt, dass ein Test den Code aufruft, direkt oder über anderen Code. Es heißt nicht, dass der Test prüft, was der Code tut. Aufrufe über Reflection, Konfiguration oder Injection sieht CodeSkimr nicht. Code, den kein Test erreicht, kann also trotzdem getestet sein, und Code, den ein Test erreicht, kann schlecht getestet sein.

## Der Bildschirm „Tests und Code“

Der Bildschirm listet die aufrufbaren Symbole Ihres Produktivcodes (Funktionen und Methoden, nicht der Code in Testdateien) danach, wie nah die Tests sie erreichen. Für ein gewähltes Symbol zeigt er die Tests, die es erreichen.

### So öffnen

Der Eintrag **Tests und Code** in der linken Leiste öffnet den Bildschirm für das aktive Projekt. Er braucht ein gescanntes Projekt; vor dem ersten Scan steht das dort. Während der allerersten Scan läuft, ist der Eintrag ausgegraut.

### Aufbau

Vier Karten oben zeigen die Zahlen des Projekts: den Anteil der aufrufbaren Symbole, die ein Test erreicht, wie viele kein Test erreicht (und wie viele davon öffentlich sind), wie viele ein Test erst über drei oder mehr Schritte erreicht und wie viele Tests es gibt.

Unter den Filtern listet eine Tabelle die aufrufbaren Symbole mit den Spalten Symbol, Datei, Sichtbarkeit, Verwendungen und Zustand. Der Zustand ist **erreicht** (ein Test ist höchstens zwei Schritte entfernt), **nur indirekt** (drei Schritte oder mehr) oder **nicht erreicht**. Neben einem erreichten Symbol sagt ein Chip, ob jeder Aufruf auf dem Weg vom Test **geprüft** ist oder mindestens einer nur **vermutet**.

Rechts zeigt eine Seitenleiste die Tests, die das gewählte Symbol erreichen: die nächsten zuerst, jeweils mit der Zahl der Schritte, dem Chip und dem ersten Aufruf ihres Wegs. Die Breite ändern Sie am Griff an ihrem linken Rand.

### Bedienung

- **Anzeigen** wählt, was die Tabelle listet: nicht erreicht oder nur indirekt (der Start), nicht erreicht, nur indirekt oder alle aufrufbaren Symbole.
- **Sichtbarkeit** schränkt die Tabelle auf öffentliche, interne, geschützte oder private Symbole ein.
- **Sprache** schränkt die Tabelle auf Symbole einer Programmiersprache des Projekts ein.
- **Nur geprüfte Aufrufe** zählt nur Wege aus geprüften Aufrufen; ein vermuteter Weg zählt als keiner.
- Ein Klick auf einen Spaltenkopf sortiert die ganze Liste, nicht nur das Gezeigte; der Griff am Rand eines Kopfes ändert die Breite der Spalte.
- Ein Klick auf eine Zeile wählt das Symbol für die Seitenleiste. Ein Klick auf den **Namen** eines Symbols zeigt es im Explorer; das gilt auch für den Namen eines Tests in der Seitenleiste.

Dieselben Fragen lassen sich auf der Kommandozeile mit `codeskimr tests` und von Agenten mit dem MCP-Werkzeug `find_tests` stellen (siehe die Kapitel zu MCP und zur Kommandozeile).

### Was Sie ablesen können

| Frage                                                        | Antwort                                                                                                       |
| ------------------------------------------------------------ | ------------------------------------------------------------------------------------------------------------- |
| Wie viel vom Code erreichen die Tests?                       | Die erste Karte: der Anteil der aufrufbaren Symbole mit einem Test in beliebiger Entfernung.                  |
| Welcher öffentliche Code hat gar keinen Test?                | Filter **Nicht erreicht** und **Sichtbarkeit** öffentlich; die zweite Karte nennt die Zahl.                   |
| Welchen Code erreichen Tests nur von weit weg?               | Filter **Nur indirekt**; je mehr Schritte, desto unwahrscheinlicher schaut ein Test den Code selbst an.       |
| Welche Tests würden eine Änderung an diesem Symbol bemerken? | Symbol wählen; die Seitenleiste listet die Tests, die nächsten zuerst, mit dem ersten Aufruf je Test.         |
| Kann ich mich auf einen Weg vom Test zum Code verlassen?     | Der Chip: **geprüft** heißt, jeder Aufruf auf dem Weg ist sicher, **vermutet**, einer ist nur wahrscheinlich. |

### Beispiel

Sie wollen `Shop.Cart.Remove` ändern. In der Tabelle wählen Sie es, und die Seitenleiste listet zwei Tests: `CartTests.RemovesItem` zwei Schritte entfernt und `CheckoutTests.Pays` über fünf Schritte. Den ersten Test lesen Sie, bevor Sie die Methode ändern; der zweite würde eine kaputte Kasse nur zufällig bemerken.

### Grenzen

- Gezählt werden nur aufrufbare Symbole des Produktivcodes; Code in Testdateien ist der Ausgangspunkt, kein Ergebnis.
- Ein Aufruf, den der Scan nicht gefunden hat (Reflection, Konfiguration, Injection, Aufrufe zwischen Sprachen ohne Brücke), ist kein Weg. Solcher Code erscheint als nicht erreicht.
- Die Wege werden bis zu acht Schritte weit von einem Test verfolgt; weiter entfernter Code gilt als nicht erreicht.
- Ein sehr großes Projekt (über vier Millionen Verweise) wird nicht gezählt; der Bildschirm sagt das, und seine Zahlen sagen nichts über die Tests.
- Schlägt die Zählung nach einem Scan fehl, sagt der Bildschirm das auch und zeigt kein Symbol als erreicht.
- Die Zahlen gehören zum neuesten Scan. Nach einem neuen Scan werden sie neu gelesen.
