# Pfad

Die Seite **Pfad** beantwortet eine Frage: Wie kommt der Code von einem Symbol zu einem anderen? Sie folgt den Verweisen, die der Scan gefunden hat, und braucht daher ein gescanntes Projekt.

## Die Seite „Pfad“

Der Pfad zeigt die kürzeste Kette von einem Symbol zu einem anderen: Wie kommt der Code von hier nach dort? Er folgt Schritt für Schritt den Verweisen, die der Scan gefunden hat: Aufrufen, Lese- und Schreibzugriffen auf Felder und der Verwendung von Typen. Er sagt zu jedem Schritt, wie er verwendet wird und wie sicher er ist.

![Der Pfad von `Basket.Total` nach `Pricing.Price` mit seinem Schritt](../../screenshots/call-path/call-path-petrol.png)

### So öffnen

- Öffnen Sie im Explorer eine Funktion oder Methode und öffnen Sie das Dropdown **Pfad** und wählen Sie **Vom Objekt** oder **Zum Objekt**. Der Eintrag füllt ein Ende, leert das andere Ende und öffnet diese Seite. Das Kreuz neben einem Ende leert es wieder. Die Ansicht listet dann die Symbole auf, die zum anderen Ende passen; jede Zeile klappt wie bei den Snapshots mit dem Pfeil auf und zeigt die Schaltfläche **Als Ziel übernehmen** (bzw. **Als Start übernehmen**); nichts verschwindet, bis Sie übernehmen.
- Oder öffnen Sie **Pfad** in der linken Leiste, direkt unter **Abhängigkeiten**, und wählen dort beide Enden.

### Bedienung

- **Von** und **Nach** nennen die beiden Symbole, gekürzt auf den Namen des Symbols; der ganze Pfad steht im Tooltip. Der Lupen-Button neben jedem Ende öffnet die Suche; der Pfeile-Button vertauscht die Enden.
- Solange nur ein Ende gesetzt ist, listet die Ansicht die Symbole auf, die von ihm erreichbar sind oder es erreichen, die nächsten zuerst mit der Zahl der Schritte. Die Suche bietet dann nur diese Symbole an; das Suchfeld grenzt sie nach dem Namen ein. Wären beide Enden dasselbe Symbol, wird das andere Ende geleert.
- Gibt es in der gewählten Richtung keinen Pfad, aber in der Gegenrichtung, sagt die Ansicht das und bietet **Start und Ziel tauschen** an.
- **Tiefe** begrenzt, wie viele Schritte die Suche geht (bis 12), **Pfade**, wie viele Pfade sie auflistet (bis 5). Der kürzeste Pfad steht vorn.
- **Testcode mitzählen** lässt Verweise aus Tests als Schritte zählen; standardmäßig zählen sie nicht.
- **Zeigen** schaltet zwischen dem Ablaufdiagramm (Standard), den Schritten als Tabelle und dem Sequenzdiagramm des gewählten Pfads um. Das Ablaufdiagramm zeichnet die Schichten als Bahnen, jedes Symbol des Pfads als Kasten mit dem Chip **Geprüft** oder **Vermutet** und jeden Schritt als Pfeil, der nennt, wie er verwendet wird (Aufruf, Lesen, Schreiben, Verwendung eines Typs); ein vermuteter Schritt ist gestrichelt und zeigt die anderen möglichen Symbole blass unter seinem Ziel. Ein Klick auf einen Pfeil oder einen Kasten zeigt den Schritt unter dem Diagramm. Das Sequenzdiagramm zeichnet die Schritte des Pfads, ein Lesen, ein Schreiben oder die Verwendung eines Typs wie einen Aufruf; ein vermuteter Schritt ist gestrichelt.
- Eine Pfadzeile klappt wie ein Scan in der Liste der Snapshots auf: Der Pfeil links öffnet oder schließt ihre Schritte. Ein Schritt zeigt von jedem Symbol nur den Namen (der ganze Pfad steht im Tooltip); ein Klick auf einen Namen öffnet das Symbol im Explorer.
- Die Enden und die Grenzen stehen in der Adresse der Seite, sodass ein Link oder der Weg zurück die Seite wiederfindet, wie sie war.
- **Mit Stufe 2 prüfen** ist ausgegraut, wenn Stufe 2 für das Projekt nicht verfügbar ist oder jeder Schritt schon geprüft ist; der Tooltip sagt, was zutrifft.

| Wo            | Wie                                                                                               |
| ------------- | ------------------------------------------------------------------------------------------------- |
| Kommandozeile | `codeskimr path --from <Symbol> --to <Symbol>`; `--depth`, `--paths`, `--include-tests`, `--json` |
| Agenten (MCP) | `find_path` mit `from`, `to`, `depth`, `paths` und `include_tests`                                |

### Was Sie ablesen können

| Frage                                                   | Antwort                                                                                                                                                                                                                       |
| ------------------------------------------------------- | ----------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------- |
| Kommt der Code von A nach B?                            | Eine Pfadzeile sagt ja. Sie listet die Schritte der Reihe nach mit Datei und Zeile und sagt in der Spalte **Verwendung**, ob ein Schritt ein Aufruf, ein Lesen, ein Schreiben oder die Verwendung eines Typs ist.             |
| Wie sicher ist der Pfad?                                | Ein Schritt ist **Geprüft**, wenn der Verweis sicher ist oder Stufe 2 ihn erzeugt hat, und **Vermutet**, wenn der Scan nicht sicher ist, welches Symbol aufgerufen wird. Ein Pfad ist so sicher wie sein schwächster Schritt. |
| Welche Symbole könnte ein vermuteter Schritt erreichen? | Der Schritt listet die anderen Symbole, die die Stelle aufrufen kann. Eines davon kann das richtige sein.                                                                                                                     |
| Welche Schichten durchläuft der Pfad?                   | Die Zeile nennt die Schichten in der Reihenfolge, in der der Pfad sie durchläuft.                                                                                                                                             |
| Was heißt „kein Pfad“?                                  | Nur, dass der Scan innerhalb der Tiefe keine Kette gefunden hat. Aufrufe über Reflection, von außerhalb des Projekts oder über Namenstexte stehen nicht im Index, ein Pfad kann trotzdem existieren.                          |
| Was bedeutet der Hinweis auf die Grenze?                | Die Suche hat ihre Grenze erreicht. Ein kürzerer oder anderer Pfad kann existieren; erhöhen Sie die Tiefe oder engen Sie die Frage ein.                                                                                       |

### Beispiel

Sie wollen wissen, ob der Web-Controller die Datenbank erreicht. Sie drücken **Vom Objekt** bei `Shop.OrderController.Place` und wählen `Shop.OrderTable.Insert` als Ziel. Die Ansicht listet einen Pfad mit drei Schritten über `Shop.OrderService.Place`, als **Vermutet** gekennzeichnet, weil der zweite Schritt auch einen anderen Speicher aufrufen könnte. Ein Klick auf den Namen dieses Schritts listet die Alternativen; den richtigen öffnen Sie im Explorer.

### Grenzen

- Durchsucht wird nur das aktive Projekt, nicht mehrere zugleich.
- Der Pfad folgt Verweisen, nicht einem Lauf des Programms: Er zeigt, dass ein Aufruf möglich ist, nicht, dass er stattfindet.
