# Regeln

Die Seite **Regeln** (linke Leiste) prüft die Architekturregeln Ihrer Projektdatei `.codeskimr.toml` gegen den letzten Snapshot und listet ihre Verstöße auf. Die Schichten haben eine eigene Seite **Schichten** in der linken Leiste (der Editor der Schichten, siehe [Projekte und Scan](projekte-und-scan.md)).

## Was eine Regel ist

| Regel | Bedeutung | In der Datei |
|---|---|---|
| Schichten | eine Schicht darf nur die Schichten in ihrem `may_use` nutzen | `[[layers]]` mit `may_use` |
| Keine Zyklen | Module dürfen sich nicht im Kreis voneinander abhängen | `[rules]` `cycles = "deny"` |
| Verbot | Modul A darf Modul B nicht nutzen | `[[rules.forbid]]` mit `from`, `to`, optional `reason` |
| Öffentliche Schnittstelle | das Innere eines Moduls darf nur von innen genutzt werden | `[[rules.public_api]]` mit `module`, `internal` |

Ein Verstoß ist ein Symbol, das ein Symbol erreicht, das es nicht erreichen darf, mit allen Stellen. Beide Namen sind Knöpfe, die das Symbol im Explorer zeigen; ein Zyklus hat den Knopf **Im Explorer zeigen**. Bei einem Namen, den der letzte Snapshot nicht kennt, ist der Knopf ausgegraut, mit dem Hinweis, neu zu scannen. Der Pfeil links vor einem Verstoß klappt darunter eine Erklärung auf: warum es ein Verstoß ist (bei einer Schichtregel, in welcher Schicht jede Seite liegt und was die Schicht benutzen darf) und jede Stelle des Verweises. In der Konsole listet `codeskimr rules --explain` jede Stelle auf. **Stand festhalten** hält alle jetzigen Verstöße als Altlast fest; die CI (`codeskimr rules`) schlägt dann nur bei neuen fehl.

## Was die Regeln nicht geprüft haben

Die Regeln beurteilen nur sichere Verweise. Ein Verweis, bei dessen Ziel sich der Auflöser nicht sicher ist, bleibt außen vor; „0 Verstöße“ kann deshalb auch „dort nicht geprüft“ heißen. `codeskimr rules` und das Werkzeug `check_rules` sagen darum, wie viel sie angesehen haben: *N Verweise geprüft. M weitere blieben außen vor, weil der Auflöser sich beim Ziel nicht sicher ist. Symbolpaare darunter, die eine Regel verletzen würden: K.* Diese K Paare stehen unter den Regeln als **Mögliche Verstöße**. Sie sind nur ein Hinweis, wo man hinsehen sollte: Sie werden nicht gezählt, nicht festgehalten und ändern den Exit-Code nicht. Stufe 2 der Sprache macht solche Verweise sicher. Die Seite „Regeln“ zeigt diese Zeile noch nicht.

## Regeln im UI anlegen und ändern

![Die Seite „Regeln“ mit einer verletzten Verbotsregel](../../screenshots/rules-editor/ui-rules-petrol.png)

Sie müssen die Datei nicht von Hand schreiben (ADR 0112). **Regel hinzufügen** öffnet ein Menü:

- **Verbot** und **Nur über die öffentliche Schnittstelle** öffnen einen Dialog. Die Modulfelder bieten die Namensräume des letzten Snapshots an; ein eigenes Präfix können Sie auch tippen. Unter dem Formular zeigt der Dialog, wie viele Verstöße der letzte Snapshot mit der Regel, wie getippt, fände (und wie viele davon schon festgehalten sind), und den Text, der in die Datei geschrieben wird. **Speichern** schreibt die Regel sofort.
- **Zyklen verbieten** ist ein Schalter; im Menü ist er aus, sobald er an ist.
- **Schichten** öffnet eine Tabelle „wer darf wen nutzen“: Die Zeile nutzt die Spalten. Ohne Haken bei „Limit“ darf eine Schicht alles nutzen; mit Limit nur die angehakten Schichten. Namen und Namensräume der Schichten bleiben im Reiter **Schichten**.

Jede Regelkarte hat einen Stift (ändern) und einen Papierkorb (löschen; vorher fragt ein Dialog). Nur die Tabellen `rules` (und das `may_use` der Schichten) werden neu geschrieben; alles andere in der Datei bleibt, ebenso Kommentare außerhalb der Regel-Tabellen. Eine ungültige Regel (ein Modul im anderen, dasselbe Paar doppelt, eine unbekannte Schicht) wird mit `CFG-101` abgelehnt, die Datei bleibt wie sie war.

