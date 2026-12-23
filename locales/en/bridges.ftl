# The screen "Bridges": links across the borders of languages (ADR 0126).

nav-bridges = Bridges
bridges-title = Bridges
bridges-subtitle = Links across the borders of languages that you set in .codeskimr.toml. They count as "declared", never as checked.
bridges-no-project = Choose a project first to see its bridges.
bridges-invalid = The links across the sub projects cannot be worked out. Correct the rules below or the file `.codeskimr.toml` of the main project; until then the page lists the rules without links.
bridges-not-scanned = The project has not been scanned yet, so there are no links yet.
bridges-load-failed = The bridges of the project could not be read.
bridges-none = The project file has no bridge rules yet. Add one or accept a suggestion.
bridges-tab-rules = Rules
bridges-tab-links = Links
bridges-add = Add rule
bridges-git = A Git project has no project file to write the rule into.
bridges-running = While a scan runs, what is shown belongs to the scan before. Wait until it is done.
bridges-change = Change
bridges-delete = Delete
bridges-link-count = { $count } links
bridges-too-wide = { $code } · too wide, links nothing
bridges-too-wide-hint = The rule would link more places than the limit allows. Make one side more precise.
bridges-provider = Provider
bridges-consumer = Consumer
bridges-kind-command = Command
bridges-kind-key = Key
bridges-kind-name = Name
bridges-kind-route = Route
bridges-col-rule = Rule
bridges-col-kind = Kind
bridges-col-consumer = Consumer
bridges-col-provider = Provider
bridges-col-consumer-path = Consumer file
bridges-col-provider-path = Provider file
bridges-col-contract = Contract
bridges-col-source = File
bridges-symbol-explorer = Show { $name } in the explorer
bridges-links-foot = { $shown } of { $total } links shown. A click on the symbol name jumps to the explorer.
bridges-suggest-title = Suggestions from the files of the project
bridges-suggest-source = from { $file }
bridges-suggest-cut = The search reached a limit; more files may be missing.
bridges-suggest-left-out =
    { $count ->
        [one] One file was not read because it is too big or nested too deep.
       *[other] { $count } files were not read because they are too big or nested too deep.
    }
bridges-accept = Accept
bridges-accept-hint = Opens the suggestion as a new rule; you still choose the languages.
bridges-dialog-new = Add rule
bridges-dialog-edit = Change rule: { $name }
bridges-dialog-delete = Delete rule: { $name }
bridges-delete-text = The rule "{ $name }" is removed from .codeskimr.toml. Its links disappear.
bridges-field-name = Name
bridges-field-kind = Kind
bridges-field-contract = Contract
bridges-field-language = Language
bridges-field-paths = Files (one pattern per line)
bridges-field-symbols = Symbols (one pattern per line)
bridges-field-reason = Reason (free text)
bridges-any-language = any
bridges-preview-checking = Preview is being calculated …
bridges-preview-invalid = No preview: name, contract and one condition per side are missing, or the name is taken.
bridges-preview-unscanned = The project has not been scanned yet; the preview comes with the first scan.
bridges-preview-links = Preview: { $count } links, limit { $limit }.
bridges-preview-wide = Preview: { $count } links would be more than the limit { $limit }; the rule would link nothing.
bridges-promise = Is written to .codeskimr.toml
bridges-cancel = Cancel
bridges-save = Save
bridges-save-off = Name, contract and one condition per side are needed; the name must be unique.
bridges-delete-confirm = Delete
bridges-save-failed = The rules could not be saved.
bridges-subtitle-main = Links across the borders of languages and projects. They count as "declared", never as checked. The rules are in the .codeskimr.toml of the main project.
bridges-project-all = all
bridges-stale-label = State
bridges-stale = { $oldest } was last scanned {$oldest_ago}, {$newest} {$newest_ago}. Links read the newest snapshot of each sub project.
bridges-rescan = Scan { $name } again
bridges-waiting = Not scanned yet: { $names }. There are no links until they are.
bridges-field-project = Sub project
bridges-project-choose = Choose a sub project
bridges-tab-diagram = Diagram
bridges-flow-join = {" · "}
bridges-flow-command =
    { $count ->
        [one] { $count } command
       *[other] { $count } commands
    }
bridges-flow-key =
    { $count ->
        [one] { $count } key
       *[other] { $count } keys
    }
bridges-flow-name =
    { $count ->
        [one] { $count } name
       *[other] { $count } names
    }
bridges-flow-route =
    { $count ->
        [one] { $count } route
       *[other] { $count } routes
    }
bridges-diagram-pair = { $consumer } → { $provider } · { $count } links
bridges-diagram-scan = Scan { $when }
bridges-diagram-not-scanned = Not scanned yet
bridges-diagram-legend = An arrow means "uses". The more opaque it is, the more links it has compared with the strongest arrow. Where no arrow runs, no rule connects the two sub projects. Links inside one sub project are not drawn. A click on an arrow fills the table below, a second click lets go of it.
bridges-diagram-pick = Choose an arrow to see its links.
bridges-diagram-none = No rule links two sub projects yet.
