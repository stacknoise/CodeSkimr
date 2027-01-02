# Laufende Arbeit

Ein Agent, der an Ihrem Projekt arbeitet, schiebt seine Arbeit als Branch auf den Server. Die Seite **Laufende Arbeit** listet diese Branches, zeigt, was jeder gegenüber dem Commit geändert hat, von dem er abzweigt, und lässt Sie die Änderungen prüfen, beanstanden und einen Plan freigeben, bevor der Agent anfängt. CodeSkimr liest nur, was die Gegenstelle und Ihre Scans hergeben. Vom Branch wird nichts ausgeführt.

## Einschalten

Der Bereich ist standardmäßig aus, in zwei Schritten.

1. **Für das Programm:** Die Einstellung `work.enabled` (siehe [Parameter](parameter.md)) schaltet den Bereich ein. Sie wirkt nach einem Neustart. Bis dahin erklärt die Seite, dass der Bereich aus ist, und der Menüpunkt ist verborgen.
2. **Für jedes Projekt:** Öffnen Sie die Seite bei aktivem Projekt. Ein Projekt, das nicht verfolgt wird, zeigt einen Kasten, der die Kosten erklärt: CodeSkimr fragt die Gegenstelle des Projekts in regelmäßigen Abständen nach Branches, mit den Zugangsdaten des Projekts, hält die Stände auf der Platte und scannt sie. **Branches verfolgen** schaltet das für dieses Projekt ein. **Nicht mehr verfolgen** unter der Liste schaltet es wieder aus; die Arbeiten bleiben in der Liste.

CodeSkimr verfolgt die Branches nach dem Muster `claude/*`. Jeder neue Push eines solchen Branches wird als neuer Stand der Arbeit gelesen. Einen Push sehen Sie mit kleiner Verzögerung.

### So öffnen

Die letzte Schaltfläche im oberen Teil der linken Leiste. Sie braucht ein Projekt.

## Die Liste

Die Liste zeigt je Arbeit eine Zeile: Branch oder Ordner, Quelle, Phase (**Plan**, **Arbeit**, **Prüfung**, **Fertig**, **Verworfen**), letzte Änderung, Stand der Prüfung und Auffälliges. Die Reiter **Alle**, **Wartet auf mich**, **Laufend** und **Abgeschlossen** filtern die Zeilen; ein Feld sucht in den Namen, ein Auswahlfeld wählt die Quelle.

- **Prüfstand** lautet „5 von 7 geprüft“ oder „noch nicht begonnen“, solange niemand hingesehen hat.
- **Auffällig** zählt drei Dinge, einmal je neuem Stand: die Symbole der Stufe _hoch_, die Sie noch nicht geprüft haben, die Symbole, die ein neuer Schichtverstoß berührt, und die Einträge, die Sie geprüft haben und die sich danach wieder geändert haben. „Noch nicht gezählt“ steht, bis die Zählung gemacht ist. Wenn Sie einen Eintrag prüfen, ändert sich die Zahl mit der nächsten Zählung, nicht sofort.
- **Verwerfen** (bei einer laufenden Arbeit) beendet sie ohne Merge. Eine Rückfrage kommt zuerst; der Branch wird danach nicht mehr verfolgt, auch wenn er wieder auftaucht. Ist eine Arbeit dagegen gemergt (ihr Branch ist verschwunden) und taucht derselbe Branchname später mit einem anderen Stand wieder auf, beginnt eine neue Arbeit mit eigener Prüfung; die alte bleibt in der Liste.
- Hat die Gegenstelle die Anmeldung verweigert, sagt ein Kasten, dass das Fragen pausiert. Prüfen Sie zuerst die Zugangsdaten des Projekts, dann **Fragen fortsetzen**: CodeSkimr macht in seiner nächsten Runde einen Versuch, egal wie oft Sie drücken.

Ein Klick auf eine Zeile öffnet die Seite der Arbeit.

## Die Seite einer Arbeit

Reiter: **Auftrag**, **Plan**, **Änderungen**, **Prüfung**, **Verlauf**.

- **Auftrag.** Der Auftrag des Agenten. Er kommt aus der Datei `.codeskimr/task.md` im Branch (ein freier erster Absatz, dann Zeilen `module: Name` oder `symbol: Name`), oder eine Person oder ein Agent hat ihn eingetippt. Die Seite sortiert die geänderten Symbole in _innerhalb des Auftrags_, _über den Auftrag hinaus_ und _erwartet, aber nicht geändert_. Der Text wird nur als einfacher Text gezeigt und nie ausgeführt.
- **Plan.** Der Plan, den der Agent vorgelegt hat (siehe unten).
- **Änderungen.** Was die Arbeit gegenüber ihrem Abzweigpunkt geändert hat, die neuen Schichtverstöße oben. **Seit meinem letzten Blick** vergleicht mit dem Stand, den Sie mit **Als gesehen markieren** gesetzt haben; Sie sehen nur, was danach kam.
- **Prüfung.** Eine Liste der geänderten Symbole und Dateien. Haken Sie einen Eintrag ab, wenn Sie ihn angesehen haben; stellen Sie ihn auf _Später_, wenn er warten soll. Die Karten oben zeigen, wie viele abgehakt, beanstandet und wieder geändert sind. Mit **Arbeitsmodus** gehen Sie die offenen Einträge nacheinander durch, wichtigste zuerst: links die Warteschlange, rechts das Symbol mit den Gründen für seinen Platz und dem Code vorher und nachher; Enter hakt ab und geht weiter, J und K wandern. Die Warteschlange ist nach Stufe geordnet („Zuerst ansehen“, „Danach ansehen“, „Routine“); beanstandete Symbole stehen am Ende, weil sie auf den Agenten warten. Unter dem Code können Sie das Symbol **beanstanden** (Art und Grund) oder die Beanstandung zurücknehmen. Ein halb geschriebener Grund bleibt erhalten, wenn Sie zum nächsten Symbol weiterwandern, solange die Seite der Arbeit offen ist. **Übersicht** führt zur Tabelle zurück.
- **Verlauf.** Die gescannten Stände der Arbeit, der neueste zuerst und der Abzweigpunkt zuletzt, mit Commit, Zeit, Symbolen und Dateien.

