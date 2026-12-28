# Regeln

Die Seite **Regeln** (linke Leiste) prüft die Architekturregeln Ihrer Projektdatei `.codeskimr.toml` gegen den letzten Snapshot und listet ihre Verstöße auf. Die Schichten haben eine eigene Seite **Schichten** in der linken Leiste (der Editor der Schichten, siehe [Projekte und Scan](projekte-und-scan.md)).

## Was eine Regel ist

| Regel                     | Bedeutung                                                     | In der Datei                                           |
| ------------------------- | ------------------------------------------------------------- | ------------------------------------------------------ |
| Schichten                 | eine Schicht darf nur die Schichten in ihrem `may_use` nutzen | `[[layers]]` mit `may_use`                             |
| Keine Zyklen              | Module dürfen sich nicht im Kreis voneinander abhängen        | `[rules]` `cycles = "deny"`                            |
| Verbot                    | Modul A darf Modul B nicht nutzen                             | `[[rules.forbid]]` mit `from`, `to`, optional `reason` |
| Öffentliche Schnittstelle | das Innere eines Moduls darf nur von innen genutzt werden     | `[[rules.public_api]]` mit `module`, `internal`        |

Ein Verstoß ist ein Symbol, das ein Symbol erreicht, das es nicht erreichen darf, mit allen Stellen.

- Das Auswahlfeld **Sprache** über den Knöpfen zeigt nur Verstöße, die mindestens eine Stelle in einer Datei der gewählten Sprache haben. Die Zahlen oben richten sich nach der Auswahl; die erledigten Baseline-Einträge bleiben unverändert.
- Beide Namen sind Links, die das Symbol im Explorer zeigen; bei einem Zyklus ist jedes Modul des Rings ein solcher Link, dazu kommt der Link **Im Graphen zeigen**. Bei einem Namen, den der letzte Snapshot nicht kennt, ist der Link ausgegraut, mit dem Hinweis, neu zu scannen.
- Der Pfeil links vor einem Verstoß klappt darunter eine Erklärung auf: warum es ein Verstoß ist (bei einer Schichtregel, in welcher Schicht jede Seite liegt und was die Schicht benutzen darf) und jede Stelle des Verweises. In der Konsole listet `codeskimr rules --explain` jede Stelle auf.
- **Baseline aktualisieren** schreibt alle jetzigen Verstöße als bekannt in die Baseline (`.codeskimr-baseline.toml`). Die CI (`codeskimr rules`) schlägt dann nur bei neuen fehl. Die Karte oben zeigt, wie viele Verstöße die Baseline kennt, und jeder bekannte Verstoß trägt die Markierung „bekannt“.
- **Einträge ansehen** öffnet den Dialog der Baseline mit vorgewähltem Reiter „Regeln“ (derselbe Dialog wie auf der Seite „Konventionen“, siehe unten). Der Knopf ist ausgegraut, solange die Baseline keine Einträge hat und bei einem Git-Projekt.

## Ein Beispiel: eine Regel einführen

Das Team hat beschlossen, dass die Oberfläche nie direkt auf die Datenschicht zugreifen darf.

1. Wählen Sie **Regel hinzufügen**, dann **Verbot**. Tragen Sie als Von-Modul `Shop.Web` und als Nach-Modul `Shop.Data` ein und als Grund „Zugriff nur über die Dienste“.
2. Unter dem Formular steht, wie viele Verstöße der letzte Snapshot findet, zum Beispiel „5 Verstöße, davon 0 in der Baseline“. Sie wissen also vor dem Speichern, was die Regel auslöst.
3. **Speichern** schreibt die Regel in `.codeskimr.toml`:

```toml
[[rules.forbid]]
from = "Shop.Web"
to = "Shop.Data"
reason = "Zugriff nur über die Dienste"
```

