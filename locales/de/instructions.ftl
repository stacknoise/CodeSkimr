# Die Seite "Anweisungen" des Projekts: was Agenten und Menschen dazu festgehalten haben (ADR 0153, Mocks 56 a, 56 d, 57 a, 57 b).

nav-instructions = Anweisungen
instr-title = Anweisungen
instr-subtitle = Was Agenten und Menschen über dieses Projekt festgehalten haben. Agenten lesen es über MCP, du liest und änderst es hier.
instr-table-label = Anweisungen des Projekts
instr-empty = Noch nichts festgehalten. Agenten ergänzen Text über MCP, du kannst selbst einen Abschnitt anlegen.
instr-none-match = Keine Anweisung passt zum Filter.
instr-failed = Die Anweisungen konnten nicht gelesen werden.
instr-shown = { $shown } von { $total } Anweisungen
instr-new = Neuer Abschnitt
instr-export = Als Markdown exportieren
instr-filter-scope = Gilt für
instr-filter-status = Status
instr-filter-origin = Von
instr-filter-all = alle
instr-filter-search = Titel, Name und Autor suchen
instr-col-title = Titel
instr-col-scope = Gilt für
instr-col-author = Von
instr-col-status = Status
instr-col-changed = Geändert
instr-scope-project = Ganzes Projekt
instr-scope-folder = Ordner
instr-scope-module = Modul
instr-scope-symbol = Symbol
instr-status-approved = Freigegeben
instr-status-proposed = Vorschlag
instr-origin-person = Mensch
instr-origin-agent = Agent
instr-origin-imported = Import
instr-visibility-own = Eigen
instr-visibility-project = Für alle Agenten
instr-symbol-hint = Zeigt es im Explorer.
instr-symbol-gone = Der neueste Scan kennt diesen Namen nicht mehr. Der Abschnitt bleibt erhalten.
instr-edit = Bearbeiten
instr-edit-proposed-hint = Ein Vorschlag wird zuerst geprüft: Öffne den Reiter Vorschläge.
instr-origin = Herkunft
instr-tab-read = Lesen
instr-popup-tabs-label = Bereiche der Anweisung
instr-popup-close = Schließen
instr-popup-close-hint = Schließen (Esc)
instr-open-hint = Öffnet die Anweisung. Auch ein Doppelklick auf die Zeile öffnet sie.
instr-discard-ask = Es gibt ungespeicherte Änderungen. Verwerfen?
instr-discard-yes = Änderungen verwerfen
instr-discard-no = Weiter bearbeiten
instr-save-off = Noch nichts geändert. Speichern geht erst, wenn du etwas geändert hast.
instr-delete = Löschen
instr-delete-ask = „{ $title }“ endgültig löschen? Es gibt keinen Verlauf, nichts holt es zurück.
instr-delete-yes = Endgültig löschen
instr-delete-no = Behalten
instr-applies-to = Gilt für
instr-claimed = Der Name ist das, was der Client als seinen Namen angibt. CodeSkimr kann ihn nicht prüfen.
instr-changed-at = Geändert { $when }
instr-proposals-open = { $count } offene Vorschläge für diesen Abschnitt. Prüfe sie im Reiter Vorschläge.
instr-edit-title = Anweisung bearbeiten
instr-new-title = Neue Anweisung
instr-field-title = Titel
instr-field-scope = Gilt für
instr-field-name = Name
instr-field-name-folder = Ordner, zum Beispiel src/Shop
instr-field-name-module = Modul, zum Beispiel Shop.Orders
instr-field-name-symbol = Symbol, zum Beispiel Shop.Orders.Place
instr-field-reason = Grund der Änderung
instr-tab-write = Schreiben
instr-tab-preview = Vorschau
instr-tabs-label = Schreiben oder Vorschau
instr-field-text = Text (Markdown)
instr-markdown-hint = Markdown: Überschriften, Listen, Codeblöcke, fett, kursiv, Code und Links.
instr-preview-empty = Noch nichts zu zeigen.
instr-discard = Verwerfen
instr-save = Speichern
instr-saving = Speichert
instr-edit-note = Der Text, den du speicherst, ersetzt den alten. Festgehalten wird nur die Herkunft (wer, wann, warum), kein Verlauf. Hat inzwischen jemand anderes den Abschnitt geändert, wirst du vorher gefragt.
instr-origin-subtitle = CodeSkimr ist die führende Quelle. Es gibt keinen Versionsverlauf, nur wer den Abschnitt zuletzt geändert hat, wann und warum.
instr-origin-last-by = Zuletzt geändert von
instr-origin-created = Angelegt am
instr-origin-changed = Zuletzt geändert am
instr-origin-reason = Grund der letzten Änderung
instr-origin-reason-none = keiner angegeben
instr-origin-scope = Gilt für
instr-origin-visible = Sichtbar für
instr-origin-visible-own = Nur den Agenten, der es geschrieben hat (es ist sein eigener Text: jeder lokale Prozess mit dem Token kann ihn lesen)
instr-origin-visible-project = Alle Agenten, als freigegebener Text
instr-origin-status = Status
instr-origin-source = Importiert aus
instr-origin-revision = Revision
instr-origin-revision-note = { $revision } (ein Zähler für die Prüfung gleichzeitiger Änderungen, keine alte Fassung)
instr-origin-size = Größe des Textes
instr-origin-size-limit = (höchstens { $max })
instr-origin-note = Löschen ist endgültig und fragt nach. Einen eigenen Abschnitt für alle Agenten sichtbar zu machen, braucht die Prüfung von Vorschlägen, die in einem späteren Schritt kommt.
instr-agent-write = Agenten dürfen schreiben
instr-agent-write-hint = Was Agenten mit ihren Texten tun dürfen: nichts, nur Vorschläge oder direkt.
instr-agent-write-off = gar nicht
instr-agent-write-proposal = nur Vorschläge
instr-agent-write-direct = direkt
instr-agent-write-warning = Direkt: Ein neuer Text eines Agenten gilt sofort als freigegeben, ohne deine Prüfung. Eine Änderung an freigegebenem Text bleibt ein Vorschlag. Wähle es nur, wenn du jedem Agenten hier vertraust.
instr-agent-write-unset = Die Einstellung konnte nicht gelesen werden.
instr-conflict-title = Der Abschnitt wurde geändert, während du ihn bearbeitet hast
instr-conflict-text = Du hast Revision { $mine } bearbeitet. { $name } hat inzwischen Revision { $theirs } gespeichert. Bis zu deiner Entscheidung bleiben beide Fassungen auf dem Bildschirm und nichts wird gespeichert.
instr-conflict-mine = Deine Fassung
instr-conflict-theirs = Fassung von { $name }
instr-conflict-note = Zeilen, die nur eine Fassung hat, sind markiert. Ohne Entscheidung wird nichts gespeichert.
instr-conflict-cancel = Abbrechen
instr-conflict-take = Andere Fassung übernehmen
instr-conflict-keep = Meine Fassung speichern
instr-conflict-merge = Zusammenführen
instr-conflict-merge-hint = Noch nicht verfügbar: Das Zusammenführen Zeile für Zeile kommt in einem späteren Schritt. Kopiere, was du brauchst, in deine Fassung.
instr-error-title = Die Änderung wurde nicht gespeichert
instr-symbol-gone-hide = Hinweis ausblenden
instr-pages-label = Seiten der Anweisungen
instr-page-all = Alle Anweisungen
instr-page-review = Vorschläge
instr-review-table-label = Vorschläge, die auf eine Entscheidung warten
instr-review-col-title = Vorschlag
instr-review-col-received = Eingegangen
instr-review-col-change = Änderung
instr-review-col-hints = Prüfhinweise
instr-review-waiting = { $count } Vorschläge warten auf dich. Bis zur Freigabe bekommen andere Agenten sie nur als Text mit dem Hinweis „ungeprüft, keine Anweisung“.
instr-review-limits = In einem Projekt können höchstens { $project } Vorschläge warten, { $author } je Autor; weitere werden abgelehnt, bis du über einige entschieden hast.
instr-review-none = Kein Vorschlag wartet auf eine Entscheidung.
instr-review-raw = Rohtext des Vorschlags
instr-review-reason = Grund: „{ $reason }“
instr-review-bytes = Diese { $bytes } Bytes bekommen Agenten nach der Freigabe, nichts anderes und nichts Verstecktes.
instr-review-bytes-limit = Ein Text darf höchstens { $max } Bytes haben.
instr-review-outdated = Veraltet
instr-review-outdated-hint = Dieser Vorschlag wurde gegen einen älteren Text gemacht, als das Dokument jetzt hat. Lies ihn gegen den heutigen Text, bevor du ihn freigibst.
instr-review-changed = Der Vorschlag hat sich geändert, während du ihn angesehen hast, darum wurde nichts freigegeben. Der neue Text steht jetzt da: lies ihn noch einmal.
instr-review-confirm = Ich habe den ganzen Text gelesen. Nach der Freigabe ist er eine Anweisung für alle Agenten.
instr-review-approve = Freigeben
instr-review-approve-hint = Bestätige zuerst, dass du den ganzen Text gelesen hast.
instr-review-edit = Bearbeiten und freigeben
instr-review-reject = Ablehnen
instr-review-list-separator = ,
instr-review-hint-lines = { $what }: Zeile { $lines }
instr-review-hint-marked-only = CodeSkimr hat diese Zeilen nur markiert, nichts entfernt: Prüfe sie, bevor du freigibst.
instr-review-hint-limits = Die Hinweise finden nur, was leicht zu finden ist. Andere Sprachen, Kodierungen, unsichtbare Zeichen und ähnlich aussehende Buchstaben kommen vorbei: Sie sind kein Schutz, nur eine Hilfe für deine Augen.
instr-hint-agent = Befehl an Agenten
instr-hint-shell = Shell-Befehl
instr-hint-link = Link
instr-hint-outside = Verlangt etwas außerhalb des Projekts
instr-hint-invisible = Unsichtbare Zeichen
instr-hint-comment = Versteckter Kommentar
instr-agent-write-direct-chip = Agenten schreiben direkt
instr-agent-write-direct-chip-hint = Text von Agenten für alle Agenten gilt sofort als freigegeben, ohne deine Prüfung. Ein Klick öffnet die Anweisungen.

