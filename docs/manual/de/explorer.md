# Explorer und Suche

Der Explorer zeigt das aktive Projekt ([Projekte und Scan](projekte-und-scan.md)) aus seinem neuesten Snapshot.

## Ein Beispiel: vom Namen zur Wirkung

Sie wollen wissen, was passiert, wenn Sie `OrderService.Submit` ändern.

1. Tippen Sie `Submit` in die Schnellsuche (`Strg+K`) und drücken `Enter`. Der Explorer springt zu `OrderService.Submit`; der Baum links zeigt Schicht und Namensraum, die Spalte rechts Signatur, Dokumentation und Zeilen.
2. Wählen Sie in der Spalte des Quelltexts **Erklärung**: Das Ablaufdiagramm zeigt die Verzweigungen. **Sequenz** zeigt, wen die Methode aufruft.
3. Drücken Sie `U`: [Verwendungen](verwendungen.md) listet alle Stellen, die `Submit` aufrufen.
4. Mit **Umbenennen prüfen** sehen Sie, was eine Umbenennung träfe, ohne etwas zu ändern.

Die Abschnitte unten beschreiben jeden dieser Schritte.

## Baum

![Der Explorer: Baum, Details und Quelltext](../../screenshots/visual/explorer-petrol.png)

Schicht, Namensraum, Typ; unter einem Typ die Gruppen „Felder usw.“ und „Methoden“ sowie verschachtelte Typen mit ihren Membern. Typen, die zu keiner Schicht gehören, stehen zuletzt. Am Anfang ist alles zugeklappt und die Übersicht des Projekts zu sehen. Über dem Baum steht der feste Eintrag **Übersicht**, und der Pfad über dem gewählten Symbol beginnt ebenfalls mit **Übersicht**. Beide heben nur die Auswahl auf und zeigen die Übersicht wieder; offene Knoten, Filter und Scrollposition bleiben. Der Eintrag ist hervorgehoben, solange nichts gewählt ist, und mit der Tastatur wie jede Schaltfläche erreichbar (`Tab`, dann `Enter` oder `Leertaste`).

- Ein Klick auf das Dreieck klappt nur auf oder zu. Ein Klick auf einen nicht gewählten Typ wählt ihn aus; ein Klick auf den gewählten Typ klappt ihn auf oder zu. Gruppen klappen von selbst auf und zu. Eine Auswahl ändert nie, was sonst offen ist.
- Auf jeder Ebene des Baums stehen die Einträge alphabetisch (ohne Unterschied bei Groß- und Kleinschreibung): Namensräume, Typen und die Member in ihren Gruppen. Die Schichten behalten die Reihenfolge der Konfiguration.
- Der Filter über dem Baum behält die Typen, deren Name den Text enthält, mit aufgeklappter Schicht und aufgeklapptem Namensraum.
- Tasten: `↑` `↓` bewegen, `→` klappt auf (oder geht zum ersten Kind), `←` klappt zu (oder geht zum Elternknoten), `Pos1` und `Ende` springen, `Enter` und `Leertaste` wählen oder klappen, `Strg+←` klappt alles zu, `Strg+.` zeigt die Auswahl.
- Am rechten Rand zeigt der Baum zwei Spalten mit Kopf: **Sprachen** (Kürzel der Sprachen) und **Anzahl**. Ziehen Sie den Griff links neben einem Spaltenkopf (oder nutzen Sie die Pfeiltasten), um die Spalte zu verbreitern oder zu verschmälern; ein Doppelklick stellt die Standardbreite wieder her. Die Breiten bleiben gespeichert. Bei schmalem Baum behalten die Zahlen ihren Platz, die Sprachkürzel weichen zuerst.

Der Baum ist virtualisiert: Er bleibt auch bei Hunderttausenden Einträgen schnell.

## Details

Für den gewählten Typ: Brotkrumenpfad, Name mit Art und Sichtbarkeit, Dokumentation, zehn Metrik-Kacheln und eine Tabelle der Member (Chips Alle, Eigenschaften, Methoden, „nur öffentlich“).

Die Metriken sind unter anderem Codezeilen, zyklomatische Komplexität, Wartbarkeitsindex und Instabilität. Jede ist gegen Grenzwerte aus der Konfiguration (Gruppe `metrics.*`, siehe [Parameter](parameter.md)) als gut, mittel oder schlecht gefärbt. **Neben der Farbe steht immer die Zahl**; der Tooltip einer Spalte nennt die Grenzen.

Sprachen der Basis-Stufe ([Übersicht](index.md)) haben keinen Wartbarkeitsindex und keine Dokumentation und keine Sichtbarkeit, außer Dart und Swift: In Dart ist ein Name mit `_` privat. In Swift geben die Schlüsselwörter `open`, `public`, `package`, `internal`, `fileprivate` und `private` die Sichtbarkeit an (ohne Schlüsselwort gilt `internal`; die Fälle eines Enums haben keine). Eine `extension` ist in Swift kein eigener Eintrag: Ihre Mitglieder stehen unter dem erweiterten Typ, als `Typ.Mitglied`. In R ist eine Funktion ein Name, dem eine Funktion zugewiesen wird (`f <- function(...)`); R6-, Reference- und S4-Klassen mit ihren Methoden werden gefunden, wo der Code sie im Aufruf benennt, andere Werte sind keine Symbole.

## Quelltext-Spalte

Die rechte Spalte zeigt Datei, Position und Code des gewählten Members (oder des Typs).

- Der Code wird **so, wie er jetzt ist**, aus dem Projektordner gelesen, nicht aus dem Scan. Haben Sie die Datei seitdem bearbeitet, können Zeilen bis zum nächsten Scan verschoben sein. Ein Hinweis über dem Code sagt es, wenn sich die Datei seit dem letzten Scan geändert hat; scannen Sie das Projekt dann neu.
- Der Quelltext kommt aus dem Ordner des Projekts; bei einem Git-Projekt aus der Kopie, die CodeSkimr im eigenen Datenordner hält, im Stand des letzten Abrufs. Fehlt diese Kopie (zum Beispiel von Hand gelöscht), sagt die Spalte das bis zum nächsten Scan.
- Eine fehlende Datei ergibt `SRC-201`, eine Datei über 16 MiB `SRC-501`. Pfade außerhalb des Projektordners werden abgelehnt, auch über Verknüpfungen.
- Eine Deklaration wird immer ganz gezeigt; nur eine Sicherheitsgrenze von 100 000 Zeilen kürzt, mit Hinweis.
- Springen Sie aus einer Liste hierher, die eine Zeile zeigt (Verwendungen, Regeln, Konventionen, Syntaxfehler), öffnet der Baum links bis zum Symbol und markiert es. Der Code zeigt diese Zeile auf einem farbigen Band in der Mitte der Spalte.