## Prüfen und Beanstanden

Mit dem Haken prüfen Sie einen Eintrag. Ändert sich das Symbol in einem späteren Push noch einmal, gilt der Haken nicht mehr: Der Eintrag zeigt **Wieder geändert** und zählt nicht mehr als erledigt. Hat sich eine Funktion geändert, die ein geprüfter Eintrag aufruft, zeigt er **Umgebung geändert** (die Tiefe ist die Einstellung `work.env_depth`, standardmäßig ein Schritt).

Die Markierung **Umgebung geändert** hat drei Grenzen:

- Geprüft werden höchstens die ersten 200 abgehakten Einträge je Lesen; weitere gelten als unverändert.
- Ruft ein Eintrag mehr als 200 Stellen auf, zählen die ersten 200 in der Reihenfolge, in der CodeSkimr sie liest.
- Ein Eintrag, der beim Abhaken nichts aufrief, meldet später nie „Umgebung geändert“, auch wenn er danach neue Aufrufe bekommt.

Das Lesen kostet der Größenordnung nach 0,1 s (gemessen an einem Beispielprojekt mit 400 Einträgen, von denen 300 abgehakt waren, in einem Debug-Build).

**Beanstanden** öffnet ein kleines Formular: die Art (_falsch_, _nicht gewollt_, _Test fehlt_, _unklar_, _anderes_) und der Grund in einer Zeile. Prüfen Sie den Eintrag, nimmt das die Beanstandung zurück. **Text für einen Agenten** zeigt genau den Text, der kopiert wird; er enthält keine Namen von Personen. **Zurücknehmen** entfernt eine Beanstandung.

## Plan per MCP

Ein Agent auf diesem Rechner kann seinen Plan vorlegen, bevor er arbeitet. Er nutzt das MCP-Werkzeug `submit_plan`; mit `get_work_feedback` liest er Ihre Antwort und die offenen Beanstandungen. Diese zwei Werkzeuge bilden die Gruppe _Laufende Arbeit_ der [MCP-Einrichtung](mcp.md). Die Gruppe ist aus, bis Sie sie in der App und im Projekt einschalten, und das Projekt muss seine Branches verfolgen.

Auf dem Reiter **Plan** lesen Sie den Plan als einfachen Text und wählen **Plan freigeben** oder **Änderungen verlangen**, mit einem Kommentar für den Agenten. Eine Freigabe schiebt die Arbeit von der Phase _Plan_ in die Phase _Arbeit_. Legt der Agent einen neuen Plan vor, beginnt die Entscheidung von vorn, auch nach einer Freigabe („nach Freigabe geändert“). Ein Agent kann seinen Plan nicht selbst freigeben.

## Beispiel

Der Branch `claude/add-invoice-export` des Projekts `Shop` steht mit der Phase _Prüfung_ und „2 von 9 geprüft“ in der Liste. Die Spalte _Auffällig_ lautet „1 hoch offen, 0 Schichtverstöße, 1 wieder geändert“. Auf dem Reiter **Prüfung** haken Sie die kleinen Einträge ab, finden das Symbol `InvoiceExporter.Write` mit der Stufe hoch, beanstanden es mit „Test fehlt“ und kopieren den Text für den Agenten. Der Agent schiebt eine Korrektur; der Eintrag zeigt _Wieder geändert_, Sie sehen hin und haken ab.

## Grenzen

- Verfolgt werden nur Branches der Gegenstelle nach dem Muster `claude/*`; ein Agent auf einem anderen Rechner nicht.
- Die Zahl der Spalte _Auffällig_ gehört zum neuesten Stand, den der Takt verglichen hat; eine Arbeit wartet auf ihre Runde (höchstens eine Arbeit je Projekt und Runde).
- Der Abzweigpunkt kann eine Näherung sein: Der Klon des Projekts ist flach, und zeigt er keinen gemeinsamen Commit mit dem Branch, gilt die Spitze des Projektbranches. Die Seite sagt das unter ihrem Titel, und CodeSkimr fragt bei jedem neuen Push erneut, bis es den echten findet; hat sich der Projektbranch seither bewegt, zeigt der Vergleich auch Unterschiede, die von ihm kommen.
- Der Vergleich kennt nur direkte Verwendungen, wie der Rest von CodeSkimr.
- Auftrag, Plan und Branch-Name sind Text von außen; CodeSkimr zeigt sie und führt sie nie aus und vertraut ihnen nicht.
