# Die Seite „Konventionen“: die Konventionsprüfung der Konsole in der Oberfläche (ADR 0116).

nav-conventions = Konventionen
conventions-title = Konventionen
conventions-subtitle = Prüft die Dateien des Projektordners gegen die Code-Regeln, so wie der Code jetzt ist. Es braucht keinen Scan, und nichts wird gespeichert.
conventions-no-project = Wähle zuerst ein Projekt, dessen Code du prüfen willst.
conventions-run = Jetzt prüfen
conventions-running = Prüfe
conventions-run-hint = Liest jede Datei des Projektordners und prüft sie gegen die Regeln für Länge, Komplexität, Parameter, Literale und Doppelungen. Ein großes Projekt braucht etwa so lange wie die Analyse eines Scans.
conventions-folder = Ordner: { $folder }
conventions-checked-at = Geprüft um { $time }
conventions-checked-at-older = Geprüft um { $time }, vor dem letzten Scan
conventions-before-first = Noch kein Ergebnis. „Jetzt prüfen“ liest die Dateien, wie sie jetzt sind.
conventions-failed = Die Prüfung konnte nicht gemacht werden.
conventions-copy = Als Markdown kopieren
conventions-copied = Kopiert
conventions-copy-failed = Kopieren hat nicht geklappt
conventions-sarif = Als SARIF speichern
conventions-sarif-failed = Speichern hat nicht geklappt
conventions-copy-none = Vor der ersten Prüfung gibt es nichts zu kopieren.
conventions-figure-files = Dateien geprüft
conventions-figure-findings = Funde
conventions-figure-unchecked = Nicht analysierbar
conventions-clean = Keine Funde in { $count ->
    [one] { NUMBER($count) } Datei
   *[other] { NUMBER($count) } Dateien
}.
conventions-col-rule = Regel
conventions-col-path = Datei
conventions-col-line = Zeile in Datei
conventions-col-symbol = Funktion
conventions-col-owner = Pfad
conventions-col-owner-hint = Der Pfad des Symbols, zu dem die Funktion gehört, zum Beispiel ihrer Klasse
conventions-col-measure = Gemessen
conventions-col-measure-hint = Der Messwert und was die Regel erlaubt
conventions-col-target-owner = Ziel Pfad
conventions-col-target-owner-hint = Bei doppeltem Code: der Pfad der Funktion, die kopiert wurde
conventions-col-target-path = Ziel Datei
conventions-col-target-line = Zeile in Ziel Datei
conventions-open = Öffnen
conventions-open-hint = Öffnet die Datei an dieser Zeile im Editor aus den Einstellungen.
conventions-compare = Vergleichen
conventions-compare-hint = Zeigt beide Stellen dieses Funds nebeneinander, Unterschiede markiert.
conventions-compare-only-duplicates = Nur bei Funden zu doppeltem Code (CHK-102) möglich.
conventions-explorer-gone = Nicht im letzten Snapshot, der Explorer kann es nicht zeigen. Neu scannen.
conventions-explorer-hint = Zeigt die Funktion im Explorer, wie der letzte Snapshot sie hat.
conventions-open-unavailable = Der Editor aus den Einstellungen ist nicht verfügbar, darum lässt sich die Datei von hier nicht öffnen.
conventions-measure-lines = { $value } Zeilen, erlaubt sind { $max }
conventions-measure-complexity = Kognitive Komplexität { $value }, erlaubt sind { $max }
conventions-measure-parameters = { $value } Parameter, erlaubt sind { $max }
conventions-measure-literals = { $value } Literale
conventions-sites = { $count ->
    [one] 1 Zeile
   *[other] { $count } Zeilen
}
conventions-site-hint = Öffnet die Datei in Zeile { $line } im Editor aus den Einstellungen.
conventions-markdown-lines = Zeilen: { $lines }
conventions-measure-duplicate = { $percent } % ähnlich zu { $name } ({ $place })
conventions-measure-duplicate-of = { $percent } % ähnlich zu
conventions-not-checked-title = Von dieser Prüfung nicht geprüft, ein sauberes Ergebnis sagt darüber also nichts:
conventions-not-checked-language = { $code }: { $language }, { $files ->
    [one] eine Datei ohne Bewertung
   *[other] { $files } Dateien ohne Bewertung
    }
