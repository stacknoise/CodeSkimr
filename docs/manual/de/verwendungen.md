# Verwendungen

Verwendungen beantworten zwei Fragen zu einem Symbol: **Wer nutzt es?** und **Was erreicht eine Änderung daran?** Sie sind die Grundlage für Planung und für die Beurteilung der Wirkung eines Umbaus; deshalb kommt es darauf an, wie weit man ihnen trauen kann. Lesen Sie dazu den Abschnitt zur Verlässlichkeit unten.

## Öffnen und Werkzeugleiste

Wählen Sie im Explorer ein Member (oder einen Typ) und drücken `U`, klicken „Verwendungen“ oder klicken die Zahl der Verwendungen in der Membertabelle. Der Bildschirm zeigt die Verwendungen dieses Symbols, oben als [Graph](#der-graph), darunter als [Trefferliste](#die-trefferliste).

Die Werkzeugleiste gilt für beide:

- **Richtung:** beide, wer ruft auf (eingehend), was wird aufgerufen (ausgehend).
- **Tiefe:** 1, 2, 3 oder alle. Es beginnt bei 1: nur direkte Verwendungen, nicht die über ein anderes Symbol; wählen Sie mehr, um sie im Diagramm zu sehen (die Trefferliste zeigt immer nur direkte Verwendungen). „Alle“ wird am konfigurierten Höchstwert gekappt (`mcp.max_depth`, Vorgabe 5).
- **Tests zeigen:** Verweise aus Testcode bleiben weg, solange Sie das nicht einschalten.
- **Ebene:** Dieser Bildschirm ist die Ebene „Symbol“. „Namensräume“ öffnet die [Abhängigkeitskarte](abhaengigkeitskarte.md) auf der Namespace-Ebene, „Typen“ öffnet sie mit dem im Explorer gewählten Typ in der Mitte (ohne gewählten Typ ist der Knopf ausgeschaltet).

Jede Änderung liest die Verwendungen neu.

## Der Graph

Der Graph zeigt, wer ein Symbol nutzt und was es selbst nutzt, als Karten in Spalten. Er ist die Ansicht für die Frage, wer von einer Änderung betroffen ist.

![Der Bildschirm „Verwendungen“](../../screenshots/visual/usages-petrol.png)

### So öffnen

Der Graph steht oben auf dem Bildschirm „Verwendungen“ (Öffnen und Werkzeugleiste siehe oben).

### Aufbau

- Links steht eine Spalte je Schritt der Aufrufer, in der Mitte das Symbol im Fokus (gelber Ring), rechts eine Spalte je Schritt der Aufgerufenen.
- Eine Karte zeigt Typ- und Membername, Art, Schicht und die Zahl der Stellen.
- Je Spalte werden höchstens 30 Karten gezeichnet; die Überschrift sagt, wie viele weitere es gibt.
- Ein Verweis, der einen Zyklus schließt, wird aufgelistet, aber nicht rückwärts gezeichnet.

Die Linien:

| Farbe            | Bedeutung           |
| ---------------- | ------------------- |
| blau             | Aufrufe             |
| orange           | was der Fokus nutzt |
| violett          | Tests               |
| grau gestrichelt | vermutet            |

### Bedienung

- Ein Klick auf eine Karte macht dieses Symbol zum Fokus.
- Ein Klick auf einen Legendeneintrag blendet diese Linienart aus (der Eintrag wird grau und durchgestrichen), ein zweiter Klick blendet sie wieder ein.
- Die violetten Testlinien haben keinen Legendeneintrag und bleiben immer sichtbar.

### Was Sie ablesen können

| Frage                                   | Antwort                                                                                            |
| --------------------------------------- | -------------------------------------------------------------------------------------------------- |
| Wer ist betroffen, wenn ich das ändere? | Die Karten links sind die Aufrufer; mit Tiefe 2 oder 3 sehen Sie auch deren Aufrufer.              |
| Wie breit ist der Einfluss?             | Viele Karten in einer Spalte oder viele Schichten in den Karten heißen: Die Änderung strahlt weit. |
| Wird es getestet?                       | Violette Linien führen zu Tests. Gibt es keine, ist das Symbol nur indirekt abgesichert.           |
| Wie sicher ist das Bild?                | Graue gestrichelte Linien sind vermutet; prüfen Sie diese Stellen von Hand.                        |

### Beispiel

`Submit` hat links 6 Karten in 3 Schichten und eine violette Linie von einem Test. Ändern Sie die Signatur, kennen Sie die 6 Stellen, die Sie anpassen, und wissen, dass genau ein Test dazugehört.

## Die Trefferliste

Die Trefferliste nennt jede Stelle, an der das Symbol verwendet wird, mit Datei und Zeile. Sie ist die Ansicht für die Frage, wo Sie etwas anpassen müssen.

### So öffnen

Die Trefferliste steht unter dem Graphen auf dem Bildschirm „Verwendungen“.

### Aufbau

- Eine Zeile je Stelle: Art (Aufruf, Lesen, Schreiben, Test usw.), das aufrufende Symbol, Datei und Zeile und die Verlässlichkeit. Die Liste zeigt Datei und Zeile, nicht den Code selbst.
- Das Seitenfeld zeigt Signatur, die Beschreibung (den Dokumentationskommentar aus dem Code, nur wenn es einen gibt), Zahlen (Stellen, Dateien, Schichten), die **Auswirkung** einer Änderung (erreichte Symbole, Schichten, öffentliche Schnittstellen) und den Knopf „Im Explorer öffnen“. Konstanten, Eigenschaften und Schnittstellen-Member funktionieren wie Methoden.
- Stellen, die ein Symbol nur über eine [Brücken-Regel](bruecken.md) nutzen, stehen in einem eigenen Abschnitt „Stellen über Brücken-Regeln“ unter der Liste, mit der Art „Brücke“ und dem Zustand „deklariert“. Sie zählen nicht zu den Treffern und haben weder Zeile noch Sicherheit.

### Bedienung

- Ein Klick auf den Kopf einer Spalte sortiert die Liste danach (aufsteigend, beim zweiten Klick absteigend, beim dritten wieder in der Reihenfolge der Antwort). Die Pfeile auf der Tastatur folgen der Sortierung.
- Das Zahnrad rechts im Kopf der Liste blendet Spalten ein und aus und ändert ihre Reihenfolge. Das Symbol („Verwendet in“) steht immer vorn und bleibt sichtbar. Ein Band über der Liste sagt, wie viele Spalten fehlen, und zeigt sie mit „Alle zeigen“ wieder. Der Browser merkt sich die Wahl.
- Jede Spalte hat rechts einen Griff: Ziehen ändert die Breite, ein Doppelklick (oder die Eingabetaste auf dem Griff) passt die Spalte an ihre längste Zelle an (eine lange Codezeile wird dann ganz gezeigt, bis zur größten Breite). `Pos1` auf einem Griff stellt die Ausgangsbreiten wieder her.
- Ein Klick auf eine Zeile hebt im Diagramm den Pfad dieses Treffers hervor; alles andere tritt zurück.
- `F8` und `Umschalt+F8` springen durch die Treffer.
- `Enter` (oder Doppelklick) zeigt den gewählten Treffer im Explorer, oder das Symbol im Fokus, wenn keiner gewählt ist.

Der Filter „Sicherheit“ in der Werkzeugleiste hat drei Wahlmöglichkeiten: **Alle**, **Nur geprüft** und **Nur vermutet**. Jede zeigt, wie viele Treffer sie zeigen würde.

- Er wirkt im Browser auf die bereits gelesenen Treffer und grenzt nur die Liste ein, nicht das Diagramm.
- Er springt auf „Alle“ zurück, sobald ein anderes Symbol gezeigt wird.
- Ein Chip über der Liste sagt „Vorläufig: N von M Stellen ungeprüft“, solange ein Treffer nicht geprüft ist.

### Was Sie ablesen können

| Frage                                     | Antwort                                                                                                                       |
| ----------------------------------------- | ----------------------------------------------------------------------------------------------------------------------------- |
| Wo muss ich etwas anpassen?               | Jede Zeile nennt Datei und Zeile der Stelle; `Enter` zeigt sie im Explorer.                                                   |
| Was für eine Verwendung ist es?           | Die Art: Aufruf, Lesen, Schreiben oder Test.                                                                                  |
| Wie sicher ist die Stelle?                | Die Verlässlichkeit: geprüft, ungeprüft oder vermutet. Der Filter „Sicherheit“ zeigt nur geprüfte oder nur vermutete Stellen. |
| Wer nutzt das Symbol nur über eine Regel? | Der Abschnitt „Stellen über Brücken-Regeln“ unter der Liste.                                                                  |

### Beispiel

Die Liste zeigt 12 Stellen, der Chip sagt „Vorläufig: 5 von 12 Stellen ungeprüft“. Sie wählen „Nur geprüft“ und haben 7 Stellen, die sicher zu ändern sind. Dann wählen Sie „Nur vermutet“ und prüfen die übrigen von Hand: Mit `F8` springen Sie von Stelle zu Stelle, mit `Enter` öffnen Sie jede im Explorer.

## Verlässlichkeit: geprüft, ungeprüft, vermutet

CodeSkimr findet Verwendungen auf zwei Wegen. **Ebene 1** löst Namen ohne Typinformation auf: schnell, braucht nichts Installiertes, kann aber Verwendungen übersehen und falsche enthalten. **Ebene 2** übernimmt das Ergebnis des Werkzeugs der Sprache, das die Typen kennt ([Sprach-Indexer](indexer.md)). Jeder Treffer sagt, woher er stammt:

| Markierung    | Bedeutung                                                                                                                                        |
| ------------- | ------------------------------------------------------------------------------------------------------------------------------------------------ |
| **geprüft**   | Ebene 2 hat ihn geliefert; er ist so verlässlich wie das Werkzeug der Sprache                                                                    |
| **ungeprüft** | nur per Name gefunden; **nicht** von einem Compiler oder Indexer geprüft, kann falsch sein                                                       |
| **vermutet**  | Ebene 1 ist selbst unsicher (mehrere Symbole passen, oder der Aufruf läuft über eine Schnittstelle); ein ungeprüfter Treffer mit geringerem Wert |

Geprüfte Treffer stehen zuerst. Das Seitenfeld zählt die drei getrennt („N Stellen geprüft, M ungeprüft, davon K vermutet“).

**Solange kein Treffer der Antwort geprüft ist** (Ebene 2 hat dieses Symbol nicht geprüft: sie lief nicht, wurde übersprungen oder fand dazu nichts, [Sprach-Indexer](indexer.md)), ist jeder Treffer ungeprüft. Der Bildschirm sagt das und dass Ebene 2:

- bei `codeskimr scan` im Terminal läuft,
- bei einem Scan im Browser läuft (wenn sie eingeschaltet und bestätigt ist),
- bei einem Scan über MCP nie läuft.

Verwendungen und Auswirkung sind dann vorläufig und können unvollständig sein oder falsche Treffer enthalten. Nehmen Sie das für Entscheidungen ernst: Eine fehlende Verwendung kann heißen, dass Sie Code brechen, von dem Sie nichts wussten. Eine leere Liste ohne Ebene 2 schließt Verwendungen nicht aus.

Hat Ebene 2 für eine Datei gelaufen, sind ihre Treffer geprüft und stehen zuerst. Dateien, die sie nicht abdeckte (oder die sich danach änderten), bleiben ungeprüft; ein Projekt kann also beides zeigen.

**Rust ohne `Cargo.toml`.** Stufe 1 liest die Pakete eines Rust-Projekts aus seinen `Cargo.toml`-Dateien und behandelt einen Import mit jedem anderen Namen (`use tree_sitter::Node`) als Import aus einer Bibliothek, deren Typen nicht mit Ihren verwechselt werden. Enthält der Scan keine `Cargo.toml` (zum Beispiel nur einen Unterordner des Projekts), sind die Pakete unbekannt und kein Import gilt als Bibliotheksimport: Ein Name, den auch Ihr Projekt deklariert, bleibt dann offen und kann als vermuteter Treffer erscheinen. Scannen Sie den Ordner mit seiner `Cargo.toml` für das genauere Ergebnis.

## Dasselbe Wissen anderswo

MCP bietet Code-Agenten dieselben Daten mit derselben Unterscheidung ([MCP einrichten](mcp.md)). Der Lauf durch die Verwendungen folgt diesen Regeln: Ein Verweis wird einmal aufgelistet, ein früher erreichtes Symbol wird nicht erneut durchlaufen (Zyklen enden also), Verweise enden bei dem Symbol, das die Stelle enthält (die Verwendungen eines Typs enthalten nicht die seiner Member; fragen Sie die Member getrennt ab), und Verweise aus Tests zählen nur auf Wunsch, außer in der Auswirkung, die sie immer mitzählt.
