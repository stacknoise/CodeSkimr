# Die Seite „Regeln“: Architekturregeln und ihre Verstöße (ADR 0104).

nav-rules = Regeln
rules-title = Regeln
rules-subtitle = aus .codeskimr.toml · geprüft gegen den letzten Snapshot
rules-no-project = Wählen Sie zuerst ein Projekt, dessen Regeln Sie sehen möchten.
rules-not-scanned = Das Projekt wurde noch nicht gescannt, deshalb kann keine Regel beurteilt werden. Scannen Sie es zuerst.
rules-load-failed = Die Regeln des Projekts konnten nicht gelesen werden.
rules-none = Die Projektdatei enthält noch keine Regeln. Schreiben Sie sie in die Tabelle [rules] der .codeskimr.toml des Projekts; siehe Handbuch.
rules-kept-count = { $count } eingehalten
rules-kept-label = Regeln
rules-failing-count = { $count } lassen die CI fehlschlagen
rules-failing-label = neue Verstöße
rules-held-count = { $count } in der Baseline vom { $date }
rules-held-label = bekannte Verstöße
rules-held-none = Keine Baseline
rules-held-none-label = jeder Verstoß zählt
rules-resolved-count = { $count } behoben
rules-resolved-label = seit der Baseline
rules-kind-new = neue Regelart
rules-forbid-title = Verbot: { $from } darf { $to } nicht nutzen
rules-forbid-spec = forbid = { "{" } from = "{ $from }", to = "{ $to }" { "}" }
rules-public-api-title = Nur über die öffentliche Schnittstelle
rules-public-api-spec = { $internal } nur innerhalb von { $module }
rules-state-kept = eingehalten
rules-state-off = aus
rules-cycles-switch = Zyklenregel
rules-cycles-switch-hint = Schaltet die Zyklenregel in der Projektdatei ein oder aus. Ausgeschaltet bleibt die Karte hier stehen, damit man sie wieder einschalten kann.
rules-share = { $checked } sicher geprüft, { $presumed } vermutet
rules-share-all = alle { $checked } sicher geprüft
rules-share-hint = Die Regel beurteilt nur sichere Verweise: { $checked } Verweise, auf die sie sich bezieht, hat sie geprüft. Vermutete Verweise bleiben ungeprüft, „0 Verstöße“ gilt also nur für die sicheren.
rules-badge-new = { $count } neu
rules-badge-old = { $count ->
    [one] 1 bekannt
   *[other] { $count } bekannt
}
rules-violation-old = bekannt
rules-violation-new = neu
rules-places = { $count ->
    [one] 1 Stelle
   *[other] { $count } Stellen
}
rules-more = … { $count } weitere
rules-show-all = Alle zeigen
rules-show-less = Weniger zeigen
rules-hold = Baseline aktualisieren
rules-hold-hint = Schreibt die heutigen Verstöße als bekannt in .codeskimr-baseline.toml. Die CI schlägt nur bei neuen fehl.
rules-hold-git = Nur für Ordnerprojekte: Ein Git-Projekt hat keine Projektdatei, neben die die Datei käme.
rules-hold-done = { $count ->
    [one] Baseline aktualisiert am { $date }: 1 Verstoß gilt jetzt als bekannt. Die Datei .codeskimr-baseline.toml gehört ins Repository.
   *[other] Baseline aktualisiert am { $date }: { $count } Verstöße gelten jetzt als bekannt. Die Datei .codeskimr-baseline.toml gehört ins Repository.
}
rules-hold-failed = Die Baseline konnte nicht aktualisiert werden.
rules-entries-none = Die Baseline hat noch keine Einträge.
rules-open = .codeskimr.toml öffnen
rules-open-hint = Öffnet die Projektdatei mit dem Programm, das Ihr System dafür vorsieht. Fehlt sie, wird sie leer angelegt.
rules-open-git = Nur für Ordnerprojekte: Ein Git-Projekt hat keine Projektdatei.
rules-open-created = Die Datei { $file } gab es noch nicht und wurde leer angelegt.
rules-open-failed = Die Projektdatei konnte nicht geöffnet werden.
rules-layers-title = Schichten
rules-layers-allowed = { $layer } → { $uses }
rules-layers-nothing = nichts
rules-cycles-title = Keine Zyklen zwischen Modulen
rules-cycles-spec = cycles = "deny"
rules-ring-advice = Auflösbar über { $edges ->
    [one] 1 Kante
   *[other] { $edges } Kanten
} mit { $places ->
    [one] 1 Stelle
   *[other] { $places } Stellen
}
rules-ring-show = Im Graphen zeigen
rules-symbol-explorer = { $name } im Explorer zeigen
rules-explain-show = Diesen Verstoß erklären
rules-explain-hide = Die Erklärung zuklappen
rules-why-title = Warum ist das ein Verstoß?
rules-why-layers = Die Schicht { $from } darf { $uses } nutzen. { $to } liegt in der Schicht { $to_layer }.
rules-why-places = Alle Verweise
rules-symbol-gone = Nicht im letzten Snapshot, der Explorer kann es nicht zeigen. Neu scannen.
rules-add = Regel hinzufügen
rules-buttons-wait = Die Regeln werden noch gelesen. Bei einem großen Projekt dauert das, die Knöpfe sind danach frei.
rules-buttons-failed = Die Regeln konnten nicht gelesen werden, siehe die Meldung auf der Seite.
rules-add-git = Nur für Ordnerprojekte: Ein Git-Projekt hat keine Projektdatei, in die die Regeln kämen.
rules-add-forbid = Verbot
rules-add-forbid-hint = Modul A darf Modul B nicht nutzen
rules-add-public-api = Nur über die öffentliche Schnittstelle
rules-add-public-api-hint = Das Innere eines Moduls bleibt geschlossen
rules-add-cycles = Zyklen verbieten
rules-add-cycles-hint = Ein Schalter, keine neue Karte
rules-add-layers = Schichten
rules-add-layers-hint = Was jede Schicht nutzen darf
rules-edit = Regel ändern
rules-delete = Regel löschen
rules-dialog-forbid-new = Verbot hinzufügen
rules-dialog-forbid-edit = Verbot ändern
rules-dialog-api-new = Regel hinzufügen: nur über die öffentliche Schnittstelle
rules-dialog-api-edit = Regel ändern: nur über die öffentliche Schnittstelle
rules-dialog-layers = Schichten: wer darf wen nutzen
rules-dialog-delete = Regel löschen?
rules-dialog-delete-body = Die Regel „{ $rule }“ wird aus der .codeskimr.toml entfernt. Ihre Verstöße werden nicht mehr gemeldet.
rules-field-from = Dieses Modul …
rules-field-to = … darf dieses Modul nicht nutzen
rules-field-reason = Grund (optional, wird auf der Seite gezeigt)
rules-field-module = Modul
rules-field-internal = Inneres (ein Präfix pro Zeile, jeweils unterhalb des Moduls)
rules-field-hint = Aus den Namensräumen des Scans ({ $count }); ein eigenes Präfix kann getippt werden.
rules-layers-help = Die Zeile nutzt die Spalten. Ohne „Limit“ darf eine Schicht alles nutzen; mit Limit nur die angehakten Schichten (keine, wenn nichts angehakt ist). Namen und Namensräume der Schichten bleiben im Schicht-Editor.
rules-layers-limit = Limit
rules-layers-uses = darf nutzen →
rules-layers-none = Das Projekt hat noch keine Schichten. Lege sie zuerst im Schicht-Editor an.
rules-preview-checking = Prüfe gegen den letzten Snapshot …
rules-preview-none = Mit dem letzten Snapshot gäbe es keinen Verstoß.
rules-preview-some = { $count ->
    [one] Mit dem letzten Snapshot wäre das 1 Verstoß ({ $old } davon schon in der Baseline).
   *[other] Mit dem letzten Snapshot wären das { $count } Verstöße ({ $old } davon schon in der Baseline).
}
rules-preview-unscanned = Das Projekt hat noch keinen Scan, darum gibt es keine Vorschau.
rules-preview-invalid = Das ist noch keine Regel: Prüfe die Namen.
rules-promise = Schreibt in die .codeskimr.toml. Übrige Tabellen und Kommentare bleiben; Kommentare innerhalb der Regel-Tabellen werden neu geschrieben.
rules-cancel = Abbrechen
rules-save = Speichern
rules-saving = Speichere
rules-delete-confirm = Löschen
rules-save-failed = Die Regeln konnten nicht gespeichert werden.
rules-toml-label = Text, der in die Datei geschrieben wird
rules-save-off = Die Regel ist noch nicht vollständig.