4. Die fünf Verstöße stehen jetzt auf der Seite, jeder mit den Stellen im Code. Ein Klick auf einen Namen öffnet das Symbol im Explorer. Beheben Sie sie nach und nach, oder nehmen Sie sie mit **Baseline aktualisieren** in die Baseline auf, damit nur neue Verstöße die Prüfung in der CI fehlschlagen lassen.

## Was die Regeln nicht geprüft haben

Die Regeln beurteilen nur sichere Verweise. Ein Verweis, bei dessen Ziel sich der Auflöser nicht sicher ist, bleibt außen vor; „0 Verstöße“ kann deshalb auch „dort nicht geprüft“ heißen.

`codeskimr rules` und das Werkzeug `check_rules` sagen darum, wie viel sie angesehen haben: _N Verweise geprüft. M weitere blieben außen vor, weil der Auflöser sich beim Ziel nicht sicher ist. Symbolpaare darunter, die eine Regel verletzen würden: K._

- Diese K Paare stehen unter den Regeln als **Mögliche Verstöße**. Sie sind nur ein Hinweis, wo man hinsehen sollte: Sie werden nicht gezählt, nicht in der Baseline und ändern den Exit-Code nicht.
- Der Bildschirm Regeln zeigt dieselbe Liste in einem gestrichelten Kasten unter den Regeln, mit der Marke „nicht gezählt“ und der Regel, die das Paar verletzen würde.
- Stufe 2 der Sprache macht solche Verweise sicher.
- Die Seite „Regeln“ zeigt es als Balken auf der Karte „Wie sicher ist dieses Ergebnis?“ und an jeder Regel: wie viele der Verweise, um die es der Regel geht, beurteilt wurden und wie viele ausgelassen blieben.
- Die Balken je Sprache in der Übersicht des Projekts füllen sich ab dem nächsten Scan: Ein Snapshot, der vorher geschrieben wurde, zeigt keine Sprachbalken, bis das Projekt neu gescannt wird.

## Regeln im UI anlegen und ändern

![Die Seite „Regeln“ mit einer verletzten Verbotsregel](../../screenshots/rules-editor/ui-rules-petrol.png)

Sie müssen die Datei nicht von Hand schreiben. **Regel hinzufügen** öffnet ein Menü:

- **Verbot** und **Nur über die öffentliche Schnittstelle** öffnen einen Dialog. Die Modulfelder bieten die Namensräume des letzten Snapshots an; ein eigenes Präfix können Sie auch tippen. Unter dem Formular zeigt der Dialog, wie viele Verstöße der letzte Snapshot mit der Regel, wie getippt, fände (und wie viele davon schon in der Baseline stehen), und den Text, der in die Datei geschrieben wird. **Speichern** schreibt die Regel sofort.
- Ein Modul und die Module, die es enthält (`shop` und `shop::preis`), zählen nie als Ring; ein Ring zwischen Modulen, die sich nicht enthalten, bleibt ein Zyklus.
- **Zyklen verbieten** ist ein Schalter; im Menü ist er aus, sobald er an ist. Die Karte „Keine Zyklen zwischen Modulen“ hat statt Stift und Papierkorb einen Schalter „Zyklenregel“. Ausgeschaltet bleibt die Karte mit dem Hinweis „aus“ stehen, Sie können sie dort wieder einschalten.
- **Schichten** öffnet eine Tabelle „wer darf wen nutzen“: Die Zeile nutzt die Spalten. Ohne Haken bei „Limit“ darf eine Schicht alles nutzen; mit Limit nur die angehakten Schichten. Namen und Namensräume der Schichten bleiben im Reiter **Schichten**.
- Eine Schicht darf das Modul **(Wurzel)** als Namensraum führen; der Eintrag heißt in der Datei `(root)`. Sie besitzt dann den gesamten Code, der in keinem Namensraum liegt, und die Schichtregeln prüfen ihn wie jeden anderen.