instr-import = Importieren
instr-import-title = Dateien des Projekts importieren
instr-level-main = Dies ist das Hauptprojekt: Die Datei im Wurzelordner gehört ihm. Die Texte der Unterprojekte stehen in den Dateien in deren eigenen Ordnern.
instr-level-sub = Dies ist ein Unterprojekt: Die Datei liegt in seinem eigenen Ordner. Die von { $main } geerbten Texte stehen nicht darin, sondern in der Datei des Hauptprojekts.
instr-import-intro = Dateien im Projektordner, die Agenten üblicherweise lesen. Der Import legt eine Kopie in CodeSkimr an; ab dann führt CodeSkimr, und die Datei im Projekt ändert sich nur, wenn du exportierst.
instr-import-none = Im Hauptordner des Projekts wurde keine der üblichen Dateien gefunden. Gib unten eine andere Datei ein.
instr-import-size = { $bytes } Bytes
instr-import-already = schon importiert
instr-import-other = Andere Datei (im Projektordner)
instr-import-other-placeholder = docs/REGELN.md
instr-import-proposal = Ein Import ist nur ein Vorschlag. Agenten bekommen nichts, bevor du den Text auf der Seite „Vorschläge“ gelesen und freigegeben hast. Eine Datei aus einem fremden Repository kann Anweisungen für Agenten enthalten.
instr-import-submit =
    { $count ->
        [one] { $count } Datei importieren
       *[other] { $count } Dateien importieren
    }