![Der Explorer nach einem Sprung aus der Trefferliste: die Zeile des Treffers liegt auf einem farbigen Band](../../screenshots/explorer-line/line-band-petrol.png)

Quelltext zu lesen braucht das Installations-Token. Der Browser hat es nach `codeskimr open`; Sie müssen nichts tun.

## Schnellsuche

![Die Schnellsuche](../../screenshots/visual/search-petrol.png)

`Strg+K` (`Cmd+K` auf dem Mac) setzt den Cursor in das Suchfeld der Kopfleiste. Beim Tippen erscheinen Typen, Member und Befehle des aktiven Projekts direkt darunter; `↑` `↓` wählen, `Enter` öffnet den Eintrag, `Esc` leert das Feld. Der Button **Erweiterte Suche** (oder `Strg+Umschalt+K`) öffnet die Schnellsuche mit demselben Text.

In der Schnellsuche gilt:

- Tippen, um Typen und Member nach Namen zu finden (unscharf; mit einem Punkt wie `Money.Of` wird auch der Besitzer verlangt). Ein Präfix grenzt ein: `t:` Typen, `m:` Member, `k:` Konstanten, `>` Befehle (zu einem Bildschirm gehen, das Projekt neu scannen). Die Chips Alle, Typen, Member, Konstanten und Befehle tun dasselbe.
- Der Chip **Erklärungen** (Präfix `e:`) sucht in den Wörtern der KI-Erklärungen, die zu Symbolen des Projekts aufbewahrt sind, in der Sprache der App. Jeder Treffer zeigt das Symbol, ob es eine Erklärung oder ein Pseudocode ist, ob sie **Aktuell** oder **Veraltet** ist (der Code des Symbols hat sich seit der Antwort geändert) und die Stelle der Antwort mit den gefundenen Wörtern, markiert. `Enter` öffnet das Symbol im Explorer, auch wenn die Antwort veraltet ist. Der Chip ist ausgegraut, wenn Sie nicht das Recht haben, die KI-Erklärung zu nutzen. Gesucht wird nur nach den getippten Wörtern, ohne Operatoren.
- `↑` `↓` wählen, `Enter` öffnet den Treffer im Explorer, `Tab` und `Umschalt+Tab` wechseln den Chip, `Strg+C` kopiert den qualifizierten Namen, wenn kein Text der Eingabe markiert ist, `Esc` schließt.
- Es werden höchstens 50 Treffer gezeigt, beste zuerst. Ein Projekt ohne Scan hat keine Treffer.

## Erklärung einer Funktion

Der Reiter **Erklärung** zeigt den Code mit Zeilennummern neben einem **Ablaufdiagramm**, wie er läuft. Das Diagramm zeigt den Aufbau des Codes, Verzweigungen und Schleifen, nicht, was er fachlich bedeutet.

![Der Reiter „Erklärung“ mit dem Ablaufdiagramm neben dem Code](../../screenshots/explain/explain-flow-petrol.png)

### So öffnen

Wählen Sie im Explorer eine Funktion, Methode oder einen Konstruktor, dann erscheint über der Quelltext-Spalte der Schalter für die Erklärung.

- Bei einer gewählten Funktion, Methode oder einem Konstruktor hat die Quelltext-Spalte einen Schalter **Quelltext | Erklärung**.
- Bei einem Member, das keine Funktion ist (Feld, Eigenschaft, Konstante, Ereignis, Enum-Wert, Typalias, verschachtelter Typ), ist **Erklärung** wählbar, aber nur als KI-Erklärung; **Sequenz** ist ausgegraut. Bei Namespaces und Modulen ist **Erklärung** als KI-Erklärung einer Übersicht ihrer Kinder wählbar; **Sequenz** ist ausgegraut (der Tooltip nennt den Grund).
- Der gewählte Reiter bleibt, wenn Sie eine andere Methode wählen.

### Aufbau

Das Diagramm hat einen Kasten für:

- den Start und jeden Schritt,
- jede Entscheidung, mit den Wegen `wahr` und `falsch`, je nachdem, ob die Bedingung so, wie sie im Kasten steht, zutrifft,
- jede Schleife (ein Pfeil zurück zu ihrem Kopf),
- ein `try` mit seinem Fehlerweg,
- das Ende.

Wie es gezeichnet wird:

- Das Diagramm wird auf Ihrem Rechner aus dem Syntaxbaum gezeichnet, offline und sofort. Es gibt es für C#, TypeScript, TSX, JavaScript, Rust und Java.
- Die Wörter an den Linien (`wahr`, `falsch`) stehen neben dem ersten senkrechten Stück der Linie.
- Die Linien laufen gerade und rechtwinklig: senkrecht aus dem Kasten, Sprünge zur Seite nur in der Lücke zwischen zwei Zeilen, die Rückwege von Schleifen außen um die rechte Seite.
- Hinweise über dem Diagramm erscheinen, wenn sie zutreffen: Die Datei hat sich seit dem letzten Scan geändert, die Zeilen passen also womöglich nicht zum Diagramm (neu scannen). Die Funktion hat mehr Knoten, als die Einstellung `explain.flow.max_nodes` erlaubt: Dann sind die inneren Zweige zu gestrichelten Kästen eingeklappt („3 Schritte eingeklappt“), die sich per Klick öffnen. Oder der Code ist länger als die gezeigten Zeilen.
- Eine Sprache ohne Ablaufbeschreibung hat kein Ablaufdiagramm: der Eintrag ist im Dialog „Darstellung wählen“ ausgegraut. Ist die KI-Erklärung eingerichtet, öffnet sie sich sofort und arbeitet mit dem Quelltext der Methode; sonst stehen ein Hinweis und der Quelltext da.
- In Kotlin zeigt eine `for`- oder `while`-Schleife, deren Körper keine Klammern hat und in der nächsten Zeile beginnt, im Diagramm keinen Körper (die Kotlin-Grammatik liest ihn als nächste Anweisung); mit Klammern wird die Schleife vollständig gezeichnet. `forEach`, `repeat` und andere Aufrufe mit Lambda sind ein Schritt.

### Bedienung