Jede Regelkarte hat einen Stift (ändern) und einen Papierkorb (löschen; vorher fragt ein Dialog). Nur die Tabellen `rules` (und das `may_use` der Schichten) werden neu geschrieben; alles andere in der Datei bleibt, ebenso Kommentare außerhalb der Regel-Tabellen. Eine ungültige Regel (ein Modul im anderen, dasselbe Paar doppelt, eine unbekannte Schicht) wird mit `CFG-101` abgelehnt, die Datei bleibt wie sie war.

Bei einem Git-Projekt schreiben **Regel hinzufügen**, Stift und Papierkorb in die lokale Projektdatei von CodeSkimr; eine `.codeskimr.toml` im Repository wird ignoriert.

## Die Code-Regeln auf der Seite „Konventionen“ prüfen

![Die Seite „Konventionen“](../../screenshots/conventions-check/ui-conventions-petrol.png)

Die Seite „Konventionen“ (eigener Punkt in der linken Leiste, neben „Regeln“) prüft den Code des Projektordners gegen die Code-Regeln, so wie der Konsolenbefehl `codeskimr check` es tut. Geprüft werden:

- eine zu lange oder zu verschachtelte Funktion,
- zu viele Parameter,
- Literale im Code,
- zwei Funktionen, die Kopien voneinander sind.

Die Seite liest die Dateien so, wie sie jetzt sind, und sieht darum auch Änderungen, die noch kein Scan gesehen hat. Es wird nichts gespeichert.

**Jetzt prüfen** startet die Prüfung für den ganzen Ordner des Projekts. Ein großes Projekt braucht etwa so lange wie die Analyse eines Scans. Der Streifen zeigt, wie viele Dateien geprüft wurden, wie viele Funde es gibt und wie viele Dateien sich nicht analysieren ließen.

Über der Tabelle filtern Sie die Funde nach Text, nach Regel, nach Schwere (Fehler, Hinweis, Warnung; angeboten werden nur Schweren, die unter den Funden vorkommen) und nach Sprache (nur Funde in Dateien einer Programmiersprache des Projekts). Der Filter steht in der Adresse der Seite und bleibt beim Zurückgehen erhalten. Die Funde stehen in einer Tabelle, die Sie nach jeder Spalte sortieren und deren Spalten Sie verbreitern können. Das Programm filtert und sortiert alle Funde, egal wie viele es sind, und zeigt sie zu je 100; „Mehr anzeigen“ unter der Tabelle lädt die nächsten. Pro Fund gibt es diese Knöpfe:

| Knopf           | Wirkung                                                                                                                                                                                                                |
| --------------- | ---------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------- |
| **Öffnen**      | öffnet die Datei an der Zeile im Editor aus den Einstellungen                                                                                                                                                          |
| **Vergleichen** | (Symbol neben dem Stift) gibt es nur bei Funden zu doppeltem Code (`CHK-102`) und zeigt die Kopie und das Original nebeneinander (siehe „Zwei Symbole vergleichen“ im Kapitel Explorer); bei anderen Funden ausgegraut |
| **Explorer**    | zeigt die Funktion im Explorer, wie der letzte Snapshot sie hat; ausgegraut, mit Hinweis, bei einer Funktion, die dieser Scan nicht kennt, etwa in einer später geschriebenen Datei                                    |

Bei einem Fund zu doppeltem Code (`CHK-102`) steht in der Spalte „Gemessen“ hinter der Ähnlichkeit die Funktion, die kopiert wurde: ihr Name ist ein Link, der sie im Explorer zeigt (nur der Name führt dorthin), und er bricht nicht um. Ihr Pfad (Namensraum und Klasse), ihre Datei und ihre Zeile stehen in den Spalten „Ziel Pfad“, „Ziel Datei“ und „Zeile in Ziel Datei“; sie sind wie die anderen Spalten sortierbar und über das Zahnrad ein- und ausblendbar und bleiben bei Funden ohne Kopie leer. Kennt der letzte Scan die Funktion nicht, ist der Name ausgegraut.

