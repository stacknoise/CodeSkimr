# Die Ansicht „Sequenz“ einer Funktion, Methode oder eines Konstruktors im Explorer (ADR 0197, Mock 81).

sequence-tab = Sequenz
sequence-depth = Tiefe
sequence-show-label = Zeigen
sequence-show-all = Geprüft + Vermutet
sequence-show-checked = nur Geprüft
sequence-back = Zurück
sequence-back-tip = Zurück zum Symbol, von dem du in die Sequenz gesprungen bist.
sequence-back-off = Es gibt noch keinen Sprung, zu dem man zurückkehren könnte.
sequence-copy = Als Mermaid kopieren
sequence-copied = Kopiert
sequence-runtime = Laufzeit-Reihenfolge
sequence-runtime-off = Die Reihenfolge ist die des Codes, nicht die eines Laufs.
sequence-loading = Die Aufrufe werden gelesen …
sequence-failed = Die Aufrufe dieses Symbols konnten nicht gelesen werden.
sequence-empty = Dieses Symbol macht keine Aufrufe, die der Scan gefunden hat.
sequence-svg-label = Die Aufrufe des Symbols als Sequenzdiagramm
sequence-call-label = Aufruf { $number }: { $name }
sequence-count = Sequenz ab { $name } · Tiefe { $depth } · { $calls ->
    [one] 1 Aufruf
   *[other] { $calls } Aufrufe
} in { $classes ->
    [one] 1 Klasse
   *[other] { $classes } Klassen
}
sequence-cut = { $count ->
    [one] 1 weiterer Aufruf ist nicht gezeichnet (Grenze des Diagramms).
   *[other] { $count } weitere Aufrufe sind nicht gezeichnet (Grenze des Diagramms).
}
sequence-panel-title = Der gewählte Aufruf
sequence-panel-hint = Klicke die Nummer eines Pfeils an, um zu sehen, wo der Aufruf steht und wie sicher er ist.
sequence-panel-kind = Aufruf { $number } von { $total }
sequence-panel-call = Aufruf
sequence-panel-place = Stelle
sequence-panel-check = Prüfung
sequence-checked = Geprüft
sequence-presumed = Vermutet
sequence-panel-targets = Mögliche Ziele ({ $count })
sequence-panel-note = Die Reihenfolge ist die im Quelltext, nicht die eines Laufs. Der Auflöser ist nicht sicher, welches Ziel gemeint ist; der Aufruf wird deshalb nicht weiterverfolgt.
sequence-frame-loop = Schleife
sequence-frame-if = wenn
sequence-frame-else = sonst
sequence-panel-path = Pfad
