# Explorer screen.

explorer-title = Explorer
explorer-freshness = Working folder · { $age } old
explorer-filter-tree = Filter tree
explorer-action-uses = Usages
explorer-action-graph = Layer graph
explorer-tab-members = Members { $count }
explorer-tab-dependencies = Dependencies { $count }
explorer-filter-all = All
explorer-filter-properties = Properties
explorer-filter-methods = Methods
explorer-filter-public-only = public only
explorer-column-name = Name
explorer-column-signature = Type / signature
explorer-column-access = Access
explorer-column-uses = Uses
explorer-column-lines = Lines
explorer-status-totals = { $types } types · { $methods } methods · { $properties } properties
explorer-status-virtualised = Tree virtualised: { $rendered } of { $total } rows rendered
explorer-action-editor = Open in editor
explorer-back-to-members = ← Back to the members
explorer-collapse-all = Collapse all
explorer-reveal-selection = Show selection in tree
explorer-structure-label = Structure
explorer-tree-column-languages = Languages
explorer-tree-column-count = Count
explorer-details-label = Details
explorer-column-complexity = CC
explorer-column-complexity-tip = Cyclomatic complexity: up to { $good } good, up to { $medium } medium, above that high
explorer-column-uses-tip = Places that use the member
explorer-layer-other = (no layer)
explorer-namespace-root = (root)
explorer-group-fields = Properties & fields
explorer-group-methods = Methods
explorer-overview-title = Overview
explorer-overview-counts =
    { $layers ->
        [one] { NUMBER($layers) } layer
       *[other] { NUMBER($layers) } layers
    } · { $namespaces ->
        [one] { NUMBER($namespaces) } namespace
       *[other] { NUMBER($namespaces) } namespaces
    } · { $types ->
        [one] { NUMBER($types) } type
       *[other] { NUMBER($types) } types
    }
explorer-overview-hint = Open a layer and pick a type to see its metrics and members.
explorer-no-project-title = No project open
explorer-no-project-text = Open a project in the project list first, then its structure shows up here.
explorer-not-scanned = This project has not been scanned yet. Scan it in the project list.
explorer-no-types = The newest snapshot found no types.
explorer-no-members = This symbol has no members.
explorer-load-failed = The structure could not be loaded.
explorer-metric-loc = Lines of code
explorer-metric-loc-tip = Lines without blank and comment lines
explorer-metric-cc = Σ cyclomatic complexity
explorer-metric-cc-tip = Sum of the cyclomatic complexity of the members: up to { $good } per member is good, up to { $medium } medium
explorer-metric-cc-max = Max cyclomatic complexity
explorer-metric-cc-max-tip = Highest cyclomatic complexity of a single member: up to { $good } is good, up to { $medium } medium
explorer-metric-mi = Maintainability
explorer-metric-mi-tip = Maintainability index 0 to 100: from { $good } good, from { $medium } medium
explorer-metric-members = Members
explorer-metric-members-tip = Direct members of the type
explorer-metric-ce = uses (Ce)
explorer-metric-ce-tip = Outgoing coupling
explorer-metric-ca = used by (Ca)
explorer-metric-ca-tip = Incoming coupling
explorer-metric-instability = Instability
explorer-metric-instability-tip = Ce / (Ca + Ce): up to { $good } stable, up to { $medium } medium
explorer-metric-bound = upper bound
explorer-metric-bound-tip = Level 1 counts every reference, also the probable ones, and level 2 has not confirmed this language of the project: the figure is an upper bound.
explorer-group-types = Nested types
explorer-group-aliases = Type aliases
explorer-loading = Reading the structure …
explorer-metric-properties = Properties
explorer-metric-properties-tip = Properties of the type
explorer-metric-fields = Fields etc.
explorer-metric-fields-tip = Fields, constants, events and enum members
explorer-metric-methods = Methods
explorer-metric-methods-tip = Methods, constructors and functions
explorer-source-name-hint = Alt+click: usages
explorer-source-label = Source
explorer-source-loading = Reading the source …
explorer-source-failed = The source could not be read.
explorer-source-unavailable = The source of a Git project is not shown here yet.
explorer-source-empty = The file is shorter than at the last snapshot. Scan the project again.
explorer-source-truncated = Shows the first { $count } lines of the declaration.
explorer-source-no-colours = Too long for syntax colours: the code is shown without colours.
explorer-source-cut = { $shown } of { $total } lines shown
explorer-source-pick = Pick a type or a member to see its source.
explorer-uses-open = Show the usages
explorer-source-excluded = The source code is not part of this export.
explorer-source-copy = Copy code
explorer-source-copied = Copied
explorer-source-copy-failed = Not copied
explorer-link-open = Show { $name } in the explorer
explorer-link-no-project = Open a project first, then the symbol can be shown in the explorer.
explorer-link-failed = The explorer could not be opened.
explorer-action-graph-off = This symbol has no layer, so there is nothing to show in the layer graph.
source-stale = The file changed since the last scan, so the lines and marks may not fit the symbol any more. Scan the project again.
explorer-git-title = Git history
explorer-git-source = Git
explorer-git-last = Last change
explorer-git-changes = Commits
explorer-git-changes-count = { $count }
explorer-git-changes-more = more than { $count }
explorer-git-author = Main author
explorer-git-author-share = { $name } ({ $share } %)
explorer-git-author-none = No person counts (lines older than the history, or bots)
explorer-git-author-hidden = The project shows no authors
explorer-git-author-too-big = Not computed: the file is too big
explorer-git-author-too-slow = Not computed: it took too long
explorer-git-author-busy = Other files are being computed, open this one again in a moment
explorer-git-author-unavailable = Not available for this file
explorer-git-none = No commit in the history read changed these lines.
explorer-git-approximate = The commits are matched to the symbol by the lines they changed (an approximation): lines that moved since a commit can be matched wrongly. Authors appear as the project shows them.
explorer-git-off-open = Open settings
explorer-git-off = Git history is off. Switch it on in the settings of the project (tab Git history).
explorer-column-changed = Last changed
explorer-column-changed-tip = When a commit last touched the lines of the member. Matched over the lines of the commits, so it is an approximation.
explorer-column-changes = Changes 12 mo.
explorer-column-changes-tip = How many commits touched the lines of the member in the last 12 months.
explorer-column-trend = Trend
explorer-column-trend-tip = The commits of each of the last 12 months, the oldest at the left. Sorts by recent activity.
explorer-trend-label = Commits per month, oldest first: { $months }