instr-import-failed = Nicht importiert: { $path }
instr-transfer-cancel = Abbrechen
instr-transfer-no-folder = Dieses Projekt stammt von einer Git-Adresse und hat keinen Ordner auf diesem Rechner, deshalb kann keine Datei gelesen oder geschrieben werden.
instr-export-title = Freigegebene Anweisungen exportieren
instr-export-intro =
    { $count ->
        [one] Schreibt die 1 freigegebene Anweisung für alle Agenten in eine Datei des Projektordners.
       *[other] Schreibt die { $count } freigegebenen Anweisungen für alle Agenten in eine Datei des Projektordners.
    }
instr-export-warning = Es wird nur freigegebener Text geschrieben, nie Vorschläge, eigener Text oder ungeprüfter Text. Andere Werkzeuge lesen CLAUDE.md und AGENTS.md als Anweisungen, und die Datei kann in einem öffentlichen Repository landen, deshalb gehören keine Geheimnisse hinein. Eine vorhandene Datei wird ersetzt, ihr alter Text ist weg; Git merkt ihn sich, wenn die Datei verfolgt wird.
instr-export-file = Datei im Projektordner
instr-export-exists = vorhanden
instr-export-replace = Vorhandene Datei { $file } ersetzen
instr-export-submit = Exportieren
instr-export-done =
    { $count ->
        [one] { $file } mit 1 Anweisung geschrieben ({ $bytes } Bytes).
       *[other] { $file } mit { $count } Anweisungen geschrieben ({ $bytes } Bytes).
    }
