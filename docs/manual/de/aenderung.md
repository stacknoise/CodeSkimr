# Änderung

Die Ansicht „Änderung“ vergleicht zwei Snapshots des geöffneten Projekts und zeigt, was der Unterschied trifft. Sie beantwortet die Frage „Was bricht, wenn ich das übernehme?“. Der Eintrag in der Navigationsleiste ist verfügbar, sobald ein Projekt geöffnet ist.

![Was eine Änderung trifft](../../screenshots/change/impact-petrol.png)

## Welche Snapshots verglichen werden

CodeSkimr bewahrt die letzten Snapshots eines Projekts auf (standardmäßig fünf). Ein Snapshot ist das, was ein Scan mit Änderungen gespeichert hat.

- Die Auswahlfelder „Basis (vorher)“ und „Ziel (nachher)“ bieten nur Snapshots an, jeden einmal. Haben Sie in der Snapshot-Liste mehrere Snapshots angehakt, ersetzt eine Zeitleiste die beiden Felder: Sie zeigt alle gewählten Snapshots in zeitlicher Reihenfolge (Basis, zwischendurch, Ziel) und ihre Anzahl, Ein Klick auf einen Punkt (außer der Basis) zeigt nur Symbole, deren Zielstand aus diesem Snapshot stammt, ein zweiter Klick hebt das auf (nicht im Reiter „Kennzahlen“). Im Reiter „Vergleich“ nennt die Spalte „Stand aus“ je Zeile den Snapshot, aus dem der Zielstand kommt. „Auswahl ändern“ führt zurück zur Liste. Ein Scan ohne Änderung legt keinen neuen Snapshot an und taucht deshalb hier nicht auf; die einzelnen Scans stehen im Reiter „Scan“ der Projektseite.
- Die Ansicht vergleicht den neuesten Snapshot mit dem davor. Hat sich dazwischen nichts geändert, sagt sie das. Dann steht der neueste Snapshot auf beiden Seiten. Ist der Vergleich mit dem davor nicht möglich, weil der ältere andere Namensregeln benutzt hat, bleibt der neueste als Ziel gewählt und ein Hinweis bittet um eine passende Basis; ein Fehler erscheint nur für ein Paar, das Sie selbst gewählt haben, und verschwindet, sobald Sie das Paar oder das Projekt wechseln.
- Im Reiter „Vergleich“ lassen sich zwei beliebige aufbewahrte Snapshots wählen: Die Basis ist der ältere, das Ziel der neuere.
- Das Projekt braucht mindestens zwei Snapshots.

Der Reiter „Scan“ der Projektseite listet die letzten Scans und die aufbewahrten Snapshots. Der Knopf „Mit aktuellem vergleichen“ in einer Zeile öffnet diese Ansicht mit diesem Snapshot als Basis und dem neuesten als Ziel.

## Auswirkung

Der Reiter „Auswirkung“ zeigt, welche Symbole sich zwischen zwei Snapshots geändert haben und welche Stellen im Code das trifft. Er ist die Ansicht für die Frage, was bricht, wenn Sie eine Änderung übernehmen. Haben Sie in der Snapshot-Liste mehrere neuere Snapshots angehakt, zeigt der Reiter die Auswirkung des kombinierten Ziels; die Stellen werden wie bisher im älteren Snapshot gelesen.

### So öffnen

Öffnen Sie in der linken Leiste **Änderung** (verfügbar, sobald ein Projekt geöffnet ist). Der Reiter „Auswirkung“ ist die Vorgabe und vergleicht den neuesten Snapshot mit dem davor.

### Aufbau

Oben stehen fünf Kennzahlen:

- die geänderten Symbole (neu, geändert, entfernt),
- wie viele davon öffentlich sind,
- die Verwendungen, die sie treffen,
- die nicht angepassten Stellen,
- die Dateien, die sie enthalten.

Die Tabelle listet jedes entfernte, geänderte oder neue Symbol mit der Art der Änderung, der Sichtbarkeit und dem Zustand seiner Verwendungen: „n offen“ oder „angepasst“.

Wer eine Zeile wählt, mit der Maus oder den Pfeiltasten, sieht rechts:

- was sich geändert hat: die alte und die neue Signatur, mit den Syntaxfarben der Sprache wie im Explorer, Vorzeichen davor und rot oder grün hinterlegt,
- die direkten Verwendungen des Symbols, nach Datei gruppiert, mit der Sicherheit des Index („sicher“ oder „wahrscheinlich“).