**Als Markdown kopieren** legt das Ergebnis in die Zwischenablage, für ein Issue oder einen Kommentar. Unter der Tabelle steht, welche Regeln diese Prüfung nicht abdeckt (ein sauberes Ergebnis sagt darüber nichts) und welche Dateien sie nicht lesen konnte.

Bei einem Projekt von einer Git-Adresse liegt die Datei neben der lokalen Projektdatei im Datenordner von CodeSkimr.

### Regeln und Grenzwerte

Im Reiter „Regeln und Grenzwerte“ (neben „Prüfung“) listet die Tabelle die Regeln der Prüfung, `CHK-101` bis `CHK-106`, und was jede prüft. `CHK-101` prüft auch Rust-Code; `CHK-101`, `CHK-105` und `CHK-106` prüfen auch Kotlin-Code.

- Der Schalter vor einer Regel schaltet sie ein oder aus; eine ausgeschaltete Regel meldet nichts.
- Der Stift öffnet einen Dialog für den Grenzwert der Regel (wie viele Zeilen, wie komplex, wie viele Parameter, wie ähnlich). Er erklärt die Regel, zeigt den Standard und sagt, wie viele Funde die Dateien mit dem getippten Grenzwert ergäben, etwa „Mit 12 findet die Prüfung 9 statt 2 (7 mehr)“.
- Bei `CHK-101` (Literale) hat die Regel keinen Grenzwert. Dort öffnet der Stift einen Dialog „Erlaubte Zahlen und Texte“ mit zwei Feldern, je Zeile ein Eintrag. Zahlen schreiben Sie wie im Code (`2`, `-1`, `0.5`); ein Eintrag mit Minus gilt nur für die Zahl mit direkt davorstehendem Minuszeichen. Texte schreiben Sie ohne Anführungszeichen (`/`, `utf-8`). Diese Werte zählt die Prüfung nicht als Literale. Die Felder sind mit dem Standard vorausgefüllt: die Zahlen 0 und 1 und der leere Text (er steht als zwei Anführungszeichen, `""`). Entfernen Sie einen davon, meldet die Prüfung ihn wieder. Andere Ausnahmen, die die Prüfung kennt (Beschreibungstexte, Dokumentation), bleiben. „Zurück zum Standard“ stellt die Vorgabe wieder her. Ein Eintrag, der keine Zahl ist, wird abgelehnt. In der Spalte „Grenzwert“ steht, wie viele Werte erlaubt sind, sobald die Listen vom Standard abweichen.
- „Zurück zum Standard“ nimmt Ihren Wert wieder aus der Datei. Ein Grenzwert, der nicht der Standard ist, ist in der Tabelle markiert.
- `CHK-106` hat zwei Zeilen: die Grenze für Funktionen und darunter die für Konstruktoren („CHK-106 (Konstruktoren)“). Ohne eigenen Wert folgt die Konstruktorzeile der Funktionsgrenze. Der Schalter beider Zeilen gehört zur selben Regel und schaltet sie gemeinsam.

**Schwere.** Jeder Fund ist ein Fehler, außer seine Regel steht in `warning_rules` oder `info_rules` in der Tabelle `[conventions]` der Projektdatei:

```toml
[conventions]
warning_rules = ["CHK-106"]
```

So führt man eine neue Regel sanft ein: Sie wird gemeldet, lässt die Prüfung aber nicht scheitern. Wo die Schwere sichtbar wird:

