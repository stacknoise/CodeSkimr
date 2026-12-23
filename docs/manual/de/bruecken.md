# Brücken

![Die Seite „Brücken“](../../screenshots/bridges/bridges-petrol.png)

Eine Brücke sagt, dass Symbole zweier Sprachen einen Vertrag teilen, den kein Indexer sieht. Beispiele:

- eine Route, die ein C#-Dienst anbietet und ein TypeScript-Client aufruft,
- ein Schlüssel, den das Back-End festlegt und das Front-End liest,
- ein Ereignisname, den eine Seite sendet und die andere behandelt,
- ein Kommando, das eine Seite startet und die andere umsetzt.

Ohne Brücke zeigt CodeSkimr keine Verbindung zwischen den beiden Seiten. Mit einer zeigen sie die Seite „Verwendungen“, die Ansicht „Änderung“ und `find_usages` und `impact_of_change` des MCP-Servers (Feld `via_bridge`), jeweils als „über Brücke“ markiert.

Eine Brücke ist **deklariert**, nie geprüft: CodeSkimr schaut nicht in den Code, ob der Vertrag wirklich gilt. Es verknüpft die Symbole, die Ihre Regel beschreibt, und sonst nichts.

## Die Seite „Brücken“

Die Seite listet die Regeln, die Verknüpfungen zwischen Sprachen beschreiben, und die Verknüpfungen, die sie ergeben.

### So öffnen

Der Punkt **Brücken** in der linken Leiste öffnet die Seite für das aktive Projekt. Das Projekt muss gescannt sein; davor sagt die Seite das. Bei einem Git-Projekt schreibt der Knopf in die lokale Projektdatei von CodeSkimr, nicht in das Repository. Solange ein Scan läuft, gehört die Anzeige zum Scan davor; „Übernehmen“ ist dann aus.

### Aufbau

Der Reiter **Regeln** hat eine Karte je Regel: Name, Art (Route, Schlüssel, Name oder Kommando), Zahl der Verknüpfungen, den Vertrag in Worten, die Seite des Anbieters (wer den Vertrag anbietet) und die des Nutzers (wer ihn braucht) sowie die Knöpfe **Ändern** und **Löschen**. Eine Regel, die mehr Stellen verknüpfen würde, als die Grenze `bridges.max_links` (standardmäßig 500) erlaubt, trägt „zu breit, verknüpft nichts“; machen Sie eine Seite genauer.

Der Reiter **Verknüpfungen** ist eine Tabelle dessen, was die Regeln verknüpfen: Regel, Art, Nutzer, Anbieter, deren Dateien, Vertrag und Quelle. Sie sortiert nach jeder Spalte, und jede Spalte hat einen Griff für die Breite. Ein Klick auf den **Namen** eines Symbols zeigt es im Explorer; ein Klick sonst in der Zeile tut nichts. Die Tabelle zeigt je Regel eine Stichprobe; unten steht, wie viele der Verknüpfungen gezeigt werden.

**Wo Brücken genutzt werden und wo nicht**

Eine gespeicherte Regel wirkt an diesen Stellen:

- im Reiter **Verknüpfungen** dieser Seite;
- in der Seite **Verwendungen** (vom Explorer mit `U`): ein eigener Abschnitt „Stellen über Brücken-Regeln“ unter der Trefferliste, dazu der Chip „Über Brücke“ mit der Zahl in der Kopfzeile. Die Zeilen tragen die Art „Brücke“ und den Zustand „deklariert“; sie haben keine Zeilennummer und keine Sicherheit, denn kein Scan hat sie im Code gefunden. Ein Klick auf den Symbolnamen springt in den Explorer wie bei jeder Liste. Die Zahlen „sicher“ und „wahrscheinlich“ ändern sich nicht; die Seitenleiste nennt die Stellen über Brücken zusätzlich;
- in der Ansicht **Änderung**: Hat ein entferntes oder geändertes Symbol Nutzer über eine Brücke, zählt die Kachel „nicht angefasst“ sie getrennt („+ n über Brücke“), die Zeile der Tabelle nennt „n über Brücke offen“, und das Detail rechts hat einen eigenen Block mit der Marke „über Brücke“. „Nur mit offenen Stellen“ rechnet sie mit: ein Symbol, dessen einzige offene Stelle über eine Brücke läuft, bleibt in der Liste. Der Vergleich der Kennzahlen ist nicht betroffen;
- in den MCP-Werkzeugen `find_usages` und `impact_of_change`, die die Verknüpfungen getrennt von den gewöhnlichen Verwendungen im Feld `via_bridge` auflisten (jeder Eintrag ist `declared`, nie `certain` oder `verified`), in `impact_of_diff` (Felder `bridged` und `usages_bridged`) und in `get_bridges`;
- im Konsolenbefehl `codeskimr bridges` und im REST-Befehl `bridges.show`.

