# Schichten festlegen: Auswahl aus den erkannten Namensräumen (ADR 0065).

nav-layers = Schichten
layers-title = Schichten
layers-subtitle = Stelle aus den erkannten Namensräumen Schichten zusammen. Die Auswahl wird in der .codeskimr.toml des Projekts gespeichert, bei einem Git-Projekt in einer lokalen Datei von CodeSkimr.
layers-no-project = Wähle zuerst ein Projekt, dessen Schichten du festlegen willst.
layers-not-scanned = Das Projekt wurde noch nicht gescannt, es gibt noch keine Namensräume zur Auswahl. Scanne es zuerst.
layers-load-failed = Die Schichten des Projekts konnten nicht gelesen werden.
layers-namespaces-title = Erkannte Namensräume
layers-namespaces-note = Ein Haken wählt den Namensraum samt allem darunter aus. Ein Namensraum, den schon eine Schicht hat, ist gesperrt: er gehört nur zu einer Schicht.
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
layers-saving = Speichere und scanne
layers-reset = Änderungen verwerfen
layers-invalid = Jede Schicht braucht einen eigenen Namen und mindestens einen Namensraum, und kein Namensraum darf in zwei Schichten stehen.
layers-saved = Gespeichert. Der neue Scan ist fertig.
layers-draft-kept = Dein ungespeicherter Entwurf von vorhin ist wieder da.
layers-file-note = Beim Speichern werden nur die [[layers]]-Blöcke der Datei ersetzt; die Erlaubnisse „may_use“ bleiben für gleichnamige Schichten erhalten. Kommentare innerhalb der alten Blöcke gehen verloren.
layers-hint-title = Noch keine Schichten festgelegt
layers-hint-text = Ohne Schichten bleibt alles ungruppiert und die Abhängigkeitskarte ist leer.
layers-hint-action = Schichten festlegen
layers-old-names-title = Die Namen in diesem Projekt stammen von einer älteren Version
layers-old-names-text = Dieses Programm benennt Code anders als das, das den letzten Scan gemacht hat. Deshalb können Schichten und Regeln viele Namen ohne Schicht zeigen. Ein Vollscan benennt alles neu.
layers-old-names-action = Vollscan starten
layers-add-selection-off = Wähle zuerst Typen im Explorer oder in der Liste aus, dann kannst du sie dieser Schicht hinzufügen.
layers-create-off = Wähle zuerst Typen aus und gib der Schicht einen Namen.
layers-save-off-unchanged = Es wurde nichts geändert.
layers-reset-off = Es wurde nichts geändert, daher gibt es nichts zu verwerfen.
layers-suggest-open = Vorschlag aus Abhängigkeiten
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
layers-suggest-writing = Speichern und neu scannen

# Das Bild der Schichten als gestapelte Bänder (ADR 0196, Mock 83).
layers-picture-off-scan = Für ein Bild muss das Projekt gescannt sein.
layers-picture-off-layers = Für ein Bild braucht es Schichten. Lege sie zuerst in der Liste fest.
layers-picture-show-label = Zeigen
layers-picture-show-all = alle Pfeile
layers-picture-show-violations = nur Verstöße
layers-picture-loading = Module und Regeln werden gelesen …
layers-picture-failed = Das Bild der Schichten konnte nicht gelesen werden.
layers-picture-svg-label = Die Schichten als gestapelte Bänder mit den Verweisen dazwischen
layers-picture-band-label = Schicht { $name }
layers-picture-may-use = darf nutzen: { $layers }
layers-picture-may-use-none = darf nichts nutzen
layers-picture-files = { $count ->
    [one] 1 Datei
   *[other] { $count } Dateien
}
layers-picture-cell-uses = nutzt { $out } · genutzt { $in }
layers-picture-chip-cycle = Zyklus { $from } ↔ { $to } · { $count ->
    [one] 1 Rückgriff
   *[other] { $count } Rückgriffe
}
layers-picture-chip-rule = Regel: { $from } → { $to } · { $count ->
    [one] 1 Stelle
   *[other] { $count } Stellen
}
layers-picture-arrow-label = { $from } nach { $to }: { $count } Verweise
layers-picture-arrow-violation-label = Verstoß, { $from } nach { $to }: { $count } Verweise
layers-picture-loose-title = Ohne Schicht
layers-picture-loose-note = Hier gilt keine Regel.
layers-picture-loose-label = Module ohne Schicht
layers-picture-legend-allowed = erlaubt, die Zahl sind die Verweise
layers-picture-legend-violation = Verstoß (Schichtregel oder Regel)
layers-picture-legend-loose = ohne Schicht
layers-picture-left = { $count ->
    [one] 1 weiteres Modul ist nicht gezeichnet (Grenze der Abhängigkeitskarte).
   *[other] { $count } weitere Module sind nicht gezeichnet (Grenze der Abhängigkeitskarte).
}
layers-picture-panel-title = Einzelheiten zum Bild
layers-picture-panel-hint = Klicke einen roten Pfeil oder eine Regel an, um zu sehen, wo sie verletzt wird.
layers-picture-panel-kind = Verstoß
layers-picture-panel-layers = Schichten
layers-picture-panel-rule = Regel
layers-picture-panel-places = Stellen
layers-picture-panel-check = Prüfung
layers-picture-panel-judged = Geprüft
layers-picture-panel-judged-hint = Es werden nur Verweise beurteilt, die sicher sind.
layers-picture-rule-layers = { $from } darf { $to } nicht nutzen
layers-picture-rule-forbid = { $from } darf { $to } nicht nutzen
layers-picture-rule-edges = Gegen die Reihenfolge der Schichten
layers-picture-panel-places-title = Stellen ({ $count })
layers-picture-panel-more-title = Weitere Verstöße
layers-picture-panel-edges-note = Die Abhängigkeitskarte sieht diesen Verstoß, die Regeln nennen aber keine Stellen dazu.
layers-picture-panel-help = Ein Klick auf einen Pfeil wählt ihn aus; der Name eines Symbols öffnet es im Explorer.
layers-picture-panel-presumed = Vermutet
layers-picture-panel-presumed-hint = Nur die Abhängigkeitskarte sieht diesen Verstoß; keine Regel hat ihn beurteilt und keine Stelle ist bekannt.
layers-level-label = Lage von { $name }
layers-level-own = Eigene Ebene
layers-level-row = Ebene { $number }
layers-level-side = Seitenspur
layers-preview-title = Vorschau der Ebenen
layers-preview-note = Schichten auf einer Ebene stehen in den Bildern nebeneinander. Die Seitenspur steht neben allen Ebenen. An den Regeln ändert die Lage nichts.
layers-preview-row = Ebene { $number }
layers-preview-side = Seitenspur
layers-preview-empty = Noch keine Schichten, die man zeigen könnte.