Eine Verwendung ist „angepasst“, wenn das Symbol, das sie enthält, im selben Unterschied selbst geändert, verschoben oder entfernt wurde, sonst „nicht angefasst“. **Die nicht angefassten Verwendungen sind die Prüfliste**: Stellen, die das geänderte Symbol verwenden, aber nicht geändert wurden. „Nur offene“ zeigt genau diese, „Alle“ jede Verwendung.

**Wie gezählt wird**

- Verwendet eine Zeile das Symbol mehrmals (zum Beispiel zweimal in Zeile 40), steht sie einmal da, mit dem Chip „×2“ (der Tooltip nennt die Spalten). In der Konsole (`codeskimr change`) und im Markdown-Text ist es ebenso.
- Gezählt werden die Stellen, nicht die Zeilen: „3 Stellen offen“ kann zwei Zeilen sein. Die Antwort von REST und MCP bleibt eine Liste mit jeder Stelle samt Spalte.
- Stellen, die ein Symbol nur über eine [Brücken-Regel](bruecken.md) nutzen, zählt die Ansicht getrennt („+ n über Brücke“). Sie sind deklariert, nicht gefunden, und kein „sicher“ oder „wahrscheinlich“.

**Wann es keine Prüfliste gibt.** Ein Symbol, dessen Inhalt sich geändert hat, eine Konstante, die nur einen anderen Wert derselben Art hat (Chip „Wert“: gleicher Text vor dem Gleichheitszeichen, beide Werte Text, Zahl, Wahrheitswert, Liste oder Objekt mit gleichen obersten Schlüsseln), und ein neues Symbol haben keine Prüfliste, weil ihre Verwendungen durch diese Änderung nicht brechen können. Die Ansicht erklärt das selbst: Jeder Chip der Art der Änderung hat einen Tooltip. Bei einer Zeile mit nur geändertem Inhalt sagen die Tooltips, warum es keine Prüfliste und keine Zahl der Verwendungen („—“) gibt und warum das Detail leer ist: Gespeichert ist nur ein Hash des Inhalts, es ist also bekannt, dass der Rumpf sich geändert hat, aber nicht was.

Unter der Tabelle nennt die Ansicht neue Schichtverstöße und neue Schichtzyklen (Abhängigkeiten zwischen Schichten, die der Ziel-Scan hat und der Basis-Scan nicht hatte) sowie die kritischen Symbole, die der Unterschied berührt.

### Bedienung

**Lange Listen.** Die Tabelle und die Spalte rechts nutzen die Höhe bis zum unteren Fensterrand und haben je eine eigene Bildlaufleiste; Überschrift, Kennzahlen und Reiter bleiben stehen. Der Tabellenkopf bleibt oben, während die Zeilen scrollen.

**Sortieren und Breiten.** Ein Klick auf einen Spaltenkopf sortiert die Liste nach dieser Spalte; ein zweiter dreht die Reihenfolge um, ein dritter nimmt die Sortierung zurück. Die Zeilen folgen dann wieder der Reihenfolge der Antwort.

- Texte sortieren ohne Rücksicht auf Groß- und Kleinschreibung und mit Ziffern nach ihrem Wert. Zahlen beginnen mit der größten. Eine Zeile ohne Wert bleibt am Ende.
- Die Sortierung wirkt auf die Zeilen, die den Filter passieren, und das gewählte Symbol bleibt gewählt.
- Jede Spalte hat am rechten Rand einen Griff für ihre Breite (Pfeiltasten, wenn er den Fokus hat, `Pos1` oder Doppelklick für die ersten Breiten). Die Breiten merkt sich der Browser.
- Beide Listen haben das.

**Filter.** Die Zeile über der Tabelle grenzt die Liste ein:

- eine Suche im qualifizierten Namen (irgendwo im Namen, Groß- und Kleinschreibung egal),
- die Art der Änderung (neu, geändert, entfernt, verschoben),
- die Art des Symbols (der Buchstabe des Abzeichens und die Art, etwa `M · method`),
- „Nur öffentliche“ und „Nur mit offenen Stellen“ (Symbole mit nicht angefassten Stellen).

„Filter zurücksetzen“ nimmt alle Auswahlen zurück. Die Zahl sagt, wie viele Zeilen durchkommen: „123 von 2.305“.