conventions-unchecked-title = Dateien, die nicht analysiert werden konnten:
conventions-markdown-head = Konventionsprüfung von { $project }: { $findings } Funde in { $files } Dateien
conventions-markdown-severity = { $severity ->
    [warning] **Warnung**
    [info] **Hinweis**
   *[error] **Fehler**
}
conventions-markdown-none = Keine Funde.
conventions-table-label = Funde der Prüfung
conventions-more = { $loaded } von { $shown } Funden sind aufgelistet.
conventions-load-more = Mehr anzeigen
conventions-filter-label = Funde filtern
conventions-filter-search = Funktion oder Datei suchen …
conventions-filter-rule-label = Regel
conventions-filter-rule-all = Alle Regeln
conventions-filter-severity-label = Schwere
conventions-filter-severity-all = Alle Schweren
conventions-filter-reset = Filter zurücksetzen
conventions-filter-reset-off = Es ist kein Filter gesetzt, also gibt es nichts zurückzusetzen.
conventions-filter-count = { $shown } von { $listed }
conventions-filter-none = Kein Fund passt zum Filter.

# Die Tabelle der Regeln und Grenzwerte unter den Funden (ADR 0134).
conventions-rules-title = Regeln und Grenzwerte
conventions-tabs-label = Bereiche der Seite
conventions-tab-check = Prüfung
conventions-tab-rules = Regeln und Grenzwerte
conventions-rules-saved-in = Gespeichert in der `.codeskimr.toml` des Projekts, bei einem Git-Projekt in einer lokalen Datei von CodeSkimr (eine Datei im Repository wird ignoriert).
conventions-rules-table-label = Regeln der Konventionsprüfung
conventions-rules-col-on = An
conventions-rules-col-rule = Regel
conventions-rules-col-meaning = Was sie prüft
conventions-rules-col-limit = Grenzwert
conventions-rules-switch = Regel { $code } ein- oder ausschalten
conventions-rules-edit = Grenzwert von { $code } ändern
conventions-rules-no-limit = Diese Regel hat keinen Grenzwert, den man ändern könnte.
conventions-rules-fixed = Diese Regel folgt den Schichten und den Regeln des Projekts. Ändere sie auf der Seite Schichten.
conventions-rules-loading = Die Regeln werden gelesen …
conventions-rules-failed = Die Regeln ließen sich nicht lesen.
conventions-rules-save-failed = Die Änderung ließ sich nicht speichern.
conventions-rules-changed = Nicht der Standard, der ist { $default }.
conventions-rules-footnote = Eigene Regeln, etwa „dieser Ordner darf jenen nicht nutzen“, sind die Architekturregeln. Eine einzelne Funktion nimmt man mit einem Kommentar im Code von der Doppelt-Regel aus (`codeskimr: allow CHK-102`, ADR 0070).
conventions-unit-lines = { $value } Zeilen
conventions-unit-percent = { $value } %
conventions-unit-count = { $value }
conventions-rule-chk-101 = Im Code sind keine Literale erlaubt, nur in Konstanten und Konfiguration (Regel R-06). Ordner namens tools sind ausgenommen.
conventions-rule-chk-102 = Zwei Funktionen, deren Aufbau mindestens so ähnlich ist, in Prozent, gelten als Kopie (Regel R-01).
conventions-rule-chk-103 = Ein Symbol darf keine Schicht nutzen, die seine eigene Schicht nicht nutzen darf. Das kommt aus den Schichten und den Architekturregeln.
conventions-rule-chk-104 = Eine Funktion darf höchstens so viele Code-Zeilen haben (Regel R-02).
conventions-rule-chk-105 = Die kognitive Komplexität einer Funktion, die Verzweigungen, Schleifen und Verschachtelung zählt, darf höchstens so hoch sein (Regel R-02).
conventions-rule-chk-106 = Eine Funktion darf höchstens so viele Parameter haben, der Empfänger nicht mitgezählt (Regel R-02).
conventions-rule-chk-106-constructor = Ein Konstruktor darf höchstens so viele Parameter haben, der Empfänger nicht mitgezählt. Ohne eigene Grenze gilt die Grenze für Funktionen (ADR 0159).
conventions-rule-name-constructor = { $code } (Konstruktoren)
conventions-dialog-title = { $rule }: Grenzwert
conventions-dialog-limit = Grenzwert
conventions-dialog-range = Der Grenzwert muss eine ganze Zahl von 1 bis { $max } sein.
conventions-dialog-default = Standard { $default }
conventions-dialog-reset = Zurück zum Standard
conventions-dialog-checking = Die Dateien werden mit diesem Grenzwert geprüft …
conventions-dialog-more = Mit { $value } findet die Prüfung { $then } statt { $now } ({ $diff } mehr).
conventions-dialog-less = Mit { $value } findet die Prüfung { $then } statt { $now } ({ $diff } weniger).
conventions-dialog-same = Mit { $value } findet die Prüfung { $then }, so viele wie jetzt.
conventions-dialog-preview-failed = Die Vorschau ließ sich nicht erstellen.
conventions-dialog-promise = Geschrieben wird nur die Tabelle `[conventions]` der Datei; der Rest bleibt.
conventions-dialog-cancel = Abbrechen
conventions-dialog-save = Speichern
conventions-dialog-saving = Wird gespeichert
conventions-rules-edit-literals = Erlaubte Zahlen und Texte von { $code } ändern
conventions-rules-allowed = { $count } erlaubt
conventions-literals-title = { $rule }: erlaubte Zahlen und Texte
conventions-literals-numbers = Erlaubte Zahlen
conventions-literals-numbers-hint = Eine Zahl pro Zeile, so wie im Code geschrieben (2, -1, 0.5). Die Liste ersetzt den Standard: Entfernen Sie 0 oder 1, werden sie gemeldet. Ein Eintrag mit Minus gilt nur für die Zahl mit Minuszeichen davor.
conventions-literals-numbers-bad = Das sind keine Zahlen: { $entries }.
conventions-literals-strings = Erlaubte Texte
conventions-literals-strings-hint = Ein Text pro Zeile, ohne Anführungszeichen (/ oder utf-8). Der leere Text steht als zwei Anführungszeichen ("") in der Liste; entfernen Sie ihn, wird er gemeldet. Weitere Ausnahmen der Sprachpakete, etwa Beschreibungstexte, bleiben bestehen.

