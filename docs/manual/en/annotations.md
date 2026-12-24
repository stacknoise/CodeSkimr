# Notes, tasks and critical marks

You can put three kinds of **annotations** on a symbol (a type or a member). They are stored on your computer, next to the project, and they survive a scan: if the symbol is still there, its annotations stay with it.

| Kind              | Use it to                                                                                             |
| ----------------- | ----------------------------------------------------------------------------------------------------- |
| **Critical mark** | say "this symbol is system critical"; a change to it raises an alert after the next scan              |
| **Note**          | write a remark in plain text                                                                          |
| **Task**          | track work on a symbol: title, optional text, status (open, in progress, done), due date and assignee |

Notes are stored as plain text. Do not write passwords or keys into them.

In short: annotations let you note what matters about the code, and CodeSkimr tells you when it changes.

## In the explorer

In the explorer you mark, comment and plan at the selected symbol: mark it critical, write notes, add tasks.

![The side panel with the notes and tasks of a symbol](../../screenshots/visual/annotations-petrol.png)

### How to open

Select a type or a member in the explorer. The side panel has the tabs **Info**, **Critical**, **Notes**, **Tasks** and **Instructions** (arrow keys switch between them).

### Layout

- Critical symbols have a stripe and the label "Critical" in the member table, a shield in the tree (a folded group shows how many critical symbols it holds), and a shield and label in the details. Critical is never shown by colour alone.
- The switch "Show annotations" puts the texts of notes and tasks under the rows.
- The [dependency map](dependency-map.md) has the switches "Highlight critical" and "only critical and their neighbours".

### Controls

Three keys act on the selection and are also entries of the quick search (`Ctrl+K`):

- `K` marks the selection as critical or takes the mark off (with an optional reason).
- `N` adds a note.
- `T` adds a task.

### What you can read

| Question                                            | Answer                                                                                                |
| --------------------------------------------------- | ----------------------------------------------------------------------------------------------------- |
| Which symbols are critical?                         | A stripe and the label "Critical" in the member table, a shield in the tree and in the details.       |
| How many critical symbols lie under a folded group? | The number at the group in the tree.                                                                  |
| What is written about a symbol?                     | The tabs **Notes** and **Tasks** of the side panel; "Show annotations" puts the texts under the rows. |
| Which tasks did an AI write?                        | The chip "From AI code review" at the task; its words are shown as plain text and nobody confirmed them. |

### Example

The method `PriceCalculator.Total` computes the invoice sum. You select it in the explorer and mark it critical with `K`, reason "invoice sum, tax logic". In the member table it now carries a stripe and the label "Critical". With `T` you create the task "Check rounding".

## Alerts

After a scan, CodeSkimr compares every critical symbol with its last confirmed state and reports what changed.

![The drawer with the alerts](../../screenshots/visual/alerts-petrol.png)

### How to open

The bell in the top bar shows how many alerts are open; a click opens the drawer with the alerts.

### Layout

Three kinds exist:

- **Changed:** the content, the signature, the complexity or the lines of code changed.
- **Removed:** the symbol no longer exists; the alert says how many places still refer to it.
- **Orphaned:** the target was not found; the alert names the closest symbol.

The drawer has the tabs Open, Changed, Removed (orphaned targets are listed here) and Dismissed.

### Controls

- The title of an alert is the symbol name, the path stands greyed below it. A click on the symbol name jumps to the symbol in the explorer.
- The cross dismisses one alert, "Dismiss all open alerts" dismisses all of a tab after one question.
- For an orphaned alert, "Reassign" moves the annotation to the closest symbol, "Remove mark" drops the mark.
- Under "Open", every proposal of an agent for an instruction that still waits for your decision has a line of its own with the title (as plain text, shortened), never with the text of the proposal. "Review" opens the page "Instructions" with exactly that proposal. The bell counts these lines, too; they update by themselves every few seconds and disappear after you approve or reject.
- If proposals wait in another project, there is a line under "Open" with the name of the project and the number (never a title or a text). "Open" switches to that project, on its proposals. The bell counts them, too.
- When you approve or reject such a proposal, it appears in the tab "Dismissed" with the result and the time. This list is kept in this browser (the last 50 for each project), not on the server.
- Above the tabs, the drawer has a section **AI code review** as soon as an AI code review of a symbol runs, finished, failed or was cancelled. A running review has "Cancel". A finished one says how many findings it has and has "View": it jumps to the symbol and opens its result. A failed one shows its code with "Copy details". A cross closes an ended entry. The bell counts these entries, too. These entries are gone when you close the program, like the result itself. A review that finishes while you look at the tab of its symbol has no entry.
- `Esc` closes the drawer.

