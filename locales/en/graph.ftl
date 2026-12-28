# Dependency graph screen.

graph-title = Dependencies
graph-level-label = Level
graph-mode-layers = Layers
graph-mode-namespaces = Namespaces
graph-mode-type-focus = Type focus
graph-depth-one = 1 level
graph-depth-two = 2 levels
graph-toggle-weak = all connections weak
graph-toggle-violations-only = violations only
graph-hint-navigation = Mouse wheel zooms · drag or middle button pans · double click sets the focus
graph-action-fit = Fit to view
graph-legend-uses = uses
graph-legend-used-by = used by
graph-legend-violation = against layering ({ $count })
graph-summary = { $nodes } nodes · { $edges } edges
graph-violation-title =
    { $count ->
        [one] 1 violation in the project:
       *[other] { $count } violations in the project:
    }
graph-violation-show = Show

nav-graph = Dependencies
graph-aria-map = Dependency map
graph-aria-selection = Selection
graph-selected-kind = Layer
graph-stat-references = References
graph-stat-uses = Uses
graph-stat-used-by = Used by
graph-uses-title = Uses · { $count }
graph-used-by-title = Used by · { $count }
graph-link-references = { $count } references
graph-violation-pair = { $from } → { $to } ({ $count })
graph-empty-title = No layers to show
graph-empty-text = This project has no layers yet. Set them, and the map builds up with the next scan.
graph-no-project = Open a project first, then its layers show up here.
graph-no-edges = No dependencies between the layers were found yet.
graph-no-namespaces = No namespaces with types were found in this project.
graph-single-layer = A dependency map needs at least two layers. The "Namespaces" view shows the namespaces of this layer.
graph-failed = The map could not be loaded.
graph-fit-key = F
graph-open-key = Enter
graph-display-label = Display
graph-display-count = Display ({ $count })
graph-depth-label = Depth
graph-depth-off = The depth applies to namespaces and modules. Choose the level "Namespaces" or "Modules" first.
graph-depth-all = all
graph-depth-1 = 1 level
graph-depth-2 = 2 levels
graph-selected-type = Type
graph-types-more = { $count } more types are not shown.
graph-unresolved-uses = { $count } imports name packages of the workspace ({ $packages }) but no unique symbol of them: the name occurs several times in the package, is a member of a type, or only the build creates it. They count as a dependency on the package as a whole.
graph-legend-probable = only probable (number = places; yellow at the selected box)
graph-legend-weak = other dependency
graph-legend-weak-hint = Thin grey lines are dependencies that follow the rules and do not touch the selected box. They are drawn faint so that the selection stands out.
graph-panel-empty = Nothing selected. Click a box on the map to see its details here.
graph-probable-note = Dashed lines are no dependencies in the sense of the rules. They are grey until a box is selected; then those at the box turn yellow. They show where names with several possible targets point to.
graph-types-pick = Choose a type in the explorer first.
graph-namespaces-more = { $count } more namespaces are not shown.
graph-namespace-alone = This namespace has no dependencies on others, and no other uses it.
graph-selected-namespace = Namespace
graph-toggle-critical = Highlight critical
graph-toggle-critical-level = There are no critical symbols to mark on the levels "Layers" and "Modules". Choose the level "Namespaces" or "Type focus".
graph-toggle-critical-no-annotations = This server provides no annotations, so there are no critical symbols.
graph-toggle-critical-only = only critical and their neighbours
graph-legend-critical = System critical
graph-critical-none = No critical symbol on this map.
graph-mode-modules = Modules
graph-selected-module = Module
graph-modules-more = { $count } more modules are not shown here; cycles and risks still count all modules.
graph-modules-table-title = Modules
graph-modules-col-module = Module
graph-modules-col-layer = Layer
graph-modules-col-in = in
graph-modules-col-out = out
graph-modules-col-stability = Stability
graph-modules-col-types = Types
graph-modules-badge-cycle = in a cycle
graph-modules-badge-violations = { $count ->
    [one] 1 violation
   *[other] { $count } violations
}
graph-modules-col-in-hint = How many places in other modules use this module.
graph-modules-col-out-hint = How many places in this module use other modules.
graph-modules-col-stability-hint = Stability = out ÷ (in + out). 0 means many depend on it and it depends on little, so it changes better rarely. 1 means the opposite.
graph-modules-cycles-title = Cycles
graph-modules-cycles-none = No cycles between modules.
graph-modules-cycle-edge = { $from } → { $to }: { $count ->
    [one] 1 place
   *[other] { $count } places
}
graph-modules-cycle-resolve = Ending the cycle takes away the weakest edge: { $from } → { $to } ({ $count ->
    [one] 1 place
   *[other] { $count } places
}).
graph-modules-violations-title = Against the layering
graph-modules-violation = { $from } ({ $fromLayer }) → { $to } ({ $toLayer }): { $count ->
    [one] 1 place
   *[other] { $count } places
}
graph-modules-risks-title = Stands out
graph-modules-risk = { $module } (stability { $stability }) is used in { $incoming ->
    [one] 1 place
   *[other] { $incoming } places
} and itself depends on { $other } (stability { $otherStability }), which changes more often.
graph-modules-places-show = { $count ->
    [one] Show the place
   *[other] Show the { $count } places
}
graph-modules-places-hide = Hide the places
graph-modules-place-uses = { $from } → { $to }
graph-modules-places-more = { $count ->
    [one] 1 more place is not shown.
   *[other] { $count } more places are not shown.
}
graph-modules-places-col-file = File
graph-modules-places-col-from = From
graph-modules-places-col-to = To
graph-modules-places-col-folder = Folder
graph-modules-places-failed = The places could not be loaded.
graph-modules-legend-cycle = in a cycle
graph-toggle-violations-only-hint = Only available in the "Layers" view: that is where layering violations are drawn as connections. For modules the side panel lists them under "Against the layering".
graph-modules-badge-cycle-hint = Cycle: this module depends on itself through other modules (A needs B, B needs A). The side panel names the weakest edge that ends the cycle.

