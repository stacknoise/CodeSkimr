# Setting layers: a choice from the detected namespaces (ADR 0065).

nav-layers = Layers
layers-title = Layers
layers-subtitle = Build layers from the detected namespaces. The choice is saved in the .codeskimr.toml of the project, for a Git project in a local file of CodeSkimr.
layers-no-project = Pick a project first, the one whose layers you want to set.
layers-not-scanned = The project has not been scanned yet, so there are no namespaces to choose from. Scan it first.
layers-load-failed = The layers of the project could not be read.
layers-namespaces-title = Detected namespaces
layers-namespaces-note = A tick selects the namespace together with everything below it. A namespace that a layer has already is locked: it belongs to one layer only.
layers-namespaces-empty = The last snapshot found no namespaces.
layers-types = { $count ->
    [one] { NUMBER($count) } type
   *[other] { NUMBER($count) } types
}
layers-owned-by = in "{ $layer }"
layers-expand = Expand { $name }
layers-collapse = Collapse { $name }
layers-select = Select { $name }
layers-selected-count = { $count ->
    [one] { NUMBER($count) } selected
   *[other] { NUMBER($count) } selected
}
layers-layers-title = Your layers
layers-order-note = The order counts: if a name fits several layers, the first one wins. Outer layers come first.
layers-empty = No layers yet. Select namespaces on the left and make a layer from them.
layers-new-name = Name of the new layer
layers-new-action = Create layer from selection
layers-add-selection = Add selection
layers-name-label = Name of the layer
layers-move-up = Move { $name } up
layers-move-down = Move { $name } down
layers-remove = Remove { $name }
layers-remove-namespace = Take { $name } out of the layer
layers-save = Save and scan again
layers-saving = Saving and scanning
layers-reset = Discard changes
layers-invalid = Every layer needs a name of its own and at least one namespace, and no namespace may stand in two layers.
layers-saved = Saved. The new scan is done.
layers-draft-kept = Your unsaved draft from before is back.
layers-file-note = Saving only replaces the [[layers]] blocks of the file; the "may_use" permissions stay for layers of the same name. Comments inside the old blocks are lost.
layers-hint-title = No layers set yet
layers-hint-text = Without layers everything stays ungrouped and the dependency map is empty.
layers-hint-action = Set layers
layers-old-names-title = The names in this project are from an older version
layers-old-names-text = This program names code differently than the one that made the last scan, so the layers and rules may show many names without a layer. A full scan names everything anew.
layers-old-names-action = Run a full scan
layers-add-selection-off = Choose types in the explorer or the list first, then add them to this layer.
layers-create-off = Choose types and give the layer a name first.
layers-save-off-unchanged = Nothing was changed.
layers-reset-off = Nothing was changed, so there is nothing to discard.
layers-suggest-open = Suggest from dependencies
layers-suggest-open-title = Proposes layers from the dependencies the last snapshot measured. Nothing is saved before you confirm.
layers-suggest-title = Suggest layers
layers-suggest-loading = Measuring the dependencies …
layers-suggest-failed = The suggestion could not be made.
layers-suggest-intro = From { $count ->
    [one] { NUMBER($count) } checked reference.
   *[other] { NUMBER($count) } checked references.
} Low layers are used by as many layers as possible and use as few as possible.
layers-suggest-empty = The last snapshot found no dependencies between namespaces, so there is nothing to suggest.
layers-suggest-col-layer = Layer
layers-suggest-col-namespaces = Namespaces
layers-suggest-col-may-use = May use
layers-suggest-col-certainty = Certainty
layers-suggest-uses-none = none
layers-suggest-clear = clear
layers-suggest-back = { $count ->
    [one] { NUMBER($count) } back reference
   *[other] { NUMBER($count) } back references
}
layers-suggest-preview = The text for the project file
layers-suggest-warning-title = Only a suggestion.
layers-suggest-warning-names = The layers are named layer-1, layer-2 and so on; rename them in the editor.
layers-suggest-warning-back = { $count ->
    [one] { NUMBER($count) } reference goes from a lower to a higher layer
   *[other] { NUMBER($count) } references go from a lower to a higher layer
} and would be reported as violations of the layers afterwards. Check the marked rows.
layers-suggest-followed = Sits in the layer of the namespace above it: { $names }.
layers-suggest-unplaced = No dependency, so no layer: { $names }.
layers-suggest-replaces = Writing replaces the { $count ->
    [one] { NUMBER($count) } layer
   *[other] { NUMBER($count) } layers
} that the project has now.
layers-suggest-cancel = Cancel
layers-suggest-take = Take over into the editor
layers-suggest-take-title = The layers appear in the editor. Nothing is saved yet.
layers-suggest-write = Write into .codeskimr.toml
layers-suggest-writing = Saving and scanning

