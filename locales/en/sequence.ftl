# The view "Sequence" of a function, method or constructor in the explorer (ADR 0197, mock 81).

sequence-tab = Sequence
sequence-depth = Depth
sequence-show-label = Show
sequence-show-all = Checked + presumed
sequence-show-checked = Checked only
sequence-back = Back
sequence-back-tip = Go back to the symbol you jumped from in the sequence.
sequence-back-off = There is no jump yet to go back from.
sequence-copy = Copy as Mermaid
sequence-copied = Copied
sequence-runtime = Runtime order
sequence-runtime-off = The order is the order of the code, not of a run.
sequence-loading = Reading the calls …
sequence-failed = The calls of this symbol could not be read.
sequence-empty = This symbol makes no calls that the scan found.
sequence-svg-label = The calls of the symbol as a sequence diagram
sequence-call-label = Call { $number }: { $name }
sequence-count = Sequence from { $name } · depth { $depth } · { $calls ->
    [one] 1 call
   *[other] { $calls } calls
} in { $classes ->
    [one] 1 class
   *[other] { $classes } classes
}
sequence-cut = { $count ->
    [one] 1 more call is not drawn (the limit of the diagram).
   *[other] { $count } more calls are not drawn (the limit of the diagram).
}
sequence-panel-title = The selected call
sequence-panel-hint = Press the number of an arrow to see where the call stands and how sure it is.
sequence-panel-kind = Call { $number } of { $total }
sequence-panel-call = Call
sequence-panel-place = Place
sequence-panel-check = Check
sequence-checked = Checked
sequence-presumed = Presumed
sequence-panel-targets = Possible targets ({ $count })
sequence-panel-note = The order is the order in the source text, not of a run. The resolver is not sure which target is meant, so the call is not followed further.
sequence-frame-loop = loop
sequence-frame-if = if
sequence-frame-else = else
sequence-panel-path = Path