- Der Griff zwischen den beiden Spalten ändert deren Breite; die Breite wird gemerkt.
- Kästen und Zeilen sind verknüpft: Ein Klick auf einen Kasten markiert seine Zeilen im Code (bei einer Verzweigung, Schleife, `switch` oder `try` den ganzen Block, der Kopf zusätzlich mit einem Balken), ein Klick auf eine Zeile markiert ihren Kasten, und mit der Tastatur tut `Enter` auf einem Kasten dasselbe.
- **Darstellung wählen …** öffnet einen Dialog, wie der Code erklärt wird. Die gewählte Darstellung merkt sich der Browser.
- Auf der Konsole gibt `codeskimr explain <Symbol>` denselben Ablauf als Gliederung aus, eine Zeile je Knoten mit Art, Zeilen und Wegen hinaus (`wahr 3, falsch 7`); `--json` gibt den REST-Befehl `symbols.explain`. Ein MCP-Werkzeug dafür gibt es nicht.

![Der Dialog „Darstellung wählen“](../../screenshots/explain/explain-choose-petrol.png)

Im Dialog „Darstellung wählen“:

- Das Ablaufdiagramm ist der Standard.
- Die **KI-Erklärung** ist ausgegraut, bis Sie sie in den Einstellungen eingerichtet haben (Reiter **KI-Erklärung**); der Dialog hat dann den Knopf „KI einrichten“.
- Die Grenze `explain.flow.max_nodes` lässt sich im Dialog „Parameter“ ändern (sie gilt ab dem nächsten Start des Programms).

Erklärungen, die Agenten schreiben:

- Hat ein Agent zu dem Symbol eine Erklärung geschrieben, steht sie über der Darstellung unter einer eigenen Überschrift **Vom Agenten (Name, Tag)**, getrennt von der KI-Erklärung. Der Name stammt vom Agenten und beweist nicht, wer den Text geschrieben hat; niemand hat ihn geprüft. Änderungsnotiz und Revision stehen unter dem Text. Hat sich der Code nach dem Text geändert, weist ein Hinweis darauf hin, dass der Text veraltet sein kann.
- **Löschen** fragt noch einmal nach („Endgültig löschen“) und entfernt dann den Text; das lässt sich nicht rückgängig machen. Ein Agent ersetzt nie eine Erklärung, die Sie bei der KI angefragt haben.
- Auf der Übersicht des Explorers (kein Symbol gewählt) hat der Kasten **Erklärungen von Agenten** den Schalter **Agenten dürfen Erklärungen schreiben**. Er ist standardmäßig aus; solange er aus ist, sehen Agenten das Werkzeug nicht. Ist er an, zeigt der Kasten, bei wie vielen Symbolen der Text fehlt, veraltet oder aktuell ist, und die Schaltfläche **Auftrag für Agenten kopieren** kopiert die Anweisung, die ein Agent nach einem Merge auf `main` bekommt (CodeSkimr kann keinen Agenten selbst starten).
- Der Text eines Agenten wird nur angezeigt, nie als Anweisung ausgeführt.

### Was Sie ablesen können

| Frage                                      | Antwort                                                                                             |
| ------------------------------------------ | --------------------------------------------------------------------------------------------------- |
| Wie viele Wege gibt es durch die Funktion? | Jede Entscheidung teilt den Weg; viele Verzweigungen hintereinander erklären eine hohe Komplexität. |
| Was passiert bei einem Fehler?             | Der Fehlerweg eines `try` steht als eigener Strang.                                                 |
| Wo wird in einer Schleife gearbeitet?      | Der Pfeil zurück zeigt, welche Schritte sich wiederholen.                                           |
| Wo stehen die frühen Ausstiege?            | Ein Pfeil, der direkt zum Ende läuft, ist ein Rücksprung früh in der Funktion.                      |

### Beispiel

Die Methode `Submit` zeigt zuerst eine Entscheidung „order == null“ mit `wahr` direkt zum Ende, dann eine Schleife über die Positionen mit einer zweiten Entscheidung darin. Sie lesen: Es gibt einen frühen Ausstieg, eine Schleife, und nur in der Schleife kann die Prüfung fehlschlagen. Ein Klick auf den Kasten der Prüfung markiert die Zeilen im Code.

## Sequenzdiagramm

Das Sequenzdiagramm zeigt, wer wen aufruft: eine Spalte je Klasse, ein Pfeil je Aufruf, nummeriert in der Reihenfolge des Quelltexts (nicht eines Programmlaufs).

![Das Sequenzdiagramm einer Methode mit einem Rahmen und dem gewählten Aufruf](../../screenshots/sequence/sequence-petrol.png)

### So öffnen

Für eine gewählte Funktion, Methode oder einen Konstruktor bietet der Umschalter neben **Quelltext | Erklärung** auch **Sequenz**.

### Aufbau

- Aufrufe der aufgerufenen Methoden folgen eine Stufe tiefer, bis zur gewählten **Tiefe** (Standard 3, höchstens 6).
- Ein sicherer Aufruf ist ein durchgezogener Pfeil, gefolgt von einem gestrichelten Pfeil zurück, wenn die aufgerufene Methode fertig ist. Aufrufe innerhalb einer Klasse und vermutete Aufrufe haben keinen Rückpfeil.
- Ein Aufruf, der an mehrere Symbole gehen könnte, ist ein gestrichelter Pfeil mit dem Chip **Vermutet**. Ihm wird nicht weiter gefolgt, und das Feld daneben nennt die möglichen Ziele.
- Aufrufe in einer Schleife oder Verzweigung des Codes stehen in einem Rahmen mit der Aufschrift **Schleife**, **wenn** oder **sonst**. Die Rahmen brauchen das Recht, Quelltext zu lesen, und fehlen bei einer Methode, deren Code sich nicht lesen lässt.
- Es werden höchstens 200 Aufrufe gezeichnet; die Zeile über dem Bild sagt, wie viele fehlen.

### Bedienung

- **Zeigen** beschränkt das Bild auf geprüfte Aufrufe.
- **Als Mermaid kopieren** legt das Diagramm als Text in die Zwischenablage.
- Ein Klick auf einen Pfeil zeigt den Aufruf im Feld, mit Sprung zum Code. Ein Klick auf ein Symbol des Aufrufs springt dorthin im Explorer.
- **Zurück** neben **Zeigen** führt zum Symbol zurück, von dem Sie kamen, über so viele Sprünge, wie Sie gemacht haben. Es ist ausgegraut, solange es keinen Sprung gibt.

### Was Sie ablesen können