# The picture of the layers as stacked bands (ADR 0196, mock 83).
layers-picture-off-scan = A picture needs a scan of the project.
layers-picture-off-layers = A picture needs layers. Set them in the list first.
layers-picture-show-label = Show
layers-picture-show-all = All arrows
layers-picture-show-violations = Violations only
layers-picture-loading = Reading the modules and the rules …
layers-picture-failed = The picture of the layers could not be read.
layers-picture-svg-label = The layers as stacked bands with the references between them
layers-picture-band-label = Layer { $name }
layers-picture-may-use = may use: { $layers }
layers-picture-may-use-none = may use nothing
layers-picture-files = { $count ->
    [one] 1 file
   *[other] { $count } files
}
layers-picture-cell-uses = uses { $out } · used { $in }
layers-picture-chip-cycle = Cycle { $from } ↔ { $to } · { $count ->
    [one] 1 back reference
   *[other] { $count } back references
}
layers-picture-chip-rule = Rule: { $from } → { $to } · { $count ->
    [one] 1 place
   *[other] { $count } places
}
layers-picture-arrow-label = { $from } to { $to }: { $count } references
layers-picture-arrow-violation-label = Violation, { $from } to { $to }: { $count } references
layers-picture-loose-title = No layer
layers-picture-loose-note = No rule applies here.
layers-picture-loose-label = Modules without a layer
layers-picture-legend-allowed = allowed, the number is the references
layers-picture-legend-violation = violation (layer rule or rule)
layers-picture-legend-loose = no layer
layers-picture-left = { $count ->
    [one] 1 more module is not drawn (the limit of the dependency map).
   *[other] { $count } more modules are not drawn (the limit of the dependency map).
}
layers-picture-panel-title = Details of the picture
layers-picture-panel-hint = Press a red arrow or a rule to see where it is broken.
layers-picture-panel-kind = Violation
layers-picture-panel-layers = Layers
layers-picture-panel-rule = Rule
layers-picture-panel-places = Places
layers-picture-panel-check = Check
layers-picture-panel-judged = Checked
layers-picture-panel-judged-hint = Only references that are certain are judged.
layers-picture-rule-layers = { $from } may not use { $to }
layers-picture-rule-forbid = { $from } must not use { $to }
layers-picture-rule-edges = Against the order of the layers
layers-picture-panel-places-title = Places ({ $count })
layers-picture-panel-more-title = Other violations
layers-picture-panel-edges-note = The dependency map sees this break, but the rules list no places for it.
layers-picture-panel-help = Pressing an arrow selects it; the name of a symbol opens it in the explorer.
layers-picture-panel-presumed = Presumed
layers-picture-panel-presumed-hint = Only the dependency map sees this break; no rule judged it and no place is known.
layers-level-label = Position of { $name }
layers-level-own = Own level
layers-level-row = Level { $number }
layers-level-side = Side lane
layers-preview-title = Preview of the levels
layers-preview-note = Layers on one level stand side by side in the pictures. The side lane stands beside all levels. The position changes no rule.
layers-preview-row = Level { $number }
layers-preview-side = Side lane
layers-preview-empty = No layers to show yet.