# Matrix view of the dependencies (ADR 0192, mock 78).
graph-view-label = View
graph-view-map = Map
graph-view-matrix = Matrix
graph-view-matrix-off = The matrix shows modules. Choose the level "Modules" first.
graph-view-picture = Picture
graph-view-picture-off = The picture shows the layers. Choose the level "Layers" first.
graph-matrix-aria = Dependency matrix of the modules
graph-matrix-search = Search module
graph-matrix-group = Group by layers
graph-matrix-copy = Copy as Markdown
graph-matrix-copied = Copied
graph-matrix-copy-failed = Not copied
graph-matrix-corner = Row uses column
graph-matrix-no-layer = (no layer)
graph-matrix-cell = { $from } uses { $to }: { $count }
graph-matrix-none = There are no dependencies between modules to show.
graph-matrix-how-title = How to read it
graph-matrix-how = A row uses a column, and the number is how many places use it. Below the diagonal a module uses one that comes before it, as intended. Above the diagonal a dependency goes back, which is a violation. An orange frame marks a cycle.
graph-matrix-legend-title = Legend
graph-matrix-legend-few = few uses
graph-matrix-legend-many = many uses
graph-matrix-legend-violation = Violation of layers or rules
graph-matrix-legend-cycle = Part of a cycle
graph-matrix-side-kind = Relation
graph-matrix-side-empty = Select a cell to see the relation and its places.
graph-matrix-fact-uses = Uses
graph-matrix-fact-reverse = Opposite direction
graph-matrix-fact-kind = Kind
graph-matrix-kind-cycle = Cycle
graph-matrix-kind-violation = Violation
graph-matrix-kind-plain = Allowed
graph-matrix-reverse-none = none
graph-matrix-fact-layers = Layers
graph-matrix-summary = { $modules } modules · { $relations } relations · { $violations } violations · { $cycles } cycles
graph-matrix-violations-title = Violations in this view
graph-matrix-cell-violation = { $from } uses { $to }: { $count }, violation
graph-matrix-cell-cycle = { $from } uses { $to }: { $count }, in a cycle
graph-matrix-collapse = Collapse this layer
graph-matrix-expand = Show this layer again