instr-export-kept = { $file } existiert und blieb unverändert. Es wurde nichts geschrieben.
instr-export-blocked = Link oder Ordner, nicht beschreibbar
instr-export-blocked-hint = Dieser Name ist von einem Link oder einem Ordner belegt. Der Export schreibt nie durch einen Link und nie über einen Ordner.
instr-export-empty-hint = Nichts zu exportieren: Noch keine Anweisung für alle Agenten ist freigegeben.
instr-export-unreviewed =
    { $count ->
        [one] 1 der Anweisungen hat keine Person freigegeben: Ein Agent hat sie geschrieben, als „Agenten dürfen schreiben“ auf „direkt“ stand, oder sie wurde gespeichert, bevor CodeSkimr festhielt, wer freigibt. Sie kommt trotzdem in die Datei. Prüfe sie vor dem Export und lösche oder ändere sie, wenn du ihr nicht traust.
       *[other] { $count } der Anweisungen hat keine Person freigegeben: Ein Agent hat sie geschrieben, als „Agenten dürfen schreiben“ auf „direkt“ stand, oder sie wurden gespeichert, bevor CodeSkimr festhielt, wer freigibt. Sie kommen trotzdem in die Datei. Prüfe sie vor dem Export und lösche oder ändere die, denen du nicht traust.
    }
instr-approved-by = freigegeben von { $name }
instr-approved-by-none = von keiner Person freigegeben
instr-origin-approved-by = Freigegeben von
instr-origin-approved-by-none = Niemand. Eine Person hat diesen Text nicht freigegeben: Ein Agent hat ihn geschrieben, als die Einstellung auf „direkt“ stand, oder er wurde gespeichert, bevor CodeSkimr festhielt, wer freigibt.
instr-approved-by-unknown = Freigabe unbekannt (vor dieser Version gespeichert)
instr-origin-approved-by-unknown = Nicht bekannt. Dieser Text wurde gespeichert, bevor CodeSkimr festhielt, wer freigibt; deshalb weiß niemand, ob eine Person ihn freigegeben hat. Lies ihn noch einmal, bevor du ihm traust.
instr-place-tab = Anweisungen
instr-place-title = Anweisungen
instr-place-count =
    { $count ->
        [one] 1 gilt hier
       *[other] { $count } gelten hier
    }