Überall gilt: Eine Brücke ist deklariert, nie geprüft, und wird **getrennt** von den sicheren und wahrscheinlichen Verwendungen gezählt. Brücken werden **nicht** genutzt in den Prüfungen der Regeln (Architekturregeln, Schichten und die Seite „Konventionen“); eine Brücke ändert deren Ergebnisse nicht. Die Verknüpfungen werden beim ersten Bedarf nach einem Scan berechnet und nur im Speicher gehalten; in der Datenbank stehen sie nicht.

### Bedienung

![Der Dialog für eine Brücken-Regel](../../screenshots/bridges/bridges-dialog-petrol.png)

**Regel hinzufügen** öffnet einen Dialog mit Name, Art, Vertrag, Grund (frei) und je Seite Sprache, Dateien und Symbolen.

- Je Zeile steht ein Muster: `*` für eine beliebige Zeichenfolge, `?` für ein Zeichen. Nichts wird als Code ausgeführt oder als regulärer Ausdruck gelesen.
- Jede Bedingung einer Seite muss für ein Symbol gelten, und jede Seite braucht mindestens eine.
- Kurz nach der letzten Taste zeigt der Dialog eine Vorschau: wie viele Verknüpfungen die Regel ergäbe und die Grenze, oder dass sie zu breit wäre.
- **Speichern** ist aus, mit Grund, solange Name, Vertrag oder eine Bedingung fehlt oder der Name vergeben ist.

Beim Speichern wird die Regel als `[[bridges.rule]]` in die `.codeskimr.toml` des Projekts geschrieben (bei einem Git-Projekt in die lokale Datei von CodeSkimr); Kommentare und übrige Tabellen bleiben. Löschen fragt vorher und entfernt die Regel aus der Datei.