# Bundled edges view of the dependencies (ADR 0193, mock 82).
graph-view-bundled = Bundled
graph-unit-label = Level
graph-unit-modules = Modules
graph-unit-files = Files
graph-unit-files-places = The places of a dependency between two files are not listed yet. Choose the level "Modules" to follow a dependency to the code.
graph-files-more = { $count } more files are not shown here; cycles and violations still count all files.
graph-files-matrix-summary = { $modules } files · { $relations } relations · { $violations } violations · { $cycles } cycles
graph-files-bundled-summary = { $modules } files · { $relations } relations · { $violations } violations
graph-bundled-aria = Bundled dependencies of the modules
graph-bundled-title = Bundled edges
graph-bundled-summary = { $modules } modules · { $relations } relations · { $violations } violations
graph-bundled-only-violations = Only violations
graph-bundled-strength = Smoothing of the bundles
graph-bundled-loose = loose
graph-bundled-tight = tightly bundled
graph-bundled-how-title = How to read it
graph-bundled-how = Outside, the modules, grouped by layer. A line is a dependency between two modules; lines with a similar path run as one strand through the middle. Choose a module to see what it uses and what uses it. Violations stay red. For exact numbers use the matrix.
graph-bundled-legend-out = the chosen module uses
graph-bundled-legend-in = uses the chosen module
graph-bundled-legend-violation = violation
graph-bundled-legend-other = other dependencies (faded)
graph-bundled-side-kind = Module
graph-bundled-side-empty = Choose a module in the picture or in the list to see its relations.
graph-bundled-list-title = Modules
graph-bundled-fact-uses = Uses
graph-bundled-fact-used-by = Used by
graph-bundled-fact-violations = Violations
graph-bundled-fact-cycle = Cycle
graph-bundled-yes = in a cycle
graph-bundled-none = none
graph-bundled-strongest = Strongest relations
graph-bundled-relation-out = { $module } →
graph-bundled-relation-in = ← { $module }
graph-bundled-clear = Choose no module
# The matrix for large projects (ADR 0198, mocks 84 to 86).
graph-matrix-fold = Group by folders
graph-matrix-fold-off = The folders are only used while "Group by folders" is on and no module is in the focus.
graph-matrix-only-used = Only modules with relations
graph-matrix-open-all = Open all folders
graph-matrix-close-all = Close all folders
graph-matrix-folder-close = Close the folder { $path }
graph-matrix-folder-open = Open the folder { $path } ({ $count } modules)
graph-matrix-cell-tip = { $from } uses { $to }: { $count }
graph-matrix-zoom = Zoom
graph-matrix-zoom-value = { $percent } %
graph-matrix-mode = Show
graph-matrix-mode-all = Whole matrix
graph-matrix-mode-focus = Focus on one module
graph-matrix-focus-none = Press the name of a module in a row or column head, or select a cell, to choose the module.
graph-matrix-focus-head = Focus on { $name }
graph-matrix-focus-button = Focus on { $name }
graph-matrix-focus-summary = { $shown } of { $all } modules: { $name }, what it uses and who uses it
graph-matrix-overview = Overview of the whole matrix; press a place to go there
graph-matrix-parts-title = Behind this cell ({ $count })
graph-matrix-part = { $from } → { $to }: { $count }
graph-matrix-parts-hint = Press a pair to open both folders and select it.
graph-matrix-inner-violation = ! violation inside
graph-matrix-inner-cycle = ! cycle inside

graph-possible-title = Possible cycles
graph-possible-badge = not counted
graph-possible-note = They only arise if probable references count. They change no number and no rule.
graph-possible-via = via
graph-possible-mark = possible
graph-toggle-possible = show possible cycles
graph-toggle-possible-hint = Only available for the level "Modules": that is where the cycles between modules are listed.
graph-possible-more = … and { $count } more. The tool get_dependencies lists all of them.