- `codeskimr check` schreibt eine Warnung als `Warnung CHK-106` und einen Hinweis als `Hinweis CHK-106`.
- Das JSON hat `severity` (`error`, `warning`, `info`) je Fund, SARIF kennt die Stufen `error`, `warning` und `note`, und das Markdown nennt die Fehler zuerst und kennzeichnet die übrigen.
- Der Exit-Code ist nur bei einem Fehler (oder einem Pfad ohne Datei) 1. `--strict` zählt Warnungen für einen Lauf als Fehler, für eine CI, die streng sein will. Hinweise lassen die Prüfung nie scheitern.
- Auf der Seite Konventionen hat die Tabelle „Regeln und Grenzen“ eine Spalte „Schwere“ mit einer Auswahl je Regel. Sie schreibt die beiden Listen sofort in die Projektdatei. Die beiden Zeilen von `CHK-106` teilen sie, und die Schichtenregel `CHK-103` hat eine Schwere wie die anderen, auch wenn ihr Schalter den Schichten folgt.
- Im Ergebnis einer Prüfung trägt jeder Fund eine Plakette mit seiner Schwere (rot für Fehler, orange für Warnung, grau für Hinweis), und der Streifen zählt Fehler, Warnungen und Hinweise getrennt.

Beides wird in der Datei `.codeskimr.toml` des Projekts gespeichert; bei einem Git-Projekt ist das die lokale Projektdatei im Datenordner von CodeSkimr, eine Datei im Repository wird ignoriert. Die Regel `CHK-103` folgt den Schichten und den Regeln des Projekts; ändern Sie sie auf der Seite „Schichten“. Eigene Regeln, etwa „dieser Ordner darf jenen nicht nutzen“, sind die Architekturregeln auf der Seite „Regeln“. In der Konsole geht dasselbe in der Datei oder mit `--set conventions.max_parameters=4`.

### Baseline der bekannten Funde

![Die Seite „Konventionen“ mit Baseline: bekannte Funde ausgeblendet](../../screenshots/conventions-baseline/ui-baseline-petrol.png)

Ein Projekt, das die Prüfung neu einsetzt, hat meist Funde, die es kennt und vorerst hinnimmt. Die **Baseline** merkt sie sich, damit die Prüfung nur noch meldet, was eine Änderung hinzufügt. Das gilt für die Konsole (`codeskimr check`), die Seite und das MCP-Werkzeug `check_conventions` gleichermaßen, denn alle drei benutzen dieselbe Prüfung.

**Was sie ist.** Ein Projektordner kann neben `.codeskimr.toml` eine Datei `.codeskimr-conventions-baseline.toml` haben. Sie enthält je bekanntem Fund einen Eintrag `[[known]]` mit Regel, Pfad und Symbol:

```toml
[[known]]
rule = "CHK-104"
path = "src/Shop/Order.cs"
symbol = "Shop.Order.Total"
```

- Zeilen gehören nicht zum Eintrag; verschobener Code macht einen bekannten Fund also nicht zu einem neuen.
- Die Datei ist Klartext. Sie gehört mit ins Projekt (einchecken): Wer das Projekt aus Git holt, hat dieselbe Baseline, und sie zu verkleinern ist eine Änderung, die wie jede andere geprüft wird.
- Der gehaltene Stand der Architektur-Regeln, `.codeskimr-baseline.toml`, ist eine andere Datei; beide lesen und schreiben einander nicht.

**Was sie ausblendet.** Ein Eintrag blendet die Funde einer Regel an einem Symbol aus, nichts sonst:

- Bekommt ein Symbol einen zweiten Fund einer anderen Regel, erscheint dieser als neu.
- Ein bekannter Fund, der schlimmer wird (etwa eine längere Funktion), bleibt bekannt: Die Baseline hält die Schuld fest, nicht ihre Größe.
- Ein Fund ohne Eintrag ist neu.
- Die Schichtregel `CHK-103` und die Architektur-Regeln gehören nicht dazu; sie haben eigene Schalter und Ausnahmen.

**Neue und bekannte Funde auf der Seite.** Zwischen den Kennzahlen und der Tabelle sagt ein Streifen, wie viele Funde bekannt sind („12 bekannte Funde werden von der Baseline ausgeblendet“) oder dass das Projekt noch keine Baseline hat.