conventions-figure-known = Bekannt (Baseline)
conventions-baseline-known = { $count ->
    [one] 1 bekannter Fund wird von der Baseline ausgeblendet.
   *[other] { $count } bekannte Funde werden von der Baseline ausgeblendet.
} Neu ist nur, was die Änderung hinzufügt.
conventions-baseline-none = Das Projekt hat noch keine Baseline. Beim Aktualisieren merkt es sich die heutigen Funde als bekannt, damit die Prüfung nur noch meldet, was eine Änderung hinzufügt.
conventions-baseline-show-known = Bekannte zeigen
conventions-baseline-update = Baseline aktualisieren
conventions-baseline-update-hint = Schreibt die Funde einer Prüfung des ganzen Projekts in .codeskimr-conventions-baseline.toml.
conventions-baseline-chip = bekannt
conventions-baseline-title = Baseline aktualisieren
conventions-baseline-explain = Die Datei .codeskimr-conventions-baseline.toml wird aus einer Prüfung des ganzen Projekts neu geschrieben, so wie es `codeskimr check --update-baseline` tut.
conventions-baseline-added = { $count ->
    [one] + 1 neuer Fund kommt dazu
   *[other] + { $count } neue Funde kommen dazu
}
conventions-baseline-dropped = { $count ->
    [one] − 1 Eintrag fällt weg (behoben)
   *[other] − { $count } Einträge fallen weg (behoben)
}
conventions-baseline-stays = { $count ->
    [one] 1 Eintrag bleibt
   *[other] { $count } Einträge bleiben
}
conventions-baseline-warn = Die neuen Funde gelten danach als bekannt. Sieh sie dir vorher an, wenn sie nicht zur Änderung gehören.
conventions-baseline-cancel = Abbrechen
conventions-baseline-look = Neue Funde ansehen
conventions-baseline-write = Baseline schreiben
conventions-baseline-writing = Schreibe
conventions-baseline-failed = Die Baseline konnte nicht geschrieben werden.

