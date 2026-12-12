# The panel "Background processes" (ADR 0123): everything that runs or ran in the background.
jobs-button-none = Background processes, none running
jobs-button-label = Background processes, { $count } running
jobs-button-failed = Background processes, { $count } running, one process failed
jobs-title = Background processes
jobs-close = Close
jobs-tabs-label = Background processes by state
jobs-tab-running = Running
jobs-tab-waiting = Waiting
jobs-tab-ended = Ended
jobs-kind-scan = Scan
jobs-kind-scan-full = Scan (full)
jobs-kind-scan-incremental = Scan (incremental)
jobs-kind-level2 = Level 2 check
jobs-kind-level2-language = Level 2 check ({ $language })
jobs-kind-stats = Load statistics
jobs-kind-export = Export as HTML
jobs-kind-rules = Check rules
jobs-kind-compact = Shrink file
jobs-kind-sweep = Delete old snapshots
jobs-kind-ai-explain = AI explanation
jobs-state-waiting = waiting
jobs-project = Project { $project }
jobs-since = for { $time }
jobs-ago = { $time } ago
jobs-after = after { $time }
jobs-count = { $done } of { $total }
jobs-count-unknown = amount not known yet
jobs-span-seconds = { $value } s
jobs-span-minutes = { $value } min
jobs-span-hours = { $value } h
jobs-cancel = Cancel
jobs-retry = Retry
jobs-retry-why-running = This work is already running.
jobs-cancel-asked = Cancelling …
jobs-cancel-why-agent = This scan runs in an agent (MCP) and cannot be stopped from here.
jobs-cancel-why-stopping = Cancelling was asked for; the process stops at its next safe point.
jobs-cancel-why-none = This process has no safe point to stop at.
jobs-cancel-failed = Cancelling did not work.
jobs-empty-running = Nothing is running in the background right now.
jobs-empty-waiting = Nothing is waiting for its turn.
jobs-empty-ended = Nothing has ended yet.
jobs-scans-hint = The history of the scans of a project is on its tab "Scan".
jobs-footer-running = Tip: cancelling leaves data that is already saved untouched.
jobs-footer-esc = Esc closes
jobs-clear = Clear list
jobs-clear-note = The last { $count } are kept
jobs-clear-failed = The list could not be cleared.
jobs-status-running =
    { $count ->
        [one] { $count } background process running
       *[other] { $count } background processes running
    }
jobs-status-none = no background processes
jobs-status-open = Open the panel of background processes
jobs-details = Details
jobs-details-hide = Hide details
jobs-details-none = No details are stored for this failure. The project page shows the last stage 2 run in the tab "Exact check (stage 2)"; the terminal shows more with codeskimr scan.