- Der Filter wirkt auf dem Server, bevor die Listen auf `compare.max_symbols` gekürzt werden (kurz nach der letzten Änderung, damit nicht jeder Buchstabe eine Anfrage auslöst). Eine Suche findet also jeden Treffer. Sind schon die Treffer mehr als `compare.max_symbols`, steht dort „123 von 780 aufgelisteten (2.305 insgesamt)“.
- Wird das gewählte Symbol ausgefiltert, springt die Auswahl auf das erste, das übrig bleibt. Bleibt keines übrig, sagt die Liste das und die Spalte rechts bleibt leer.
- Der Filter ist mit der Tastatur bedienbar: `Tab` erreicht Felder und Knöpfe, `Leertaste` oder `Eingabe` drücken einen Knopf, die Pfeiltasten in der Tabelle wählen eine Zeile.

Der Knopf „Als Markdown kopieren“ oben rechts kopiert die Auswirkung als Text für einen Kommentar zu einem Pull Request: die Zahlen, die Symbole, die Sie zuerst ansehen sollten, mit ihren Gründen, die Prüfliste der nicht angefassten Stellen, neue Schichtverstöße und Zyklen. Es ist der Text, den `codeskimr change --markdown` ausgibt, in der Sprache der Ansicht. Der Knopf meldet „Kopiert“ oder „Nicht kopiert“, wenn der Browser die Zwischenablage verweigert.

### Was Sie ablesen können

| Frage                               | Antwort                                                                                                                    |
| ----------------------------------- | -------------------------------------------------------------------------------------------------------------------------- |
| Was bricht, wenn ich das übernehme? | Die Kennzahlen oben: geänderte Symbole, davon öffentliche, getroffene Verwendungen und die nicht angepassten Stellen.      |
| Wo muss ich noch etwas anpassen?    | Die nicht angefassten Verwendungen sind die Prüfliste; „Nur offene“ zeigt nur die Symbole, die welche haben.               |
| Was hat sich am Symbol geändert?    | Rechts stehen die alte und die neue Signatur, rot und grün hinterlegt.                                                     |
| Wie sicher ist eine Stelle?         | Jede Verwendung ist „sicher“ oder „wahrscheinlich“.                                                                        |
| Trifft die Änderung die Schichten?  | Unter der Tabelle stehen neue Schichtverstöße, neue Schichtzyklen und die kritischen Symbole, die der Unterschied berührt. |

### Beispiel

Sie haben `OrderService.Submit` um den Parameter `priority` erweitert und neu gescannt.

1. Öffnen Sie „Änderung“. Die Kennzahlen sagen: 1 Symbol geändert, 1 öffentlich, 9 Verwendungen betroffen, 6 davon nicht angepasst.
2. Wählen Sie die Zeile `OrderService.Submit`. Rechts stehen die alte und die neue Signatur.
3. „Nur offene“ zeigt die sechs Stellen, die `Submit` noch mit der alten Form aufrufen. Das ist Ihre Prüfliste: Öffnen Sie eine nach der anderen im Explorer und passen Sie sie an.
4. Scannen Sie danach neu und vergleichen Sie den neuen Snapshot mit dem Ausgangsstand: Die Zahl der offenen Stellen gehört zu diesem Vergleich und sinkt mit jeder angepassten Stelle. Bei 0 haben Sie alles angefasst, was CodeSkimr sehen kann. Aufrufe über Reflection oder aus anderen Repositories sieht es nicht.

### Grenzen

- Bekannt sind nur direkte Verwendungen. Aufrufe über Reflection, in Zeichenketten oder aus anderen Repositories sieht der Vergleich nicht; die Ansicht sagt das.
- Wurde eine Liste auf ihre Grenze gekürzt (`compare.max_symbols`, `compare.max_usages` in der Konfiguration), sagt eine Zeile es.

## Vergleich

Der Reiter „Vergleich“ zeigt, welche Symbole zwischen zwei beliebigen Snapshots neu, geändert, entfernt oder verschoben sind.

![Der Vergleich zweier Scans](../../screenshots/change/compare-petrol.png)

### So öffnen

Wählen Sie in der Ansicht „Änderung“ den Reiter **Vergleich** und dort die beiden Snapshots.

### Aufbau