| Frage                                 | Antwort                                                                                                                                         |
| ------------------------------------- | ----------------------------------------------------------------------------------------------------------------------------------------------- |
| Wer ist an dieser Methode beteiligt?  | Die Spalten sind die Klassen, die sie berührt.                                                                                                  |
| In welcher Reihenfolge geschieht es?  | Die Nummern an den Pfeilen folgen dem Quelltext.                                                                                                |
| Wie tief reicht die Methode?          | Die Tiefe zeigt, wie weit Aufrufe weiterführen; eine lange Treppe nach rechts unten ist eine lange Aufrufkette.                                 |
| Was ist unsicher?                     | Ein gestrichelter Pfeil mit **Vermutet** nennt mehrere mögliche Ziele; setzen Sie **Zeigen** auf geprüfte Aufrufe, um nur das Sichere zu sehen. |
| Was wiederholt sich oder ist bedingt? | Die Rahmen **Schleife**, **wenn**, **sonst**.                                                                                                   |

### Beispiel

`OrderService.Submit` ruft `Validate` (gleiche Klasse), dann `PaymentGateway.Charge`, danach `Mailer.Send`. Sie sehen, dass `Charge` einen Rückgabepfeil hat und `Send` in einem Rahmen **wenn** steht: Eine Mail geht nur unter einer Bedingung hinaus. Tiefe 3 zeigt zusätzlich, dass `Charge` eine Bank-Schnittstelle aufruft.

## KI Codereview

Der KI Codereview schickt den Code eines Symbols, eines Moduls oder eines Namespace an Ihren KI-Anbieter und listet, was das Modell findet: Fehler, Risiken, schwer wartbare Stellen. Er ist ein Zusatz, standardmäßig aus, und nutzt die Einrichtung der KI-Erklärung. Nichts wird gespeichert: Das Ergebnis bleibt im Arbeitsspeicher des Programms, bis Sie es beenden.

### So öffnen

Der Reiter **KI Codereview** steht neben **Sequenz**. Er ist ausgegraut, bis Sie die KI in den Einstellungen (Reiter **KI-Erklärung**) eingerichtet haben; der Tooltip sagt das. Er gibt es für jedes Symbol mit Code und für Module und Namespaces.

### Aufbau

- **Startseite.** Das Öffnen des Reiters sendet nichts. Links steht, was gesendet wird (Symbol, Umfang, Anbieter, die Prüfung auf Schlüssel vor dem Senden) und was nicht. Rechts stehen die Anweisung an die KI und der genaue Code, so wie er gesendet wird. Das Dropdown **Schwerpunkt** (Allgemein, Fehler und Sicherheit, Wartbarkeit, Leistung) ändert die Anweisung.
- **Modul oder Namespace.** Sie haben keinen eigenen Text, deshalb geht der ganze Code ihrer Dateien hinaus. Die Startseite listet dann die Dateien mit je einem Haken, mit Pfad unterhalb des Projektordners und Zeilenzahl. Dateien, die generiert aussehen, sind aus; Sie können sie anhaken. Dateien, die sensibel aussehen (nach Name, etwa `.env` oder `*.pem`, oder weil im Text ein Geheimnis gefunden wurde), werden mit Grund ausgelassen und lassen sich nicht anhaken. Auch eine Datei, die nicht lesbar oder zu groß ist oder außerhalb des Projektordners liegt, wird ausgelassen. **Text ansehen** zeigt den genauen Text einer Datei, wie er gesendet wird. Ein Balken zeigt den Umfang gegen die Grenze; über der Grenze startet der Review nicht, und es wird nichts abgeschnitten, nehmen Sie also Haken weg. **Ganzen Code senden und Review starten** startet den Review sofort; unter dem Knopf steht, an wen der Code geht. Jede Änderung der Haken holt eine neue Vorschau.
- **Läuft.** Der Review läuft im Hintergrund. Sie dürfen die Ansicht wechseln; er steht auch im Panel **Hintergrundprozesse**, wo Sie ihn abbrechen können. Der Anbieter rechnet bereits Gesendetes trotzdem ab.
- **Ergebnis.** Links der Code mit den markierten Zeilen, rechts die Befunde mit Schwere, Titel, Zeilen und Text. Bei einem Modul oder Namespace wählt das Dropdown **Datei**, welche Datei Sie sehen, und ein Befund öffnet seine eigene Datei.

### Bedienung

- **Review starten** sendet den Code, den Sie auf der Startseite gesehen haben. Beim Start wird der Code erneut geprüft; weicht er von dem ab, was die Seite zeigte, wird nichts gesendet.
- Ein Klick auf einen Befund oder **Zeilen zeigen** markiert seine Zeilen; ein Klick auf eine Zeile markiert den Befund, der sie abdeckt. Ein Befund, dessen Zeilen oder Datei nicht zum gesendeten Code gehörten, hat keinen Link.
- **Aufgabe anlegen** macht aus einem Befund eine Aufgabe am Symbol, nachdem Sie den Text gelesen und ggf. geändert haben. Die Aufgabe trägt die Marke **Aus KI Codereview**; gespeichert wird nur die Aufgabe, nie der Code oder das Ergebnis.
- **Als Text kopieren** legt die Befunde in die Zwischenablage. **Erneut ausführen** führt zurück zur Startseite; das alte Ergebnis bleibt sichtbar, bis das neue da ist.
- Ist ein Review fertig, hat die Glocke in der Kopfzeile einen Eintrag **KI Codereview fertig** mit **Ansehen**, der zum Symbol und zum Reiter springt. Ein laufender Review hat dort **Abbrechen**. Solange Sie den Reiter dieses Symbols ansehen, gibt es keinen Eintrag.

### Was Sie ablesen können

| Frage                             | Antwort                                                                                                      |
| --------------------------------- | ------------------------------------------------------------------------------------------------------------ |
| Was verlässt meinen Rechner?      | Die Liste links auf der Startseite und der Code rechts, sonst nichts; bei Einheiten die angehakten Dateien.  |
| Welche Dateien gingen nicht raus? | Die Dateien mit der Marke ausgelassen oder generiert und ohne Haken, mit Grund.                              |
| Wie groß ist es?                  | Zeilen, Zeichen und eine Schätzung der Token; der Balken zeigt den Anteil an der Grenze.                     |
| Wie schwer wiegt ein Befund?      | Die Marke **hoch**, **mittel**, **niedrig** oder **Hinweis**.                                                |
| Kann ich einem Befund trauen?     | Jedes Ergebnis sagt, dass es von einer KI stammt und Fehler enthalten kann. Prüfen Sie jeden Befund am Code. |

### Beispiel

Sie öffnen den Namespace `Shop.Domain`. Von 48 Dateien sind 47 angehakt, `Orders.Generated.cs` ist aus. Sie öffnen **Text ansehen** für `Customer.cs`, sehen nichts Geheimes und starten. Zehn Minuten später meldet die Glocke den fertigen Review. Im Ergebnis wählen Sie den Befund „Name wird nie gesetzt“, er öffnet `Customer.cs` und markiert Zeile 12, und **Aufgabe anlegen** legt ihn am Symbol ab.