# The severity of a rule (ADR 0161, mock 71 variant A).
conventions-rules-col-severity = Schwere
conventions-rules-severity = Schwere der Regel { $code }
conventions-severity-error = Fehler
conventions-severity-warning = Warnung
conventions-severity-info = Hinweis
conventions-figure-errors = Fehler
conventions-figure-warnings = Warnungen
conventions-figure-notes = Hinweise

conventions-entries-open = Einträge ansehen
conventions-entries-open-hint = Zeigt die Einträge der Baseline und lässt einzelne entfernen.
conventions-entries-title = Baseline ansehen und bearbeiten
conventions-entries-intro = Nichts wird geschrieben, bis du „Speichern“ drückst.
conventions-entries-tab-conventions = Konventionen
conventions-entries-tab-rules = Regeln
conventions-entries-col-state = Zustand
conventions-entries-col-note = Notiz
conventions-entries-state-label = Zustand
conventions-entries-state-all = alle
conventions-entries-state-open = Fund noch da
conventions-entries-state-done = erledigt
conventions-entries-state-removed = wird entfernt
conventions-entries-search = Symbol, Datei oder Notiz suchen
conventions-entries-remove = Eintrag entfernen
conventions-entries-undo = Rückgängig
conventions-entries-mark-done = Zum Löschen vormerken ({ $count })
conventions-entries-mark-done-none = Kein Eintrag ist erledigt.
conventions-entries-mark-done-hint = Merkt alle erledigten Einträge zum Löschen vor.
conventions-entries-note-hint = Doppelklick, um die Notiz zu bearbeiten.
conventions-entries-note-placeholder = Grund, zum Beispiel eine Ticketnummer
conventions-entries-note-label = Notiz zu { $symbol }
conventions-entries-pending = { $count ->
    [one] 1 Eintrag wird entfernt: der Fund erscheint danach wieder als neu.
   *[other] { $count } Einträge werden entfernt: ihre Funde erscheinen danach wieder als neu.
}
conventions-entries-notes-changed = { $count ->
    [one] 1 Notiz geändert.
   *[other] { $count } Notizen geändert.
}
conventions-entries-nothing = Nichts geändert.
conventions-entries-empty = Die Baseline hat keine Einträge.
conventions-entries-loading = Lade die Einträge …
conventions-entries-failed = Die Einträge der Baseline konnten nicht geladen werden.
conventions-entries-save = Speichern
conventions-entries-saving = Schreibe
conventions-entries-save-failed = Die Baseline konnte nicht geändert werden.
conventions-entries-table-label = Einträge der Baseline
conventions-entries-note-public = Notizen stehen in der Datei im Projektordner und damit im Repository, auch in einem öffentlichen. Schreibe keine Geheimnisse hinein.
conventions-entries-col-from = Von
conventions-entries-col-to = Nach
conventions-entries-held-table-label = Gehaltene Verstöße der Regeln
conventions-entries-held-empty = Die Baseline der Regeln hat keine Einträge.
conventions-entries-held-search = Regel, Von oder Nach suchen
conventions-entries-needs-check = Die Funde der Konventionen sind noch nicht geprüft. Öffne die Seite „Konventionen“ und starte die Prüfung, damit hier zu sehen ist, welche Einträge erledigt sind.