- Die Kennzahlen zählen die neuen Funde und haben zusätzlich die Zahl **Bekannt (Baseline)**.
- Die Tabelle listet nur die neuen Funde.
- Der Schalter **Bekannte zeigen** fügt die bekannten hinzu: Sie sind abgeblendet und tragen die Marke „bekannt“. Solange kein Fund bekannt ist, ist der Schalter aus.
- **Als Markdown kopieren** nennt nur die neuen Funde.

**Anlegen und Aktualisieren im UI.** Der Knopf **Baseline aktualisieren** im Streifen öffnet einen Dialog. Er prüft den ganzen Projektordner und schreibt jeden Fund, bekannt oder neu, als neue Baseline. Dazu sagt er, was das bewirkt: wie viele neue Funde hinzukommen, wie viele Einträge wegfallen, weil ihr Fund behoben ist, und wie viele bleiben.

- Gibt es neue Funde, warnt der Dialog, dass sie danach als bekannt gelten. Sehen Sie sie vorher mit **Neue Funde ansehen** an, wenn sie nicht zu Ihrer Änderung gehören.
- **Baseline schreiben** schreibt die Datei und prüft danach neu.
- Sie brauchen das Recht zum Verwalten. Der Knopf ist mit dem Grund als Tooltip aus, solange eine Prüfung läuft.

![Der Dialog „Baseline aktualisieren“](../../screenshots/conventions-baseline/ui-baseline-dialog-petrol.png)

![Bekannte Funde mit dem Schalter „Bekannte zeigen“](../../screenshots/conventions-baseline/ui-baseline-known-petrol.png)

**Einzelne Einträge ansehen und ändern.** Der Knopf **Einträge ansehen** öffnet einen Dialog mit jedem Eintrag der Baseline: Regel, Funktion, Pfad (der Name samt umgebendem Symbol), Datei, Zustand und Notiz.

- Der Zustand ist _Fund noch da_ oder _erledigt_ (nichts passt mehr zum Eintrag), nach der letzten Prüfung; „erledigt“ setzen Sie nicht von Hand, es ergibt sich aus der Prüfung. Ein erledigter Eintrag fällt beim nächsten Aktualisieren ohnehin weg; **Zum Löschen vormerken** merkt alle auf einmal zum Entfernen vor.
- Sie können nach Regel, Zustand oder Text filtern, nach jeder Spalte sortieren und die Spalten verbreitern. Nur der Name eines Symbols führt in den Explorer.
- Das Kreuz am Zeilenende **merkt** den Eintrag nur zum Entfernen **vor**. Die Zeile zeigt „wird entfernt“, **Rückgängig** nimmt es zurück.
- Per Doppelklick auf eine Notiz schreiben Sie den Grund, zum Beispiel eine Ticketnummer. Sie steht als `note` im Eintrag und bleibt beim Aktualisieren der Baseline erhalten.
- Geschrieben wird erst mit **Speichern**; **Abbrechen** und `Esc` verwerfen die Änderungen. Der Fund eines entfernten Eintrags gilt danach wieder als neu.
- Sie brauchen das Recht zu verwalten. Der Knopf ist ausgegraut, mit dem Grund als Tooltip, bei einem Projekt von einer Git-Adresse, während eine Prüfung läuft und solange die Baseline keine Einträge hat.

Der zweite Reiter **Regeln** listet die Verstöße, die die Baseline der Architekturregeln (`.codeskimr-baseline.toml`, siehe „Baseline aktualisieren“ auf der Seite Regeln) als bekannt führt: Regel, Von, Nach und Zustand (_Fund noch da_ oder _erledigt_, nach dem neuesten Scan). Er funktioniert genauso (Filter, Sortierung, Vormerken, **Zum Löschen vormerken**, **Speichern**), hat aber keine Notizen; die Namen der Symbole führen in den Explorer. Ein entfernter Verstoß gilt wieder als neu, und die CI schlägt dann daran fehl.