### Grenzen

- Den Review gibt es nur in der Oberfläche, nicht auf der Konsole und nicht über MCP.
- Ein Modul oder Namespace mit mehr als 2000 Dateien wird abgelehnt; es wird nichts abgeschnitten. Die Einheit ist für einen Review zu groß; prüfen Sie eine kleinere.
- Die Größengrenze liegt standardmäßig bei 400.000 Zeichen (Einstellung `explain.ai.review_max_chars`); Sie ändern sie in der Konfigurationsdatei, nicht im Dialog und nicht in einem Projekt.
- Der Anbieter darf den Text, den er erhält, nach seinen eigenen Regeln aufbewahren. Ein Review sendet mehr Quelltext als eine Erklärung.

## Zwei Symbole vergleichen

Die Seite **Symbole vergleichen** zeigt zwei Symbole nebeneinander: ihre Kennzahlen, ihre Ähnlichkeit und ihren Code mit den Unterschieden.

![Die Seite „Symbole vergleichen“ mit zwei Funktionen nebeneinander](../../screenshots/symbol-compare/ui-compare-petrol.png)

### So öffnen

- **Vergleichen** in der Kopfzeile eines Symbols vergleicht es mit einem anderen. Die Schnellsuche öffnet sich im Auswahlmodus („X vergleichen mit …“, nur Symbole des geöffneten Projekts), und Ihr Treffer wird die zweite Seite.
- Aus der Konventionsprüfung kommen Sie ohne Suche in den Vergleich: Jeder Fund zu doppeltem Code (`CHK-102`) hat dort den Icon-Knopf **Vergleichen** neben dem Stift (ausgegraut mit Tooltip bei anderen Funden). Er zeigt die Stelle der Kopie links und die des Originals rechts.
- Auf der Konsole gibt `codeskimr compare-symbols <a> <b>` dasselbe aus.
- Hat sich die Datei einer Seite seit dem letzten Scan geändert, sagt das ein Hinweis über den Kennzahlen, weil die Zeilen vielleicht nicht mehr zum Symbol passen; die Konsole gibt denselben Hinweis aus.

### Aufbau

- **Kennzahlen.** Eine Tabelle mit Zeilen, Komplexität, Wartbarkeit, Kopplung und mehr: je eine Spalte für jede Seite und die **Differenz** (rechts minus links). Sie sortiert und ihre Spalten lassen sich wie bei jeder Tabelle ziehen.
- **Ähnlichkeit.** Daneben zeigt eine Karte die Ähnlichkeit in Prozent, gemessen wie bei der Dubletten-Regel der Konventionsprüfung (ein Codemuster, das mehrfach vorkommt, zählt so oft, wie es vorkommt; zwei gleiche Funktionen bleiben bei 100 %). Sie gibt es nur für zwei Symbole mit gespeicherten Fingerabdrücken.
- **Code.** Die Leiste über dem Code schaltet zwischen **Nebeneinander** und **Unterschiede markieren**.
- Bei Stellen aus der Konventionsprüfung sind die Seiten Stellen mit Datei und Zeilen, keine Symbole, darum steht im Titel `Datei:Zeile`; Kennzahlen und Ähnlichkeit gibt es für Stellen nicht.

![Der Fund zu doppeltem Code mit dem Knopf „Vergleichen“](../../screenshots/symbol-compare/ui-compare-from-check-petrol.png)

![Der Vergleich zweier Stellen, Titel mit Datei und Zeile](../../screenshots/symbol-compare/ui-compare-place-petrol.png)

### Bedienung

**Unterschiede im Code**

- Die Leiste zählt die Zeilen, die nur links, nur rechts oder geändert sind, und hat das Kästchen **Leerraum ignorieren**.
- Die Knöpfe **Vorige** und **Nächste** gehen die Unterschiede ab (ausgegraut, mit dem Grund als Tooltip, wenn es keine gibt).
- Die Trennlinie zwischen den Seiten ziehen Sie oder bewegen sie mit den Pfeiltasten.
- Der Streifen am rechten Rand hat einen Knopf je Folge unterschiedlicher Zeilen („Unterschied 2 von 5“); ein Klick springt dorthin.
- Eine Seite, die länger als `compare.max_lines` ist (standardmäßig 2000), wird ohne Markierungen gezeigt.

**Namen und Seiten**

- Ein Name in einem Kopf springt in den Explorer.
- **Seiten tauschen**, **Anderes Symbol wählen** und **Schließen** stehen in der Kopfzeile.
- Die Seiten, **Leerraum ignorieren** und die Ansicht stehen in der Adresse der Seite: Ein Link oder ein Neuladen bringt den Vergleich zurück.
- Nach einem neuen Scan verfällt ein Vergleich von Symbolen, weil sich die Symbole geändert haben können; ein Vergleich von Stellen bleibt.

**Auf der Konsole.** `codeskimr compare-symbols <a> <b>` gibt die Zahlen aus, eine Zeile je Seite mit ihren Kennzahlen, die Ähnlichkeit und die Zeilen in zwei Spalten, markiert mit ` `, `-`, `+` oder `~`.

- Eine Seite ist eine Nummer, ein qualifizierter Name oder eine Stelle `Pfad:erste-letzte`, so wie ein Fund der Konventionsprüfung sie nennt.
- Ein Symbol mit sich selbst zu vergleichen ist `CMP-401`, Zeilen, die die Datei nicht hat, sind `CMP-402`.
- Den Code zu lesen braucht das Recht zum Lesen von Quelltext, das die Konsole hat.

### Was Sie ablesen können

| Frage                                      | Antwort                                                                                                                      |
| ------------------------------------------ | ---------------------------------------------------------------------------------------------------------------------------- |
| Welches Symbol ist das schwerere?          | Die Spalte **Differenz** der Kennzahlen: Ein positiver Wert heißt, die rechte Seite hat mehr (rechts minus links).           |
| Wie ähnlich sind die beiden?               | Die Karte **Ähnlichkeit** in Prozent; zwei gleiche Funktionen bleiben bei 100 %.                                             |
| Wo genau unterscheiden sie sich?           | **Unterschiede markieren** zeigt Zeilen, die nur links, nur rechts oder geändert sind; der Streifen am Rand springt dorthin. |
| Ist ein Fund zu doppeltem Code berechtigt? | Der Vergleich von Kopie und Original zeigt, wie viel wirklich gleich ist.                                                    |

### Beispiel

