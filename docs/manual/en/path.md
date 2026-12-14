# Path

The page **Path** answers one question: how does the code get from one symbol to another? It follows the references the scan found, so it needs a scanned project.

## The screen "Path"

The path shows the shortest chain from one symbol to another: how does the code get from here to there? It follows the references the scan found, step by step: calls, reads and writes of fields and the use of types. It says for every step how it is used and how sure it is.

![The path from `Basket.Total` to `Pricing.Price` with its step](../../screenshots/call-path/call-path-petrol.png)

### How to open

- In the Explorer, open a function or method and open the dropdown **Path** and choose **From object** or **To object**. The entry fills one end, empties the other end and opens this page. The cross next to an end empties it again. The view then lists the symbols that fit the other end; each row folds open with its arrow like the snapshots and shows the button **Take as target** (or **Take as start**); nothing disappears until you take one.
- Or open **Path** in the left bar, directly under **Dependencies**, and choose both ends there.

### Controls

- **From** and **To** name the two symbols, shortened to the name of the symbol; the whole path is the tooltip. The magnifier button next to each end opens the search; the arrows button exchanges the ends.
- While only one end is set, the view lists the symbols that can be reached from it, or that reach it, nearest first with the number of steps. The search then offers only these symbols; the search field narrows them by name. If both ends would be the same symbol, the other end is emptied.
- If there is no path in the chosen direction but one the other way round, the view says so and offers **Swap start and target**.
- **Depth** limits how many steps the search goes (up to 12), **Paths** how many paths it lists (up to 5). The shortest path comes first.
- **Count test code** lets references from tests count as steps; by default they do not.
- **Show** switches between the flow diagram (the default), the steps as a table and the sequence diagram of the chosen path. The flow diagram draws the layers as lanes, each symbol of the path as a box with the chip **Checked** or **Presumed** and each step as an arrow that names how it is used (call, read, write, use of a type); a presumed step is dashed and shows the other symbols it may reach faintly under its target. A press on an arrow or a box shows the step below the diagram. The sequence diagram draws the steps of the path, a read, a write or the use of a type like a call; a presumed step is dashed.
- A path row folds like a scan in the list of snapshots: the arrow on the left opens or shuts its steps. A step shows only the name of each symbol (the whole path is the tooltip); a press on a name opens the symbol in the Explorer.
- The ends and the limits are in the address of the page, so a link or the way back finds the page as it was.
- **Check with level 2** is greyed out when level 2 is not available for the project or every step is already checked; the tooltip says which.

| Where        | How                                                                                               |
| ------------ | ------------------------------------------------------------------------------------------------- |
| Command line | `codeskimr path --from <symbol> --to <symbol>`; `--depth`, `--paths`, `--include-tests`, `--json` |
| Agents (MCP) | `find_path` with `from`, `to`, `depth`, `paths` and `include_tests`                               |

### What you can read

| Question                                   | Answer                                                                                                                                                                                |
| ------------------------------------------ | ------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------- |
| Does the code get from A to B?             | A path row says yes. It lists the steps in order with their file and line and says in the column **Use** whether a step is a call, a read, a write or the use of a type.              |
| How sure is the path?                      | A step is **Checked** when the reference is certain or level 2 produced it, and **Presumed** when the scan is not sure which symbol is called. A path is as sure as its weakest step. |
| Which symbols could a presumed step reach? | The step lists the other symbols the place may call. One of them may be the real one.                                                                                                 |
| Which layers does the path cross?          | The row names the layers in the order the path passes them.                                                                                                                           |
| What does "no path" mean?                  | Only that the scan found no chain within the depth. Calls through reflection, from outside the project or by name strings are not in the index, so a path may exist anyway.           |
| What does the note about the limit mean?   | The search stopped at its limit. A shorter or another path may exist; raise the depth or narrow the question.                                                                         |

### Example

You want to know whether the web controller reaches the database. You press **From object** at `Shop.OrderController.Place` and choose `Shop.OrderTable.Insert` as the target. The view lists one path of three steps through `Shop.OrderService.Place`, marked **Presumed** because the second step could also call another store. A press on the name of that step lists the alternatives; you open the real one in the Explorer.

### Limits

- Only the active project is searched, not several at once.
- The path follows references, not a run of the program: it shows that a call is possible, not that it happens.
