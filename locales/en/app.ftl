# Shared texts of the application shell: header, status bar, common actions.

app-name = CodeSkimr
app-workspace = Workspace
app-workspace-local = Local
app-search-placeholder = Type, member or command
app-search-advanced = Advanced search
app-search-advanced-hint = With filters, files and explanations (Ctrl Shift K)
app-search-shortcut = Ctrl K
app-chip-folder = Working folder
app-watching = Watching for changes
app-sample-data = Sample data
app-help = Open the manual (new tab)
app-language = Language
app-startup-time = Start { $ms } ms
app-query-time = Query { $ms } ms
app-memory-usage = RAM { $mb } MB
app-status-projects = { $count ->
    [one] { $count } project
   *[other] { $count } projects
}
app-status-types = { $count ->
    [one] { $count } type
   *[other] { $count } types
}
app-status-references = Reference index { $count }
app-action-cancel = Cancel
app-action-open-in-editor = Open in editor
app-action-open-in-explorer = Open in Explorer
app-action-show-in-graph = Show in graph
app-action-copy-name = Copy name
app-resize-width = Change width (drag, or arrow keys)
app-resize-height = Change height (drag, or arrow keys)
table-col-resize = Change width of column { $name } (drag, or arrow keys)
table-col-fit-tip = Home: all columns of this table back to their first widths. Double click or Enter: fit this column to its longest content
table-col-reset-tip = Home or double click: all columns of this table back to their first widths
app-error-title = Something went wrong
app-error-copy = Copy details
app-error-copied = Copied
app-error-retry = Try again
app-error-details = Details to copy
app-load-failed-offline = No connection to CodeSkimr. The app may have stopped or been restarted.
app-load-failed-status = The server answered with status { $status } and no error code.

loading-slow = Still loading. A large project needs a moment, because CodeSkimr builds an overview first.

# Head of every column of buttons in a table.
table-column-actions = Actions

# The column menu of a table (gear in the head): which columns are shown and in which order.
table-columns-button = Columns
table-columns-title = Columns of this table
table-columns-first-fixed = This column always stays visible and first.
table-columns-move = Move column { $name } (arrow up or down, or drag)
table-columns-show-all = Show all
table-columns-hidden = { $count ->
    [one] { $count } column hidden
   *[other] { $count } columns hidden
}
table-columns-saved = Saved for each table
table-empty = No data available
language-filter-label = Language
language-filter-all = All languages
