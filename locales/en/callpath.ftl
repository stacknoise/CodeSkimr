# The page "Path" and its actions in the explorer: the shortest call path between two symbols (ADR 0217, mock 88).

nav-path = Path
callpath-aria = Shortest call path between two symbols
callpath-from = From
callpath-to = To
callpath-none = not chosen
callpath-pick-from = Choose the symbol the path starts at
callpath-pick-to = Choose the symbol the path ends at
callpath-count = Paths
callpath-tests = Count test code
callpath-shown = Show
callpath-shown-flow = Flow diagram
callpath-flow-no-layer = without layer
callpath-flow-aria = Flow diagram of the chosen path
callpath-shown-list = Steps
callpath-shown-sequence = Sequence diagram
callpath-level2 = Check with level 2
callpath-level2-off = Level 2 is not available for this project, or every step is already checked.
callpath-hint = Choose a start and a target symbol. In the explorer, "From object" and "To object" fill one end.
callpath-loading = The path is being searched …
callpath-failed = The path could not be searched.
callpath-count-line = { $count ->
    [one] 1 path
   *[other] { $count } paths
  }, searched { $depth } steps deep. The shortest comes first.
callpath-none-found = No path within { $depth } steps. That does not mean there is none: calls the scan cannot see, such as calls through reflection or from outside the project, are not in the index.
callpath-cut = The search stopped at its limit, so a shorter or another path may exist.
callpath-steps-show = Show the steps of this path
callpath-steps-hide = Hide the steps of this path
callpath-route = Path { $number }
callpath-length = { $count ->
    [one] 1 step
   *[other] { $count } steps
  }
callpath-presumed-count = { $count ->
    [one] 1 step is presumed
   *[other] { $count } steps are presumed
  }
callpath-col-call = Call
callpath-col-place = Place
callpath-col-check = Check
callpath-checked-tip = The reference is certain, or level 2 produced it.
callpath-presumed-tip = The resolver is not sure which symbol is called. A path is as certain as its weakest step.
callpath-alternatives = Other symbols this place may call:
callpath-action-from = From object
callpath-action-from-tip = Fills the start of a call path with this symbol and opens the page "Path".
callpath-action-to = To object
callpath-action-to-tip = Fills the target of a call path with this symbol and opens the page "Path".
callpath-swap-tip = Swaps the start and the target of the path.
callpath-reach-from-title = Symbols this one can reach
callpath-reach-to-title = Symbols that can reach this one
callpath-reach-empty = No call path leads from here to another symbol within { $depth } steps. Choose the other end by hand with the button of that end.
callpath-reach-empty-to = No call path leads to this symbol from another one within { $depth } steps. Choose the other end by hand with the button of that end.
callpath-reach-failed = The symbols that make a path possible could not be read. The button of the end searches all symbols.
callpath-reach-steps = { $count ->
    [one] 1 step
   *[other] { $count } steps
}
callpath-reach-cut = The list is cut; the button of the end narrows it by name.
callpath-reverse = A path exists in the other direction.
callpath-reverse-swap = Swap start and target
callpath-reverse-swap-tip = Swaps the two ends and shows that path.
callpath-action = Path
callpath-action-tip = Sets this symbol as the start or the target of a call path.
callpath-col-kind = Use
callpath-kind-call = Call
callpath-kind-read = Read
callpath-kind-write = Write
callpath-kind-type-use = Type use
callpath-flow-hint = Press an arrow or a box to see where the call stands and how sure it is.
callpath-reach-detail = { $kind } in { $path }
callpath-reach-take-to = Take as target
callpath-reach-take-from = Take as start
callpath-clear-from = Empties the start of the path
callpath-clear-to = Empties the target of the path
