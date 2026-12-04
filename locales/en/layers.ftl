# Setting layers: a choice from the detected namespaces (ADR 0065).

nav-layers = Layers
layers-title = Layers
layers-subtitle = Build layers from the detected namespaces. The choice is saved in .codeskimr.toml in the project folder.
layers-no-project = Pick a project first, the one whose layers you want to set.
layers-not-scanned = The project has not been scanned yet, so there are no namespaces to choose from. Scan it first.
layers-not-editable = A Git project has no project folder the layers could be written to. Add them to the .codeskimr.toml of the repository.
layers-load-failed = The layers of the project could not be read.
layers-namespaces-title = Detected namespaces
layers-namespaces-note = A tick selects the namespace together with everything below it.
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
layers-saving = Saving and scanning …
layers-reset = Discard changes
layers-invalid = Every layer needs a name of its own and at least one namespace.
layers-saved = Saved. The new scan is done.
layers-draft-kept = Your unsaved draft from before is back.
layers-file-note = Saving only replaces the [[layers]] blocks of the file; the "may_use" permissions stay for layers of the same name. Comments inside the old blocks are lost.
layers-hint-title = No layers set yet
layers-hint-text = Without layers everything stays ungrouped and the dependency map is empty.
layers-hint-action = Set layers
layers-add-selection-off = Choose types in the explorer or the list first, then add them to this layer.
layers-create-off = Choose types and give the layer a name first.
layers-save-off-unchanged = Nothing was changed.
layers-reset-off = Nothing was changed, so there is nothing to discard.
layers-suggest-open = Suggest from dependencies …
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
layers-suggest-write-off-git = A Git project has no project file to write to. Take the layers over into the editor or copy the text.
layers-suggest-writing = Saving and scanning …