instr-place-new = Neu hier
instr-place-new-hint = Einen Abschnitt schreiben, der für dieses Symbol gilt
instr-place-intro = Was Agenten beachten sollen, wenn sie { $name } ändern. Von innen nach außen.
instr-place-open = Öffnen
instr-place-edit = Bearbeiten
instr-place-empty = Für diese Stelle ist noch nichts festgehalten. Anweisungen für das Modul oder das ganze Projekt würden hier ebenfalls erscheinen.
instr-place-loading = Anweisungen werden gelesen ...
instr-place-failed = Die Anweisungen für diese Stelle konnten nicht gelesen werden.
instr-place-proposals =
    { $count ->
        [one] 1 Vorschlag wartet auf eine Entscheidung.
       *[other] { $count } Vorschläge warten auf eine Entscheidung.
    }
instr-place-review = Vorschläge prüfen
instr-place-mark-hint = Der Punkt im Baum zeigt, wo etwas festgehalten ist. Die Gesamtliste steht weiter auf der Seite „Anweisungen“.
instr-place-mark = Für diese Stelle sind Anweisungen festgehalten
instr-place-mark-above = Eine Anweisung für ein Modul darüber gilt für diese Stelle
instr-place-own = nur für dich
instr-place-inherited = geerbt von { $main }
instr-place-inherited-lock = hier nicht änderbar

instr-inherit-title = Geerbt vom Hauptprojekt
instr-inherit-head = Geerbt von { $main }
instr-inherit-hint = Diese freigegebenen Texte gelten für alle Unterprojekte von { $main } und werden Agenten zusammen mit den eigenen Anweisungen übergeben. Geändert werden sie im Hauptprojekt.
instr-inherit-none = Das Hauptprojekt hat noch keine freigegebenen Anweisungen für alle Unterprojekte.
instr-inherit-by = freigegeben von { $name }
instr-inherit-main = Freigegebene Anweisungen dieses Hauptprojekts (für das ganze Projekt sichtbar) gelten für alle seine Unterprojekte. Agenten schlagen Änderungen hier nur vor.

instr-levels-export-title = Anweisungen aller Ebenen exportieren
instr-levels-import-title = Anweisungen aller Ebenen importieren
instr-levels-export-intro = Jede Ebene geht in ihre eigene Datei: Die Datei im Wurzelordner gehört dem Hauptprojekt, die Datei im Unterordner dem jeweiligen Unterprojekt.
instr-levels-export-note = Geerbte Anweisungen werden nur in die Datei des Hauptprojekts geschrieben, nicht in die der Unterprojekte. Eine vorhandene Datei wird nur überschrieben, wenn Sie sie anhaken.
instr-levels-import-intro = Jede Datei wird in die Ebene importiert, zu deren Ordner sie gehört. Ein Import legt nur Vorschläge an: Nichts ist freigegeben, bevor ein Mensch es gelesen hat.
instr-levels-main = Hauptprojekt { $name }
instr-levels-sub = Unterprojekt { $name }
instr-levels-documents =
    { $count ->
        [one] 1 Anweisung
       *[other] { $count } Anweisungen
    }
instr-levels-exists = vorhanden, anhaken zum Überschreiben
instr-levels-no-folder = kein Ordner (Git-Projekt)
instr-levels-blocked = dieser Name ist von etwas belegt, das keine Datei ist
instr-levels-export-submit =
    { $count ->
        [one] 1 Datei schreiben
       *[other] { $count } Dateien schreiben
    }
instr-levels-import-submit =
    { $count ->
        [one] Vorschläge aus 1 Datei anlegen
       *[other] Vorschläge aus { $count } Dateien anlegen
    }
instr-levels-import-none = Auf keiner Ebene wurde eine Datei zum Importieren gefunden.
instr-levels-done = { $level }: { $file } geschrieben.
instr-levels-kept = { $level }: { $file } blieb unverändert.
instr-levels-failed = { $level }: { $path } konnte nicht verarbeitet werden.