Die beiden Auswahlfelder wählen die Snapshots; „Vergleichen“ liest den Vergleich neu. Die vier Zahlen zählen die neuen, geänderten, entfernten und verschobenen Symbole. Die Liste zeigt jedes Symbol mit dem Grund (Signatur, Sichtbarkeit, Wert oder Inhalt; eine geänderte Parameterliste zählt als geänderte Signatur; ein verschobenes Symbol zeigt seine alte und neue Datei). Zwei Symbole sind dasselbe Symbol, wenn Art, qualifizierter Name und Parametertypen gleich sind. Was danach übrig bleibt, wird noch einmal gepaart: Ein Typ oder eine Funktion mit gleicher Art, gleichem Namen und gleicher Signatur, die genau einmal entfernt und genau einmal neu ist, gilt als verschoben (Chip „Nach Name und Form“), samt ihren Mitgliedern. Das ist eine begründete Annahme, keine Gewissheit. Ein umbenanntes Symbol erscheint weiter als entfernt und neu.

Die erste Spalte „Risiko“ zeigt je Symbol die Stufe der Aufmerksamkeit: **Hoch** (mindestens ein harter Grund: als kritisch markiert, Schichtverstoß oder geänderte Schnittstelle mit offenen Verwendungen), **Mittel** (mehrere weiche Gründe, zum Beispiel viele Aufrufer, eine deutlich gestiegene Komplexität, eine Datei, die ein Hotspot ist, wie in der Ansicht Hotspots, oder ein Symbol, das kein Test erreicht) oder **Routine**. Daneben stehen die Gründe, der Tooltip nennt sie ebenfalls. Es gibt keine Punktzahl. „Kein Test erreicht es“ kommt aus der gezählten Testreichweite des neuesten Ziel-Snapshots; ist sie dort nicht gezählt, bekommt kein Symbol diesen Grund. Der Grund „Neuer Befund der Konventionsprüfung“ trifft ein Symbol, dessen Funktion im neuesten Ziel einen Befund hat, den die Baseline nicht hält und den die Basis nicht hatte; die Befunde speichert der Schritt nach dem Scan je Snapshot. Für einen Snapshot, der davor entstand oder nicht geprüft wurde, gibt es den Grund nicht, und ein Hinweis unter den Zahlen sagt das: ein fehlender Grund heißt dann nicht, dass es keinen neuen Befund gibt. Hat sich die Baseline zwischen Basis und Ziel geändert, kann ein Befund, den die Baseline jetzt hält oder nicht mehr hält, als neu erscheinen. Der Grund „Schichtverstoß“ trifft ein geändertes oder neues Symbol, das über einen neu entstandenen Verstoß oder Zyklus zwischen zwei Schichten in die andere Schicht verweist (mit den Schichten des Projekts von jetzt). Änderungen nur an Inhalt oder Wert bleiben Routine, solange kein harter Grund zutrifft. Über der Liste zählen drei Zahlen die Stufen. „Nur Hoch“ in der Filterzeile blendet alles andere aus, ein Klick auf den Spaltenkopf sortiert nach Stufe. Wurden die Verwendungen eines Symbols mit geänderter Schnittstelle nicht gelesen (etwa weil die Liste gekürzt oder gefiltert war), kann seine Stufe zu niedrig sein; ein Hinweis unter den Zahlen nennt, wie viele Symbole das betrifft. Die Schwellen stehen in den Parametern unter `compare.risk_many_callers` und `compare.risk_soft_for_medium`.

### Bedienung

Die Liste hat dieselbe Filterzeile, mit ausgegrautem „Nur mit offenen Stellen“, das ein Tooltip erklärt (der Vergleich hat keine Prüfliste), und dieselbe Bildlaufleiste. Ein Name oder eine Signatur, die breiter ist als die Liste, wird mit Auslassungspunkten gekürzt; der Tooltip zeigt den ganzen Text.

### Was Sie ablesen können

| Frage                                            | Antwort                                                                                                 |
| ------------------------------------------------ | ------------------------------------------------------------------------------------------------------- |
| Was ist neu, geändert, entfernt oder verschoben? | Die vier Zahlen oben und die Liste mit dem Grund (Signatur, Sichtbarkeit, Wert oder Inhalt).            |
| Wohin ist ein Symbol gezogen?                    | Ein verschobenes Symbol zeigt seine alte und neue Datei.                                                |
| Wurde ein Symbol umbenannt?                      | Es erscheint als entfernt und neu, denn Art, qualifizierter Name und Parametertypen müssen gleich sein. |