Sie vergleichen `OrderService.Submit` mit `LegacyOrderService.Submit`. Die Karte nennt eine Ähnlichkeit von 92 %, die Differenz der Komplexität ist +6 auf der rechten Seite, und der Streifen zeigt 3 Unterschiede. Ein Klick auf „Unterschied 2 von 5“ springt zum ersten Block, in dem nur die rechte Seite eine zusätzliche Prüfung hat. Sie wissen: Die beiden sind fast dieselbe Funktion, und der Unterschied liegt in dieser einen Prüfung.

## Git-Verlauf im Explorer

Ist der Git-Verlauf für das Projekt eingeschaltet und gelesen ([Projekte und Scan](projekte-und-scan.md)), zeigt der Explorer, wann und wie oft eine Funktion geändert wurde. Die Zuordnung eines Commits zu einem Symbol ist eine Näherung: Sie geht über die Zeilen, die der Commit geändert hat. Zeilen, die seitdem verschoben wurden, können falsch zugeordnet sein.

### So öffnen

Öffnen Sie einen Typ im Explorer. Ist der Verlauf an, hat die Tabelle der Mitglieder drei Spalten mehr. Wählen Sie ein Mitglied, steht im Seitenpanel unter „Info“ der Abschnitt „Git-Verlauf“. Ist der Verlauf aus, sagt der Abschnitt das und bietet die Schaltfläche „Einstellungen öffnen“ an, die zum Reiter „Git-Verlauf“ des Projekts führt.

### Aufbau

- **Zuletzt geändert:** wann ein Commit zuletzt die Zeilen des Mitglieds berührt hat.
- **Änd. 12 M.:** wie viele Commits die Zeilen in den letzten 12 Monaten berührt haben.
- **Verlauf:** ein kleines Säulenbild mit den Commits je Monat, links der älteste der letzten 12 Monate.
- **Hauptautor:** wer die meisten Zeilen des Mitglieds geschrieben hat, mit dem Anteil in Prozent (aus `git blame`). Die Spalte füllt sich nach der Berechnung für die Datei, solange steht ein Strich; sortiert wird nach dem Namen.
- **Abschnitt „Git-Verlauf“ im Seitenpanel:** die letzten Änderungen mit Commit, Betreff, Autor und Alter die Zeile „Hauptautor“ (wer die meisten der heute vorhandenen Zeilen des Mitglieds geschrieben hat, mit dem Anteil in Prozent), die Zeile „Alter im Projekt“ („seit 2025-03“: der Monat des ältesten gelesenen Commits, der die Zeilen berührt hat; „oder früher“, wenn es mehr Commits gibt als gelesen werden) und die Zeile „Stand Commit“ (der Commit, bei dem der Hauptautor berechnet wurde, also der Kopf des Repositorys). Der Knopf „Tickets“ öffnet die Liste der Tickets.

![Die Mitglieder-Tabelle des Explorers mit den Spalten Zuletzt geändert, Änderungen und Verlauf](../../screenshots/git-history/git-history-columns-petrol.png)

### Bedienung

- Ein Klick auf den Kopf einer der Spalten sortiert die Tabelle; die Spalte „Verlauf“ sortiert nach der jüngsten Aktivität.
- Die Spalten lassen sich wie alle Spalten über das Zahnrad ein- und ausblenden.
- Im Panel öffnet der Knopf „Alle Commits“ einen Bildschirm mit jedem Commit, den der Verlauf zu den Zeilen des Symbols gelesen hat (höchstens 500, die neuesten zuerst): Commit, Zeit, Autor, Betreff und Tickets, sortierbar wie die anderen Tabellen. Wie die kurze Liste im Panel ordnet er über die Zeilen der Commits zu, verschobene Zeilen können also falsch zugeordnet sein.
- Der Hauptautor stammt aus `git blame` und wird gerechnet, wenn Sie ein Mitglied auswählen, nicht beim Scan; beim ersten Mal für eine Datei kann das einige Sekunden dauern. Zeilen, die älter sind als die Tiefe des Verlaufs, und Zeilen von Bots zählen für keine Person und senken den Anteil. `.mailmap` wird beachtet, die Ignorierliste `.git-blame-ignore-revs` noch nicht: Eine Zeile, die nur umformatiert wurde, wird der Person zugerechnet, die umformatiert hat. Ist eine Datei zu groß oder dauert die Berechnung zu lange (mehr als 10 Sekunden), sagt das Panel es, statt zu raten. Eine Zuordnung beweist nichts: Autorenfelder eines Repositorys lassen sich fälschen.
- Der Autor erscheint so, wie es der Reiter „Git-Verlauf“ des Projekts einstellt: als Name, Kürzel oder Pseudonym. REST, MCP und die Konsole zeigen nie Namen, es sei denn, das Projekt erlaubt es ausdrücklich.
- Der Bildschirm „Explorer · Tickets zu Symbolen“ (der Knopf „Tickets“ im Git-Verlauf des Panels öffnet ihn) nennt je Nummer den Betreff des ältesten Commits als Titel, wie viele Commits, Dateien, Symbole und Personen dazugehören und wann der letzte Commit war. Die Symbole (die des neuesten Scans, deren Zeilen die Commits änderten, Näherung über die Zeilen) zählt der Bildschirm nur für die 50 zuletzt genannten Nummern; bei den übrigen und ohne Scan steht ein Strich. Bei Personen steht nur die Zahl, nie ein Name; zeigt das Projekt keine Autoren, steht dort ein Strich. Am Ende der Liste steht die Zahl der Commits ohne Ticketnummer.
- Im Bildschirm „Tickets“ schränkt das Suchfeld die Liste auf Nummern ein, die den Text enthalten; das Auswahlfeld „Zeitraum“ zeigt nur Tickets, deren letzter Commit höchstens so lange her ist (1, 3 oder 12 Monate zu je 30 Tagen); das Auswahlfeld „Muster“ zeigt nur die Tickets, die ein Muster gefunden hat (die beiden Formen `#123` und `KEY-123` der eingebauten Regel oder die Muster des Projekts) und steht da, wo die Liste Muster zur Auswahl hat. Ein Klick auf eine Nummer zeigt die Commits mit dieser Nummer. Der Knopf „12 im Tracker öffnen“ erscheint nur, wenn das Projekt eine Link-Vorlage hat, und öffnet die Adresse in einem neuen Fenster.
- Unter der Liste nennt „Symbole zu Ticket“ die Symbole des neuesten Scans, deren Zeilen die Commits des Tickets geändert haben. Ein Klick auf ein Symbol öffnet neben der Liste ein Panel mit dem Rückweg: die Tickets dieses Symbols (ein Klick auf eine Nummer wählt sie in der Liste), das letzte davon mit seiner Zeit und die neuesten Commits des Symbols, die ein Ticket nennen. Wie die Liste der Symbole ordnet es über die Zeilen der Commits zu, verschobene Zeilen können also falsch zugeordnet sein.
- Unter den Commits einer gewählten Nummer nennt der Abschnitt „Symbole zu 12“ die Symbole des neuesten Scans, deren Zeilen diese Commits geändert haben, mit Art, Datei, Zeilen und der Zahl der Commits. Ein Typ, dessen Mitglied schon in der Liste steht, kommt nicht noch einmal vor.