# The setting that lets agents change layers and rules (ADR 0188).
arch-agent-write = Agenten dürfen Schichten und Regeln ändern
arch-agent-write-hint = Ob Coding-Agenten die Schichten und Architekturregeln dieses Projekts über MCP ändern dürfen. Es wird nichts committet: Der Agent committet die geänderte .codeskimr.toml selbst.
arch-agent-write-off = gar nicht
arch-agent-write-strengthen = nur verschärfen
arch-agent-write-full = alles
arch-agent-write-warning = Alles: Ein Agent darf auch Regeln entfernen, erweitern, was eine Schicht benutzen darf, oder die Zyklenprüfung ausschalten. Die Änderung steht in der .codeskimr.toml im Projektordner und ist in Git und im MCP-Log sichtbar. Wähle das nur, wenn du jedem Agenten hier vertraust.
arch-agent-write-unset = Die Einstellung konnte nicht gelesen oder geändert werden.

rules-possible-title = Mögliche Verstöße
rules-possible-badge = nicht gezählt
rules-possible-note = Verweise, bei denen der Auflöser nicht sicher ist. Sie zählen nicht und stehen nicht in der Baseline.
rules-possible-rule = Regel „{ $rule }“
rules-possible-likely = wahrscheinlich
rules-possible-console = Dieselbe Liste zeigt die Konsole mit `codeskimr rules`.
rules-possible-more = … und { $count } weitere. Die Konsole listet alle.