### Beispiel

Sie vergleichen den Snapshot von vor einer Woche mit dem heutigen. Die Zahlen sagen: 12 neu, 30 geändert, 3 entfernt, 2 verschoben. Sie wählen in der Filterzeile die Art „entfernt“ und sehen die drei Symbole mit dem Grund; eines davon taucht in der Liste „neu“ unter anderem Namen wieder auf, es wurde also umbenannt.

## Kennzahlen

Der Reiter „Kennzahlen“ zeigt, welche Objekte zwischen zwei Snapshots bei ihren Kennzahlen schlechter und welche besser geworden sind.

![Was sich verschlechtert und was sich verbessert hat](../../screenshots/change/metrics-petrol.png)

### So öffnen

Wählen Sie in der Ansicht „Änderung“ den Reiter **Kennzahlen**.

### Aufbau

Der Reiter „Kennzahlen“ beantwortet mit denselben zwei Snapshots eine zweite Frage: Welche Objekte sind bei ihren Kennzahlen schlechter geworden und welche besser? Verglichen werden Objekte, die in beiden Snapshots vorkommen (derselbe Schlüssel wie im Vergleich); neue und entfernte Objekte bleiben im Reiter „Vergleich“. Die vier Zahlen zählen die verschlechterten, die verbesserten, die unveränderten und die nicht vergleichbaren (neu und entfernt) Objekte. Haben Sie in der Snapshot-Liste mehrere neuere Snapshots angehakt, zählt der Reiter mit dem kombinierten Ziel: Ein Objekt gilt, wenn es in einem dieser Snapshots vorkommt, und der neueste Snapshot hat Vorrang.

Eine Kennzahl zählt erst ab einem Schwellwert als bewegt, damit die Änderung einer Zeile keine Verschlechterung ist: Komplexität ab 2, Wartbarkeitsindex ab 5 Punkten, ausgehende Kopplung ab 2, Stabilität ab 100 Promille und Zeilen nur, wenn das Objekt um 20 oder mehr gewachsen ist (Einstellungen `compare.metric_*`). Eine Bewegung über die Grenze der Bewertung (etwa Komplexität von „ok“ auf „schlecht“) ist mit „Grenze überschritten“ oder „wieder unter der Grenze“ markiert und steht vorn. Ein Objekt kann auf beiden Seiten stehen, wenn sich eine Kennzahl verschlechtert und eine andere verbessert hat.

### Bedienung

Die Chips grenzen beide Listen auf eine Kennzahl ein. Die Ebene bestimmt, was verglichen wird: Member (Zeilen, Komplexität, Wartbarkeit), Typen (dazu ausgehende Kopplung und Stabilität) oder Module (Kopplung und Stabilität). Kopplung und Stabilität gibt es für Member nicht; ihre Chips sind ausgegraut und ein Tooltip sagt warum, und eine gewählte Kennzahl springt beim Ebenenwechsel auf „Alle“ zurück.

Jede Liste ist eine Tabelle mit den Spalten Objekt, Datei, Kennzahl, Von → nach und Änderung, eine Zeile je bewegter Kennzahl. Sie folgt der Reihenfolge der Antwort (die stärkste Bewegung zuerst), bis ein Spaltenkopf gedrückt wird; Sortierung und Griffe für die Breiten funktionieren wie im Reiter „Auswirkung“. Die Kopfzeile einer Liste sagt, wie viele der Objekte aufgelistet sind („12 von 12“ oder „30 von 30 aufgelisteten (212 insgesamt)“, wenn die Antwort gekürzt wurde).

Der Knopf „Als Markdown kopieren“ kopiert die Listen als Text für einen Kommentar zu einem Pull Request, für die gewählte Ebene und Kennzahl. Ohne Antwort ist er ausgegraut und sagt warum. Es ist der Text, den `codeskimr compare --metrics --markdown` ausgibt.

### Was Sie ablesen können

| Frage                                   | Antwort                                                                                          |
| --------------------------------------- | ------------------------------------------------------------------------------------------------ |
| Was ist schwerer zu verstehen geworden? | Die verschlechterten Objekte, die stärkste Bewegung zuerst.                                      |
| Was ist besser geworden?                | Die verbesserten Objekte in der zweiten Liste.                                                   |
| Wurde eine Grenze überschritten?        | Die Markierung „Grenze überschritten“ oder „wieder unter der Grenze“; solche Zeilen stehen vorn. |
| Wie viel lässt sich nicht vergleichen?  | Die vierte Zahl: neue und entfernte Objekte, sie bleiben im Reiter „Vergleich“.                  |