Unter den Regeln bietet die Seite Vorschläge an, die Sie mit **Übernehmen** als neue Regel öffnen: siehe [Vorschläge](#vorschläge).

### Was Sie ablesen können

| Frage                                           | Antwort                                                                                                               |
| ----------------------------------------------- | --------------------------------------------------------------------------------------------------------------------- |
| Welche Verträge zwischen Sprachen sind erklärt? | Der Reiter **Regeln**: eine Karte je Regel mit Art, Vertrag und den Seiten des Anbieters und des Nutzers.             |
| Welche Symbole verknüpft eine Regel?            | Der Reiter **Verknüpfungen**: Regel, Art, Nutzer, Anbieter, deren Dateien, Vertrag und Quelle.                        |
| Wo wirkt eine Brücke?                           | Auf der Seite „Verwendungen“, in der Ansicht „Änderung“, in `find_usages` und `impact_of_change` (Feld `via_bridge`). |
| Wie sicher ist so eine Verbindung?              | Sie ist deklariert, nie geprüft, und wird getrennt von den sicheren und wahrscheinlichen Verwendungen gezählt.        |

### Beispiel

Ihr C#-Dienst bietet die Route `/orders` an, und ein TypeScript-Client ruft sie auf. Kein Indexer sieht diese Verbindung, also steht beim Symbol `OrdersController.List` keine Verwendung aus dem Client.

1. Unter den Regeln listet die Seite Vorschläge; einer findet das Attribut `[HttpGet("/orders")]` im Code. **Übernehmen** öffnet es als neue Regel.
2. Sie wählen die Seite des Nutzers: Sprache TypeScript, Dateien `web/src/api/*`. Nur Sie wissen, wer die Route aufruft.
3. Nach dem Speichern zeigt der Reiter „Verknüpfungen“ die Paare, und auf der Seite „Verwendungen“ von `OrdersController.List` steht ein Abschnitt „Stellen über Brücken-Regeln“ mit den Aufrufern aus dem Client. Sie sind als „deklariert“ gekennzeichnet, weil sie auf Ihrer Regel beruhen und nicht auf einem Fund im Code.

## Brücken eines Hauptprojekts

Bei einem Hauptprojekt verbinden Brücken die Unterprojekte miteinander: Das Back-End bietet eine Route an, das Web-Projekt ruft sie auf. Es ist die einzige Funktion, die über Unterprojekte hinweg arbeitet. Die Regeln stehen in der Projektdatei des Hauptprojekts, und jede Seite einer Regel nennt das Unterprojekt, in dem sie sucht, oder `*` für alle.

### So öffnen

**Brücken** in der linken Leiste, mit dem Hauptprojekt als aktivem Projekt. Die Seite öffnet auf dem Reiter **Diagramm**.

### Aufbau

Die Reiter heißen **Diagramm**, **Regeln** und **Verknüpfungen**. Gelesen wird immer der neueste Scan jedes Unterprojekts; ein Unterprojekt ohne Scan wartet, und die Regel sagt, auf welches.

### Bedienung

- Im **Diagramm** sind die Unterprojekte Kästen mit Namen und Alter ihres Scans. Die Verknüpfungen sind Pfeile vom Nutzer zum Anbieter; alle Pfeile sind gleich schlank, die Zahl der Verknüpfungen zeigt sich an der Deckkraft (der Pfeil mit den meisten Verknüpfungen ist voll deckend, die anderen verhältnismäßig blasser), das Etikett zählt sie nach Art („12 Routen · 5 Namen“). Wo kein Pfeil läuft, verbindet keine Regel die beiden Unterprojekte. Ein Klick auf einen Pfeil (oder `Enter`) füllt die Tabelle darunter mit seinen Verknüpfungen; zu Beginn ist der Pfeil mit den meisten Verknüpfungen gewählt. Ein zweiter Klick auf den gewählten Pfeil oder ein Klick auf die leere Fläche hebt die Wahl wieder auf.
- Der Dialog einer Regel hat je Seite ein Auswahlfeld „Unterprojekt“ (alle Namen alphabetisch, davor „alle“). Eine Regel lässt sich erst speichern, wenn beide Seiten eines nennen. In der Datei steht der Unterordner des Unterprojekts (`project = "backend"`), nicht sein Name; eine Umbenennung des Unterprojekts bricht deshalb keine Regel. Schreiben Sie von Hand ein falsches Unterprojekt in die Datei, meldet die Seite `CFG-114`, zeigt die Regeln ohne Verknüpfungen und lässt Sie sie im Dialog korrigieren.
- Liegen die letzten Scans der genannten Unterprojekte weiter auseinander als die Einstellung `projects.stale_hint` (Vorgabe: ein Tag), warnt ein Hinweis über den Regeln und nennt das älteste Unterprojekt; sein Knopf scannt es neu.
- Ein Klick auf den Namen eines Symbols in einer Tabelle öffnet es im Explorer seines Unterprojekts.
- In der Seite **Verwendungen** eines Symbols aus einem Unterprojekt stehen die Verknüpfungen in andere Unterprojekte im Abschnitt „Stellen über Brücken-Regeln“ mit dem Zusatz „Unterprojekt web“. Der Schalter „Brücken aus anderen Unterprojekten“ blendet sie aus; ein Klick auf den Namen öffnet das Symbol im anderen Unterprojekt.

### Was Sie ablesen können

| Frage                                            | Antwort                                                                                         |
| ------------------------------------------------ | ----------------------------------------------------------------------------------------------- |
| Welche Unterprojekte hängen voneinander ab?      | Das Diagramm: ein Pfeil vom Nutzer zum Anbieter, deckender bei mehr Verknüpfungen.                 |
| Was verbindet web mit backend?                   | Die Tabelle unter dem Diagramm nach einem Klick auf den Pfeil: Regel, Anbieter, Nutzer, Art.    |
| Warum fehlt eine Verknüpfung?                    | Die Regel nennt die Unterprojekte, die noch keinen Scan haben; ein Hinweis zeigt zu alte Scans. |
| Wo wirkt die Brücke eines anderen Unterprojekts? | In den Verwendungen: Zeilen mit dem Zusatz „Unterprojekt …“, abschaltbar.                       |

### Beispiel

Das Hauptprojekt `shop` hat die Unterprojekte `backend`, `web` und `mobile`. Eine Regel „orders“ sagt: Anbieter `backend` (Symbole `Orders.Get*`), Nutzer `*`.

1. Auf dem Diagramm laufen Pfeile von `web` und von `mobile` zu `backend`; der von `web` ist deckender, weil `web` mehr Routen aufruft.
2. Ein Klick auf den Pfeil von `web` füllt die Tabelle mit den Paaren, etwa `OrdersController.List` und `src/api/orders.ts`.
3. In den Verwendungen von `OrdersController.List` im Unterprojekt `backend` steht eine Zeile „Unterprojekt web“; ein Klick auf den Namen öffnet die Aufrufstelle im Explorer von `web`.

### Grenzen

- Das Hauptprojekt hat keine eigenen Schichten und keine eigenen Symbole; die Regeln anderer Seiten (Schichten, Konventionen) gelten je Unterprojekt.
- Verknüpfungen innerhalb eines Unterprojekts zeichnet das Diagramm nicht; sie stehen auf der Seite des Unterprojekts.
- Die Tabelle zeigt je Regel eine Stichprobe; die Zahl im Kopf ist die volle Anzahl.
- Das Diagramm zählt alle Verknüpfungen, auch die von Testcode.

## Vorschläge

Unter den Regeln listet die Seite **Vorschläge aus den Dateien des Projekts**, schon vor dem ersten Scan gefunden:

- `OpenAPI`-Dateien (JSON oder YAML): jede Operation mit `operationId`;
- `.proto`-Dateien: jeder `rpc` eines `service`;
- Routen-Attribute im Code: `[HttpGet("/orders")]` in C#, `@GetMapping("/orders")` in Java und Kotlin, `#[get("/orders")]` in Rust und `@app.get("/orders")` in Python.

**Übernehmen** öffnet einen Vorschlag als neue Regel; die Sprachen und bei Routen die Seite des Nutzers wählen Sie noch, denn nur Sie wissen, wer die Route aufruft. Nichts verknüpft, bevor Sie speichern. Ein Vorschlag ist nur ein Angebot, und die Python-Form kann auch einen Dekorator treffen, der keine Route ist.

- Hat die Suche eine Grenze erreicht, sagt eine Zeile, dass weitere Dateien fehlen können.
- Dateien, die zu groß oder zu tief verschachtelt sind, werden nicht gelesen; eine zweite Zeile nennt ihre Zahl, damit Sie wissen, warum dazu kein Vorschlag erscheint.
- Quelldateien in älterer Kodierung (etwa Windows-1252) werden trotzdem gelesen.

### Wie ein Vorschlag zustande kommt

- **Nur Text wird gelesen.** CodeSkimr schaut die Dateien im Projektordner so an, wie sie jetzt sind; kein Scan nötig und kein Raten, was der Code tut. Bei einem Git-Projekt liest CodeSkimr die Kopie, die es im eigenen Datenordner hält.
- **Welche Dateien.** `OpenAPI`-Dateien sind die, deren Name mit `openapi` oder `swagger` beginnt und auf `.json`, `.yaml` oder `.yml` endet; jede `.proto`-Datei zählt. In Quelldateien wird nach Routen-Attributen gesucht (bis 200 Dateien; eine Datei über 512 KB wird übersprungen). Die Suche geht höchstens 6 Ordner tief, nimmt höchstens 20 `OpenAPI`- und 20 `.proto`-Dateien und überspringt `.git`, `.claude`, `node_modules`, `target`, `dist`, `build` und `vendor`; die Suche nach Routen-Attributen überspringt außerdem die Ordner aus `scan.excluded_folders`.
- **Wann ein Vorschlag erscheint.** Eine `OpenAPI`-Operation ergibt nur einen, wenn sie eine `operationId` hat; Operationen ohne werden gezählt, nicht erraten. Ein Aufruf eines `service` in einer `.proto`-Datei ergibt einen. Ein Routen-Attribut ergibt einen, wenn die nächste Deklaration einen Namen hat. Dieselbe `operationId` zweimal ergibt einen Vorschlag.
- **Was er enthält.** Die Art ist `route` (bei `.proto` `name`), der Vertrag Methode und Pfad, etwa `GET /orders/{id}`. Der Name ist `openapi-` oder `proto-` plus die Id. Bei `OpenAPI` und `.proto` bekommen beide Seiten die Symbolnamen, die die Id nahelegt (`getOrder`, `GetOrder`: wie geschrieben, erster Buchstabe groß, erster Buchstabe klein); bei einem Routen-Attribut ist die Seite des Anbieters Datei, Sprache und Handler, die Seite des Nutzers bleibt leer. Eine Sprache ist nicht gewählt, und kein Vorschlag verknüpft etwas.
- **Was fehlt.** Ein Vorschlag, dessen Namen schon eine Regel des Projekts hat, wird ausgeblendet. Wurde eine Grenze oben erreicht, sagt die Zeile „Die Suche hat eine Grenze erreicht“ das.

## Auf der Konsole und für Agenten

Dieselbe Antwort liefert das MCP-Werkzeug `get_bridges` und die Konsole; Regeln lassen sich auch von Hand in der Datei schreiben.