### What you can read

| Question                               | Answer                                                      |
| -------------------------------------- | ----------------------------------------------------------- |
| How many alerts are open?              | The number at the bell.                                     |
| What happened to a critical symbol?    | The kind of alert: changed, removed or orphaned.            |
| Who still depends on a removed symbol? | The alert "Removed" says how many places still refer to it. |
| Where did a symbol go?                 | The alert "Orphaned" names the closest symbol.              |

### Example

Two weeks later a colleague changes the rounding in `PriceCalculator.Total`, and you scan again. The bell shows an alert "Changed". A click jumps to the method, and you see what changed.

## The board

The board shows all tasks of the project, one column per status.

![The board of the tasks](../../screenshots/visual/board-petrol.png)

### How to open

Open the screen **Annotations**.

### Layout

- One column per status; a second view lists the notes, a third the symbols marked as critical, with their reason.
- The filters are "Mine", "Only critical" and "Due".
- "Mine" shows the tasks assigned to your name, the name of the user of the computer, which is also the author of what you write.

### Controls

- A task changes its column with the status list of its card.
- The filters narrow the cards.
- A card shows only the name of the symbol; the whole path is in the tooltip. A click on the name shows the symbol in the explorer.
- Below the name is the text of the task or note, always in full.
- The trash icon in the top right corner of the card deletes it, after one more question.

### What you can read

| Question                              | Answer                      |
| ------------------------------------- | --------------------------- |
| What is open?                         | The column "open".          |
| What is assigned to me?               | The filter "Mine".          |
| What is due?                          | The filter "Due".           |
| Which tasks concern critical symbols? | The filter "Only critical". |
| Which symbols are marked as critical? | The view "Critical".        |

### Example

You find the task "Check rounding" from the explorer on the board in the column "open". With the filter "Mine" you see only those assigned to you.

## On the command line

All commands take the project as its id or as the folder or Git address it was scanned from. `--json` prints the answer as JSON; without it you get one line per row. Lists are paged: `--limit` and `--offset`, and the text says how to continue.

```
codeskimr annotations list <project> [--kind critical|note|task] [--status open|in_progress|done] [--symbol <name> --symbol-kind <kind> [--param <type>]...] [--limit N] [--offset N] [--json]
codeskimr annotations add <project> --kind critical|note|task --symbol <name> --symbol-kind <kind> [--param <type>]... [--title <title>] [--text <text>] [--status <status>] [--due <seconds>] [--assignee <name>] [--json]
codeskimr annotations update <project> <id> [--symbol <name> --symbol-kind <kind>] [--title ...] [--text ...] [--status ...] [--due ...] [--assignee ...] [--clear-text] [--clear-due] [--clear-assignee] [--json]
codeskimr annotations remove <project> <id> [--json]
codeskimr alerts list <project> [--state open|dismissed] [--kind changed|removed|orphaned]... [--limit N] [--offset N] [--json]
codeskimr alerts dismiss <project> <id> [--json]
codeskimr alerts dismiss-all <project> [--kind changed|removed|orphaned]... --yes [--json]
```

- `--symbol` is the qualified name, `--symbol-kind` its kind (`class`, `method`, `namespace` and so on). For overloads repeat `--param` once per parameter type.
- `--title` belongs to tasks. `--due` is a point in time in seconds since the Unix epoch.
- `alerts list` shows the open alerts unless you ask for `--state dismissed`. `alerts dismiss-all` does nothing without `--yes`.
- Exit code `0`, or `1` with the error code on standard error ([Error codes](errors.md)).

Example:

```
codeskimr annotations add . --kind task --symbol Shop.Orders.OrderService.Place --symbol-kind method --title "Check rounding" --assignee anna
codeskimr alerts list . --kind changed
```

## For code agents

The MCP tools `list_annotations` and `get_alerts` read the same data ([MCP setup](mcp.md)). Agents can read annotations and alerts but not change or dismiss them.

## When a project is removed

Removing a project deletes its annotations and alerts too ([Projects and scan](projects-and-scan.md)). The [HTML export](export.md) does not contain them.
