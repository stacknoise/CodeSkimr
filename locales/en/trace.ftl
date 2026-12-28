# The screen "Stack trace": a pasted .NET or Java stack trace shows its way through the code
# (ADR 0311, mocks 154 to 156).

nav-trace = Stack trace
trace-title = Paste a stack trace
trace-subtitle = Shows the way of an error through the code. Nothing is built and nothing is run.
trace-no-project = Choose a project first.
trace-input-label = Stack trace
trace-input-hint = Paste with Ctrl+V: any error message from a log, the console or a test run.
trace-text-label = Text of the stack trace
trace-run = Show the way
trace-clear = Clear
trace-running = Reading the stack trace
trace-privacy = The text stays in this window: it is not stored and not logged.
trace-language-label = Language
trace-language-auto = Recognised from the text
trace-language-csharp = C# (.NET)
trace-language-java = Java
trace-scan-label = Version
trace-scan-newest = Newest scan
trace-scan-option = Scan { $scan }, { $date }
trace-scan-option-tag = Scan { $scan }, { $date } · { $tag }
trace-scan-hint = Line numbers belong to the version that was built. For another version, CodeSkimr shows what differs.
trace-failed = The stack trace could not be read.
trace-cut = The text was longer than the limits, the rest was cut.
trace-result-title = The way of the error
trace-result-sub = { $language } · { $frames } frames, { $found } found in the project
trace-list-head = From the entry (top) to the failure (bottom)
trace-another = Another stack trace
trace-frame-label = Frame { $number }
trace-frame-detail = Frame { $number } of { $total }
trace-status-sure = sure
trace-status-probable = probable
trace-status-choice = choose
trace-status-not-found = not found
trace-status-outside = outside
trace-basis-line = Found by file and line
trace-basis-name = Found by name only; the line is unknown
trace-basis-bridge = A bridge method of the compiler: the method of the same name in the class
trace-line-moved = The line { $line } of the trace does not lie in the symbol: the file has changed since the scan.
trace-line-unknown = Line unknown: the whole symbol is shown.
trace-open-explorer = Open in the explorer
trace-choose-head = Several symbols fit. Choose the one that was meant.
trace-choose-pick = Show this one
trace-not-found-note = The scan has no symbol of this name. It was deleted or renamed, or the version is another one.
trace-outside-note = Code of a framework or a library: it is not part of the scan.
trace-source-unavailable = The code of this symbol cannot be read from the project folder.
trace-source-stale = The file has changed since the scan; the lines may not fit.
trace-source-loading = Reading the code
trace-hint = Arrow keys change the frame.
trace-frames-list = Frames of the stack trace
trace-marked-line = Line of the failure

trace-fact-layer = Layer
trace-fact-callers = Called by
trace-fact-no-callers = no caller in the scan
trace-fact-more-callers = { $count ->
    [one] { " " }and one more place
   *[other] { " " }and { $count } more places
}
trace-fact-tests = Tests
trace-fact-no-tests = no test reaches it
trace-fact-tests-count = { $count ->
    [one] reached by one test
   *[other] reached by { $count } tests
}
trace-fact-changed = Last changed
trace-fact-by = { " " }by { $who }
trace-called-by = used by { $caller }, so probably this one
trace-other-version = Choose another version
trace-view-label = View
trace-view-list = List
trace-view-diagram = Diagram
trace-diagram-label = The way of the error by layer
trace-diagram-layers = Layers: { $layers }
trace-diagram-line = line { $line }
trace-diagram-note = The numbers are the order of the calls, as in the list. Red: where the error comes from in the project. Grey: code outside the project or not in the scan.
trace-column-none = No layer
trace-column-outside = Framework
trace-column-missing = Not in the scan