![Der Dialog „Einträge ansehen“](../../screenshots/conventions-baseline/ui-baseline-entries-petrol.png)

**Anlegen und Aktualisieren auf der Konsole.** Was die Seite tut, kann auch die Konsole:

```
codeskimr check --update-baseline     # Baseline aus einer Prüfung des ganzen Projekts schreiben
codeskimr check                       # nur neue Funde melden; sagt, wie viele es ausgeblendet hat
codeskimr check --include-known       # die bekannten Funde nach den neuen auflisten
```

`--update-baseline` lässt sich nicht mit Pfaden verbinden (`CLI-101`), weil ein Teillauf die Einträge der nicht angesehenen Dateien löschen würde. Eine Baseline, die sich nicht schreiben lässt, gibt `CFG-108`; eine ungültige Datei `CFG-102`. Das MCP-Werkzeug `check_conventions` wendet die Baseline an, nennt die Zahl der bekannten Funde (`known`) und listet sie mit `include_known: true`. Kein MCP-Werkzeug schreibt die Baseline: Ein Agent kann seine eigenen Funde nicht verschwinden lassen.

**Zurücksetzen.** Löschen Sie die Datei (und checken Sie das ein): Das Projekt hat dann keine Baseline und die Prüfung meldet alles. Wollen Sie vom heutigen Stand aus neu beginnen, aktualisieren Sie die Baseline erneut; die Einträge behobener Funde fallen von selbst weg, die Datei schrumpft also, wenn Sie die Schuld abbauen.

## Brücken-Regeln

Ein Projekt kann festlegen, dass Symbole zweier Sprachen einen Vertrag teilen, zum Beispiel eine Route, die ein C#-Dienst anbietet und ein TypeScript-Client aufruft. Die Regeln stehen in `.codeskimr.toml` als `[[bridges.rule]]`. Die Seite [Brücken](bruecken.md) zeigt, legt an, ändert und löscht sie; die Seite „Verwendungen“, die Ansicht „Änderung“ und `find_usages` zeigen die Verknüpfungen, die sie ergibt, als „über Brücke“. Die Prüfungen dieser Seite (Regeln, Schichten, Konventionen) lesen Brücken nicht.

## Agenten Schichten und Regeln ändern lassen

Ein Agent kann Schichten und Architekturregeln über das MCP-Werkzeug `edit_architecture` selbst schreiben, du musst sie nicht für ihn eintragen. Das ist standardmäßig aus. Auf der Seite „Regeln“ stellst du je Projekt ein, was ein Agent darf: **gar nicht**, **nur verschärfen** (Schichten und Regeln hinzufügen, enger fassen, was eine Schicht benutzen darf) oder **alles** (auch Regeln entfernen, erweitern, was eine Schicht benutzen darf, oder die Zyklenprüfung ausschalten). Die Einstellung lässt sich nur hier ändern, nie durch eine Projektdatei oder durch einen Agenten.

Das Werkzeug zeigt zuerst, was es ändern würde: die Schichten und Regeln jetzt und danach, jede Änderung (lockernde sind markiert) und die geänderten Zeilen der `.codeskimr.toml`. Erst ein zweiter Aufruf mit dem Schlüssel dieser Vorschau schreibt die Datei. Ersetzt werden nur die Tabellen `layers` und `rules`, andere Einstellungen in der Datei bleiben; Kommentare innerhalb der ersetzten Tabellen gehen verloren. Jeder Aufruf steht im MCP-Log.

CodeSkimr committet nie. Die Änderung ist in Git eine ungespeicherte Änderung der `.codeskimr.toml`; der Agent committet sie mit der Arbeit, zu der sie gehört, und du siehst im Diff genau, was sich geändert hat, und kannst es verwerfen.
