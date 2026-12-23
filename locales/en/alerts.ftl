# Alerts about changed system-critical symbols and the board of tasks (ADR 0068, mocks 15 and 16).

nav-annotations = Annotations
alerts-bell-label = Alerts, { $count } open
alerts-bell-none = Alerts, none open
alerts-title = Alerts
alerts-open-chip = { $count } open
alerts-close = Close alerts
alerts-dismiss-all = Dismiss all open alerts
alerts-dismiss-all-ask = Dismiss all { $count } alerts of this tab?
alerts-dismiss-all-yes = Yes, dismiss all
alerts-tabs-label = Kinds of alerts
alerts-tab-open = Open
alerts-tab-changed = Changed
alerts-tab-removed = Removed
alerts-tab-done = Dismissed
alerts-kind-changed = CHANGED
alerts-kind-removed = REMOVED
alerts-kind-orphaned = ORPHANED
alerts-text-changed = Changed: { $what }.
alerts-text-changed-plain = The symbol changed.
alerts-change-content = content
alerts-change-signature = signature
alerts-change-cc = complexity
alerts-change-loc = lines of code
alerts-text-removed = The symbol no longer exists. { $count ->
    [one] 1 place still refers to it.
   *[other] { $count } places still refer to it.
}
alerts-text-removed-plain = The symbol no longer exists.
alerts-text-orphaned = Target not found. Closest symbol: { $closest }.
alerts-text-orphaned-plain = Target not found.
alerts-seen = seen { $count } times
alerts-trigger-scan = scan
alerts-trigger-watcher = file watcher
alerts-trigger-fetch = Git check
alerts-reason = Reason: { $reason }
alerts-reassign = Reassign
alerts-remove-mark = Remove mark
alerts-dismiss = Dismiss alert: { $name }
alerts-dismissed-on = dismissed { $when }
alerts-baseline = Compared with: the last confirmed state of the symbol
alerts-footer = Orphaned targets are in the tab "Removed". A click jumps to the member, the cross dismisses the alert.
alerts-empty = No alerts here.
alerts-loading = Reading alerts ...
alerts-failed = The alerts could not be read.
alerts-action-failed = The alert could not be changed.
board-title = Annotations
board-chip-tasks = Tasks { $count } open
board-chip-notes = Notes { $count }
board-chip-critical = Critical { $count }
board-notes-more = Show more notes ({ $shown } of { $total })
board-notes-more-failed = More notes could not be read.
board-filters-label = Filter of the tasks
board-filter-mine = Mine
board-filter-mine-unknown = Your name is not known yet because the server did not say it.
board-filter-critical = Only critical
board-filter-due = Due
board-column = { $name } ({ $count })
board-empty-column = No tasks
board-empty = No tasks yet. Add one in the explorer with T.
board-empty-notes = No notes yet. Add one in the explorer with N.
board-empty-critical = Nothing is marked as critical yet. Mark a symbol in the explorer with K.
board-delete-failed = The entry could not be deleted.
board-view-label = Show tasks or notes
board-loading = Reading tasks ...
board-failed = The tasks could not be read.
board-open-symbol = Show in the explorer: { $name }
board-done-on = done { $date }

review-entry-section = AI code review
review-entry-done = AI code review finished
review-entry-running = AI code review running
review-entry-failed = AI code review failed
review-entry-cancelled = AI code review cancelled
review-entry-done-line = { $symbol } · { $count ->
    [one] 1 finding
   *[other] { $count } findings
} · not saved
review-entry-running-line = { $symbol } · for { $time }
review-entry-ended-line = { $symbol }
review-entry-view = View
review-entry-cancel = Cancel
review-entry-close = Close
review-entry-close-label = Close the message about { $symbol }
review-entry-copy = Copy details

waiting-instructions-section = Instructions for approval
waiting-instructions-line = Instruction waits for approval
waiting-instructions-open = Review

decided-instruction-approved = Instruction approved { $when }
decided-instruction-rejected = Instruction rejected { $when }

other-waiting-line = { $count ->
    [one] 1 instruction waits for approval in this project
   *[other] { $count } instructions wait for approval in this project
}
other-waiting-open = Open