### Beispiel

Die Methode `PriceCalculator.Total` steht in der Liste der verschlechterten Objekte: Die Komplexität ging von 8 auf 14, mit der Markierung „Grenze überschritten“. Ein Klick auf den Namen öffnet sie im Explorer, und Sie sehen, welche neue Verzweigung dazukam.

## Prüfung

Der Reiter „Prüfung“ hilft einer Person, eine Änderung Schritt für Schritt durchzusehen. Geben Sie einer Prüfung einen Namen und drücken Sie „Prüfung starten“: Jedes Symbol, das der Unterschied der gewählten Snapshots ändert, hinzufügt oder entfernt, wird zu einem Eintrag; die mit der größten Aufmerksamkeit kommen zuerst (hoch, dann mittel, dann Routine). Ein Eintrag, den es im neuesten Snapshot nicht mehr gibt, zeigt „entfernt“.

Unter der Prüfung wählen Sie, was geprüft werden soll: „Alles seit Release …“ (nur wenn das Projekt ein Release hat, das älter ist als der neueste Snapshot), „Alles seit meiner letzten Prüfung“ (die Basis ist der Stand Ihrer zuletzt benutzten Prüfung) oder „Meine eigene Auswahl von Snapshots“ (die Snapshots, die in dieser Ansicht angehakt sind). Eine Prüfung ohne Namen bekommt ihren Namen aus dieser Wahl, zum Beispiel „Seit v2.3.0“. Gezeigt wird nur, was seit der Basis neu ist oder sich geändert hat.

- Der Haken vor einem Eintrag sagt „Das habe ich angesehen“. Er hält, bis sich das Symbol wieder ändert: Dann zeigt der Eintrag „wieder geändert“ und muss noch einmal abgehakt werden. Eine Änderung des Inhalts und eine der Signatur werden unterschieden.
- „Später“ stellt einen Eintrag zurück, „Nicht später“ nimmt das zurück.
- „Als Markdown kopieren“ legt die Prüfung als Text in die Zwischenablage: ihren Namen, wie weit sie ist und die Symbole, die noch offen sind, die höchste Stufe zuerst, jeweils mit den Gründen für die Stufe. Sie können den Text in einen Pull Request oder in eine Nachricht an den Agenten einfügen.
- Die Liste zeigt zuerst „Offen und wieder geändert“; die Auswahl darüber bietet auch alle Einträge, die zurückgestellten und die geprüften. Das Suchfeld engt die Liste nach dem Namen ein.
- Die Zahlen über der Liste zeigen, wie viele Einträge geprüft sind, wie viele sich wieder geändert haben und wie viele zurückgestellt sind.
- Die Spalte „Stufe“ zeigt, wie viel Aufmerksamkeit ein Symbol braucht (hoch, mittel oder Routine; die Gründe stehen im Tooltip), und die Zahlen zeigen, wie weit die Prüfung auf jeder Stufe ist. Die Stufen werden mit der Prüfung frisch gelesen und zeigen daher den aktuellen Stand der Hotspots und der offenen Verwendungen.
- „Umfang ändern“ in der Kopfzeile der Prüfung öffnet dieselbe Auswahl wie beim Beginnen (seit Release, seit der letzten Prüfung, eigene Snapshots), ohne Namen. Haken und Notizen bleiben; was der neue Umfang dazunimmt, kommt offen dazu, und Einträge, die nicht mehr dazugehören, bleiben ohne Stufe in der Liste.
- Unter der Prüfung steht die Tabelle „Meine Prüfungen“ mit allen Prüfungen des Projekts: Name (ein Klick zeigt sie), Zahl der Einträge, Fortschritt als Balken und Stand („offen“, „abgeschlossen“ oder „N wieder geändert“). Bei „Was soll geprüft werden?“ trägt die erste Möglichkeit die Marke „empfohlen“.
- Der „Arbeitsmodus“ zeigt links die Warteschlange dessen, was noch offen ist, und rechts ein Symbol mit den Gründen für seinen Platz („Warum steht das hier“, je als hart oder weich markiert). „Geprüft, weiter“ (oder die Taste Enter) hakt das Symbol ab und geht weiter, „Später“ stellt es zurück, mit den Tasten J und K gehen Sie durch die Warteschlange. Die Tasten wirken nicht, solange ein Knopf oder ein Feld den Fokus hat. Unter den Gründen steht „Code vorher und nachher“: der Code des Symbols im Stand der Basis und im Stand des neuesten Ziels, Zeile für Zeile verglichen (entfernt mit „-“, neu mit „+“). Das gibt es nur bei Git-Projekten, deren Scans ihren Commit kennen, und es braucht das Recht zum Lesen des Quelltexts; sonst steht dort der Grund. „Aufgabe für den Agenten“ öffnet den Dialog einer Aufgabe für das Symbol, mit den Gründen für seinen Platz als Beschreibung; Titel und Beschreibung können Sie vor dem Anlegen ändern, die Aufgabe ist der Rückweg zum Agenten. „Überblick“ führt zurück zur Liste.
- Eine Prüfung wird gegen den neuesten Snapshot gelesen; ein neuer Scan aktualisiert sie also ohne Knopf. Sie gehört zum Projekt und wird mit „Prüfung löschen“ gelöscht. Agenten lesen dieselbe Prüfung mit dem MCP-Werkzeug `get_review`.
- Wer nur lesen darf, sieht Prüfungen, kann sie aber weder starten noch abhaken oder löschen.