![Der Abschnitt „Git-Verlauf“ im Seitenpanel des Explorers](../../screenshots/git-history/git-history-symbol-petrol.png)

![Der Bildschirm „Alle Commits“ mit jedem Commit des Symbols](../../screenshots/git-history/git-history-all-commits-petrol.png)

![Der Bildschirm „Tickets“ mit den Commits der gewählten Nummer](../../screenshots/git-history/git-history-tickets-petrol.png)

![Der Bildschirm „Tickets“ mit dem Panel „Symbol“ zu einem Symbol von Ticket 12](../../screenshots/git-history/git-history-ticket-symbols-petrol.png)

### Was Sie ablesen können

| Frage                                              | Antwort                                                                                        |
| -------------------------------------------------- | ---------------------------------------------------------------------------------------------- |
| Welche Funktionen werden oft angefasst?            | Sortieren Sie nach **Änd. 12 M.**: oben stehen die Mitglieder mit den meisten Commits.         |
| Was wurde lange nicht mehr berührt?                | Sortieren Sie nach **Zuletzt geändert**: unten stehen die ältesten Stellen.                    |
| Wird eine Funktion gerade stabiler oder unruhiger? | Die Säulen in **Verlauf** zeigen, ob die Änderungen früher oder in den letzten Monaten liegen. |
| Wer hat zuletzt daran gearbeitet?                  | Der Abschnitt im Seitenpanel nennt Autor und Alter der letzten Commits.                        |
| Zu welchem Ticket gehört eine Änderung?            | Die Nummer steht im Betreff; der Bildschirm „Tickets“ zählt die Commits je Nummer.             |

### Beispiel

Sie sortieren die Mitglieder von `Calculator` nach „Änd. 12 M.“. `Add` steht oben mit 3 Commits, zuletzt vor 40 Tagen, `Sub` hat 2 Commits. Im Seitenpanel sehen Sie bei `Add` die drei Commits mit Autor und Alter; der älteste heißt „feat: calculator with Add and Sub #12“. Der Knopf „Tickets“ zeigt, dass die Nummer 12 in zwei Commits vorkommt.

### Grenzen

- Je Datei werden die 500 neuesten Commits ausgewertet. Bei sehr oft geänderten Dateien sind die Zahlen deshalb etwas zu niedrig.
- Die Symbole zu einer Nummer sind eine Näherung über die Zeilen: Zeilen, die seit dem Commit verschoben wurden, ordnet das Programm falsch zu. Es nennt höchstens 200 Dateien und 500 Symbole.
- Die Spalten erscheinen erst, wenn die Antwort da ist; solange der Verlauf aus ist oder die Abfrage scheitert, bleibt die Tabelle ohne sie.

## Fußzeile

Die Fußzeile jedes Bildschirms zeigt die Verbindung, die Zahl der Projekte und Typen, wie lange das Programm zum Start brauchte, seinen Speicher und den Sprachumschalter `EN | DE`. Sie zeigt nur gemessene Werte.

## Im Editor öffnen

Der Explorer kann ein Member über einen Link in Ihrem Editor öffnen. Die Vorlage ist `editor.url_template` (und die erlaubten Link-Schemata `editor.allowed_schemes`) in den Einstellungen oder der Konfiguration; der Einstellungsbildschirm hat ein Feld dafür. `E` oder `Alt+Enter` öffnet das gewählte Member im Editor (nur bei einem Projekt, das ein Ordner auf Ihrem Rechner ist). `G` öffnet die [Abhängigkeitskarte](abhaengigkeitskarte.md) mit der Schicht der Auswahl.

## Umbenennen prüfen

„Umbenennen prüfen“ im Kopf eines Symbols öffnet einen Dialog, der zeigt, was ein neuer Name träfe. Er ändert nichts. Geben Sie den neuen Namen ein und drücken Sie `Enter`. Der Dialog zeigt drei Dinge:

- **Stellen im Code, die sich ändern würden:** Deklarationen und direkte Verwendungen, je mit der Codezeile, sicher, wahrscheinlich oder vorläufig, gezählt nach Datei und Schicht.
- **Symbole, die den neuen Namen schon haben:** mit Hinweis, ob die Signatur gleich ist (dann stoßen sie zusammen) oder anders (dann kann es ein Überladen sein).
- **Zeilen des Projektordners, die den alten Namen als Text enthalten:** Dokumentation, Konfiguration, Zeichenketten, `nameof`, Kommentare, die kein Index zuordnen kann.

Beide Listen haben eine Spalte **Symbol** mit dem Namen der Methode, Funktion oder Klasse, in der die Stelle steht (bei einer Deklaration das Symbol selbst), und daneben die Spalte **Pfad** mit dem vollen Namen. Ein Klick auf den Symbolnamen öffnet es im Explorer und schließt den Dialog. Bei Textzeilen bleiben beide Zellen leer, wenn die Zeile in keinem Symbol liegt.

Die Textzeilen stehen nach Art geordnet: zuerst Code, den kein Index erklärt, dann `nameof`, Konfiguration, Dokumentation, Zeichenketten und zuletzt Kommentare. Über jeder Art steht eine Zeile mit der Art und der Zahl ihrer Zeilen (gezählt werden bis zu 5 000 Zeilen), so bleibt die Liste lesbar, auch wenn ein häufiges Wort viele Kommentartreffer hat. Sortieren Sie nach einer Spalte, verschwinden die Zeilen mit den Arten.

Gut zu wissen:

- Ein öffentliches Symbol ist markiert: Aufrufer außerhalb des Projekts sieht CodeSkimr nicht.
- Die Textsuche braucht das Recht, Quelltext zu lesen, und ein Projekt, das ein Ordner auf Ihrem Rechner ist.
- „Liste kopieren“ und „Als JSON kopieren“ nehmen die Antwort mit; `Esc` schließt den Dialog.
- CodeSkimr sagt nie, ob der Code nach der Umbenennung kompiliert; das prüft der Compiler.
- Dieselbe Antwort liefern das Werkzeug `preview_rename` und der Befehl `codeskimr preview-rename`.

