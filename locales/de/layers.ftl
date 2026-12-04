# Schichten festlegen: Auswahl aus den erkannten Namensräumen (ADR 0065).

nav-layers = Schichten
layers-title = Schichten
layers-subtitle = Stelle aus den erkannten Namensräumen Schichten zusammen. Die Auswahl wird in .codeskimr.toml im Projektordner gespeichert.
layers-no-project = Wähle zuerst ein Projekt, dessen Schichten du festlegen willst.
layers-not-scanned = Das Projekt wurde noch nicht gescannt, es gibt noch keine Namensräume zur Auswahl. Scanne es zuerst.
layers-not-editable = Ein Git-Projekt hat keinen Projektordner, in den die Schichten geschrieben werden könnten. Trage sie in der .codeskimr.toml des Repositorys ein.
layers-load-failed = Die Schichten des Projekts konnten nicht gelesen werden.
layers-namespaces-title = Erkannte Namensräume
layers-namespaces-note = Ein Haken wählt den Namensraum samt allem darunter aus.
layers-namespaces-empty = Der letzte Snapshot hat keine Namensräume gefunden.
layers-types = { $count ->
    [one] { NUMBER($count) } Typ
   *[other] { NUMBER($count) } Typen
}
layers-owned-by = in „{ $layer }“
layers-expand = { $name } aufklappen
layers-collapse = { $name } zuklappen
layers-select = { $name } auswählen
layers-selected-count = { $count ->
    [one] { NUMBER($count) } ausgewählt
   *[other] { NUMBER($count) } ausgewählt
}
layers-layers-title = Deine Schichten
layers-order-note = Die Reihenfolge zählt: Passt ein Name zu mehreren Schichten, gewinnt die erste. Äußere Schichten stehen oben.
layers-empty = Noch keine Schichten. Wähle links Namensräume aus und lege daraus eine Schicht an.
layers-new-name = Name der neuen Schicht
layers-new-action = Schicht aus Auswahl anlegen
layers-add-selection = Auswahl hinzufügen
layers-name-label = Name der Schicht
layers-move-up = { $name } nach oben
layers-move-down = { $name } nach unten
layers-remove = { $name } entfernen
layers-remove-namespace = { $name } aus der Schicht nehmen
layers-save = Speichern und neu scannen
layers-saving = Speichere und scanne …
layers-reset = Änderungen verwerfen
layers-invalid = Jede Schicht braucht einen eigenen Namen und mindestens einen Namensraum.
layers-saved = Gespeichert. Der neue Scan ist fertig.
layers-draft-kept = Dein ungespeicherter Entwurf von vorhin ist wieder da.
layers-file-note = Beim Speichern werden nur die [[layers]]-Blöcke der Datei ersetzt; die Erlaubnisse „may_use“ bleiben für gleichnamige Schichten erhalten. Kommentare innerhalb der alten Blöcke gehen verloren.
layers-hint-title = Noch keine Schichten festgelegt
layers-hint-text = Ohne Schichten bleibt alles ungruppiert und die Abhängigkeitskarte ist leer.
layers-hint-action = Schichten festlegen
layers-add-selection-off = Wähle zuerst Typen im Explorer oder in der Liste aus, dann kannst du sie dieser Schicht hinzufügen.
layers-create-off = Wähle zuerst Typen aus und gib der Schicht einen Namen.
layers-save-off-unchanged = Es wurde nichts geändert.
layers-reset-off = Es wurde nichts geändert, daher gibt es nichts zu verwerfen.
layers-suggest-open = Vorschlag aus Abhängigkeiten …
layers-suggest-open-title = Schlägt Schichten aus den Abhängigkeiten vor, die der letzte Snapshot gemessen hat. Gespeichert wird erst nach deiner Bestätigung.
layers-suggest-title = Schichten vorschlagen
layers-suggest-loading = Abhängigkeiten werden gemessen …
layers-suggest-failed = Der Vorschlag konnte nicht erstellt werden.
layers-suggest-intro = Aus { $count ->
    [one] { NUMBER($count) } geprüftem Verweis.
   *[other] { NUMBER($count) } geprüften Verweisen.
} Niedrige Schichten werden von möglichst vielen Schichten genutzt und nutzen selbst möglichst wenig.
layers-suggest-empty = Der letzte Snapshot hat keine Abhängigkeiten zwischen Namensräumen gefunden, also gibt es nichts vorzuschlagen.
layers-suggest-col-layer = Schicht
layers-suggest-col-namespaces = Namensräume
layers-suggest-col-may-use = Darf nutzen
layers-suggest-col-certainty = Sicherheit
layers-suggest-uses-none = keine
layers-suggest-clear = klar
layers-suggest-back = { $count ->
    [one] { NUMBER($count) } Rückverweis
   *[other] { NUMBER($count) } Rückverweise
}
layers-suggest-preview = Der Text für die Projektdatei
layers-suggest-warning-title = Nur ein Vorschlag.
layers-suggest-warning-names = Die Schichten heißen layer-1, layer-2 und so weiter; benenne sie im Editor um.
layers-suggest-warning-back = { $count ->
    [one] { NUMBER($count) } Verweis geht
   *[other] { NUMBER($count) } Verweise gehen
} von einer niedrigeren in eine höhere Schicht und würden danach als Verstöße gegen die Schichten gemeldet. Prüfe die markierten Zeilen.
layers-suggest-followed = Liegt in der Schicht des Namensraums darüber: { $names }.
layers-suggest-unplaced = Keine Abhängigkeit, daher keine Schicht: { $names }.
layers-suggest-replaces = Das Schreiben ersetzt { $count ->
    [one] { NUMBER($count) } Schicht
   *[other] { NUMBER($count) } Schichten
}, die das Projekt jetzt hat.
layers-suggest-cancel = Abbrechen
layers-suggest-take = In den Editor übernehmen
layers-suggest-take-title = Die Schichten erscheinen im Editor. Es wird noch nichts gespeichert.
layers-suggest-write = In .codeskimr.toml schreiben
layers-suggest-write-off-git = Ein Git-Projekt hat keine Projektdatei, in die geschrieben werden kann. Übernimm die Schichten in den Editor oder kopiere den Text.
layers-suggest-writing = Speichern und neu scannen …