## Namen, Pfad und Sprung in den Explorer

Haben die beiden Snapshots unterschiedliche Namensregeln benutzt, meldet die Seite CMP-301. Starten Sie dann im Reiter „Scan“ des Projekts einen Voll-Scan, der das Projekt vollständig neu einliest; danach wiederholen Sie den Vergleich.

Jede Liste zeigt nur den Namen des Symbols; was es enthält (Namensraum oder Typ davor), steht in der eigenen Spalte „Pfad“. Beide Spalten lassen sich sortieren und in der Breite ziehen; der volle Name steht im Tooltip. Ein Klick auf den Namen öffnet das Symbol im Explorer, auch in den Verwendungen rechts. Entfernte Symbole gibt es im letzten Snapshot nicht mehr: ihr Name ist ausgegraut und sagt warum. Zwischen Tabelle und Panel („Auswirkung“) und zwischen den beiden Listen („Kennzahlen“) liegt ein Trenner, mit dem Sie die Breite ändern; die Breite wird gemerkt.

## Auf der Kommandozeile

Dieselbe Antwort gibt es auch außerhalb der Oberfläche:

| Befehl                        | Wofür                                                                                                                      |
| ----------------------------- | -------------------------------------------------------------------------------------------------------------------------- |
| `codeskimr scans`             | die Liste der Scans                                                                                                        |
| `codeskimr compare`           | der Vergleich; mit `--metrics` für den Reiter „Kennzahlen“, mit `--metrics --markdown` als Text                            |
| `codeskimr change`            | die Auswirkung; mit `--markdown` für einen Kommentar zu einem Pull Request (dafür hat die Ansicht „Als Markdown kopieren“) |
| MCP-Werkzeug `impact_of_diff` | dasselbe für Agenten                                                                                                       |

Der Filter der Ansicht gilt auf dem Server, bevor die Listen gekürzt werden; eine Suche findet also jeden Treffer, auch wenn die Antwort bei einer sehr großen Änderung nur die ersten Symbole auflistet. Die Konsole hat denselben Filter:

```
codeskimr change --match Price --cause removed --public --only-open
```

Die Seite merkt sich Ihre Einstellungen: Ansicht, Filter, Suchtext, Sortierung und die gewählten Snapshots stehen in der Adresse, die ausgewählte Zeile und die Scrollposition bleiben für die Zurück-Taste des Browsers erhalten. Ein Sprung in den Explorer und zurück zeigt die Liste daher so, wie Sie sie verlassen haben. Nach einem neuen Scan werden Zeile und Scrollposition nicht wiederhergestellt (die Zeilen können fehlen), der Filter bleibt.

## Tasten

| Taste                                  | Aktion                                                      |
| -------------------------------------- | ----------------------------------------------------------- |
| `←` `→` auf einem Reiter               | vorheriger oder nächster Reiter                             |
| `↑` `↓`, `Pos1`, `Ende` in der Tabelle | vorheriges oder nächstes Symbol, erstes oder letztes wählen |