### KI-Erklärung

Die KI-Erklärung ist ein Zusatz und standardmäßig aus. Im Reiter **KI-Erklärung** der Einstellungen schalten Sie sie ein und wählen im Auswahlfeld **Anbieter**: **Anthropic Claude** mit Ihrem API-Schlüssel (er liegt im Schlüsselbund des Systems, nie in einer Datei und wird nie wieder angezeigt) oder ein **lokales Modell** wie Ollama, dessen Adresse auf diesen Rechner zeigen muss (`127.0.0.1`, `::1` oder `localhost`). Die Einstellung gilt für alle Projekte. Das Feld **Wartezeit** (in Sekunden, Gruppe **Grenzen**) sagt, wie lange CodeSkimr auf die Antwort wartet (Standard 60, 5 bis 3600); ein großes lokales Modell braucht unter Umständen mehr.

![Der Reiter „KI-Erklärung“ der Einstellungen](../../screenshots/explain-ai/settings-petrol.png)

Ist sie eingerichtet, zeigt die Darstellung „KI-Erklärung“ den Code neben der Erklärung.

**Was gesendet wird**

- Beim Öffnen wird nichts gesendet: Die Ansicht sagt zuerst, wie viele Zeilen und Zeichen an wen gehen würden.
- Erst der Knopf **Senden** schickt den Text dieses einen Symbols und den Namen der Sprache. Dateinamen, Pfade, Projektname und andere Dateien gehen nie mit.
- Code, der wie ein Schlüssel oder Passwort aussieht, und Text über der Grenze `explain.ai.max_chars` werden nicht gesendet.

**Welche Symbole sich erklären lassen**

- Die KI erklärt Funktionen, Methoden und Konstruktoren, außerdem Typen (Klassen, Schnittstellen, Records, Structs, Enums) und Deklarationen ohne Rumpf (Felder, Eigenschaften, Konstanten, Ereignisse, Enum-Werte, Typaliase). Namespaces und Module haben keinen eigenen Text: die KI erklärt eine Übersicht ihrer direkten Kinder (Art, Name, Signatur ohne Werte, erste Dokuzeile). Es gehen weder Code noch Dateipfade hinaus; Kinder aus Dateien mit sensiblen Namen bleiben draußen, die Vorschau nennt die Zahl der Kinder in der Übersicht.
- Wählen Sie einen Typ im Baum, zeigt die Typseite zwei Reiter: **Überblick** (Dokumentation, Kennzahlen und Tabelle der Member) und **Erklärung** (die KI erklärt den ganzen Typ). Bei Namespaces und Modulen zeigt **Erklärung** die Übersicht der Kinder.
- Ist ein Typ länger als die Grenze `explain.ai.max_chars`, geht nur ein Überblick hinaus: die erste Zeile des Typs und die erste Zeile jedes Members, ohne Rümpfe. Die Vorschau sagt es. Ein Typ knapp unter der Grenze geht dagegen ganz hinaus, mit allen Rümpfen.
- Für Typen und Deklarationen gibt es weder Ablaufdiagramm noch Sequenz noch Pseudocode; diese Einträge sind ausgegraut.

**Während die KI arbeitet**

- Mit **Einfach** und **Genau** wählen Sie den Detailgrad.
- Die Ansicht zählt die Sekunden, zeigt den Text, wie die KI ihn schreibt, und nennt, nach wie vielen Sekunden ohne Daten das Programm aufgibt. Auch die Zeit bis zum ersten Wort zählt; ein großes lokales Modell braucht also eine längere Wartezeit.
- Verlassen Sie die Methode und kommen zurück, läuft die Anfrage weiter (und steht im Panel Hintergrundprozesse). Die Ansicht zeigt den Zähler wieder und, sobald die Antwort da ist, die Antwort. „Senden“ wartet solange, so wird dieselbe Anfrage nie doppelt gestartet.

**Ausgabe: Erklärung oder Pseudocode**

- Im Auswahlfeld **Ausgabe** wählen Sie, was die KI schreibt: eine **Erklärung** in Worten oder **Pseudocode**, also den Ablauf der Methode in kurzen Zeilen. Ein Wechsel liest die Vorschau neu, gesendet wird erst wieder mit **Senden**.
- Beim Pseudocode bekommt die KI den Code mit Zeilennummern und sagt zu jeder Pseudocode-Zeile, welche Codezeilen sie beschreibt. Ein Klick auf eine Pseudocode-Zeile markiert diese Codezeilen, ein Klick auf eine Codezeile markiert die passende Pseudocode-Zeile.
- Nennt die KI Zeilen, die nicht zur Methode gehören, bleibt die Pseudocode-Zeile ohne Verknüpfung (ausgegraut, der Tooltip sagt warum). Es wird nie Code außerhalb der Methode markiert.

| Frage                                       | Antwort                                                                 |
| ------------------------------------------- | ----------------------------------------------------------------------- |
| Wo stehen die Zeilennummern?                | Links im Code; dieselben Nummern gehen an die KI.                       |
| Warum ist eine Pseudocode-Zeile ausgegraut? | Die KI hat Zeilen genannt, die nicht zur Methode gehören.               |
| Ist der Pseudocode genau?                   | Er stammt von der KI und kann Fehler enthalten; prüfen Sie ihn am Code. |

**Gespeicherte Erklärungen**

- Eine gespeicherte Erklärung erscheint sofort. **Neu erklären** fragt die KI noch einmal.
- Eine Erklärung bleibt auf diesem Rechner gespeichert, solange Text der Methode, Anbieter, Modell, Detailgrad, Sprache und Ausgabe gleich bleiben. Wer eine solche Methode noch einmal erklären lässt, sieht die gespeicherte Erklärung (Hinweis „Gespeicherte Erklärung, nichts wurde gesendet“), und es wird nichts gesendet.
- Der Reiter in den Einstellungen zeigt, wie viele gespeichert sind, und hat den Knopf **Vergessen**.

Jede Erklärung trägt den Hinweis „KI · kann Fehler enthalten“ und gehört am Code geprüft. Die KI-Erklärung gibt es nur in der Oberfläche, nicht auf der Konsole und nicht über MCP.

![Die Darstellung „KI-Erklärung“ mit der Erklärung neben dem Code](../../screenshots/explain-ai/answer-petrol.png)

![Die KI-Erklärung eines ganzen Typs auf der Typseite](../../screenshots/explain-ai/type-petrol.png)

![Die KI-Erklärung einer Konstante: Der Reiter „Erklärung“ ist an, „Sequenz“ ausgegraut](../../screenshots/explain-ai/declaration-petrol.png)