Ein Git-Projekt hat keinen Projektordner, darum sind **Regel hinzufügen**, Stift und Papierkorb dort aus; tragen Sie die Regeln in die Datei im Repository ein.

## Die Code-Regeln auf der Seite „Konventionen“ prüfen

![Die Seite „Konventionen“](../../screenshots/conventions-check/ui-conventions-petrol.png)

Die Seite „Konventionen“ (eigener Punkt in der linken Leiste, neben „Regeln“) prüft den Code des Projektordners gegen die Code-Regeln, so wie der Konsolenbefehl `codeskimr check` es tut (ADR 0116): eine zu lange oder zu verschachtelte Funktion, zu viele Parameter, Literale im Code und zwei Funktionen, die Kopien voneinander sind (`docs/conventions.md`). Er liest die Dateien so, wie sie jetzt sind, und sieht darum auch Änderungen, die noch kein Scan gesehen hat. Es wird nichts gespeichert.

**Jetzt prüfen** startet die Prüfung für den ganzen Ordner des Projekts. Ein großes Projekt braucht etwa so lange wie die Analyse eines Scans. Der Streifen zeigt, wie viele Dateien geprüft wurden, wie viele Funde es gibt und wie viele Dateien sich nicht analysieren ließen. Die Funde stehen in einer Tabelle, die du nach jeder Spalte sortieren und deren Spalten du verbreitern kannst; **Öffnen** öffnet die Datei an der Zeile im Editor aus den Einstellungen; **Explorer** zeigt die Funktion im Explorer, wie der letzte Snapshot sie hat (ausgegraut, mit Hinweis, bei einer Funktion, die dieser Scan nicht kennt, etwa in einer später geschriebenen Datei). **Als Markdown kopieren** legt das Ergebnis in die Zwischenablage, für ein Issue oder einen Kommentar. Unter der Tabelle steht, welche Regeln diese Prüfung nicht abdeckt (ein sauberes Ergebnis sagt darüber nichts) und welche Dateien sie nicht lesen konnte.

Ein Projekt von einer Git-Adresse hat keinen Ordner auf diesem Rechner; der Knopf ist dort ausgegraut.

### Regeln und Grenzwerte

Im Reiter „Regeln und Grenzwerte“ (neben „Prüfung“) listet die Tabelle die Regeln der Prüfung, `CHK-101` bis `CHK-106`, und was jede prüft. Der Schalter vor einer Regel schaltet sie ein oder aus; eine ausgeschaltete Regel meldet nichts. Der Stift öffnet einen Dialog für den Grenzwert der Regel (wie viele Zeilen, wie komplex, wie viele Parameter, wie ähnlich): Er erklärt die Regel, zeigt den Standard und sagt, wie viele Funde die Dateien mit dem getippten Grenzwert ergäben, etwa „Mit 12 findet die Prüfung 9 statt 2 (7 mehr)“. „Zurück zum Standard“ nimmt deinen Wert wieder aus der Datei. Ein Grenzwert, der nicht der Standard ist, ist in der Tabelle markiert.

Beides wird in der Datei `.codeskimr.toml` des Projekts gespeichert, damit alle, die das Projekt aus Git holen, dieselben Regeln haben (ADR 0134). Die Regel `CHK-103` folgt den Schichten und den Regeln des Projekts; ändere sie auf der Seite „Schichten“. Eigene Regeln, etwa „dieser Ordner darf jenen nicht nutzen“, sind die Architekturregeln auf der Seite „Regeln“. In der Konsole geht dasselbe in der Datei oder mit `--set conventions.max_parameters=4`.

## Brücken-Regeln

Ein Projekt kann festlegen, dass Symbole zweier Sprachen einen Vertrag teilen, zum Beispiel eine Route, die ein C#-Dienst anbietet und ein TypeScript-Client aufruft. Die Regeln stehen in `.codeskimr.toml` als `[[bridges.rule]]`; Format und Prüfungen stehen in `docs/bridges.md`. Die Seite [Brücken](bruecken.md) zeigt, legt an, ändert und löscht sie; die Seite „Verwendungen“, die Ansicht „Änderung“ und `find_usages` zeigen die Verknüpfungen, die sie ergibt, als „über Brücke“. Die Prüfungen dieser Seite (Regeln, Schichten, Konventionen) lesen Brücken nicht.
