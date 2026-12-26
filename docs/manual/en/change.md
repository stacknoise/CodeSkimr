# Change

The screen "Change" compares two snapshots of the open project and shows what the difference hits. It is the screen behind the question "what breaks if I merge this?". The entry in the navigation rail is available as soon as a project is open.

![What a change hits](../../screenshots/change/impact-petrol.png)

## Which snapshots are compared

CodeSkimr keeps the last snapshots of a project (five by default). A snapshot is what a scan with changes stored.

- The selectors "Base (before)" and "Target (after)" offer snapshots only, each one once. If you ticked several snapshots in the list, a timeline replaces the two fields: it shows all chosen snapshots in the order of time (base, in between, target) and their number, A click on a point (except the base) shows only symbols whose target state comes from that snapshot, a second click clears it (not in the tab "Metrics"). In the tab "Comparison" the column "State from" names for each row the snapshot its target state comes from. "Change selection" leads back to the list. A scan that found nothing changed does not add a snapshot and so does not appear here; the individual scans are listed in the tab "Scan" of the project page.
- The screen compares the newest snapshot with the one before it. If nothing changed between them, it says so. Then the newest snapshot is on both sides. If the comparison with the one before is not possible because the older one used different naming rules, the newest stays selected as the target and a hint asks for a suitable base; an error appears only for a pair you picked yourself, and it goes away as soon as you change the pair or the project.
- In the tab "Comparison" you can pick any two kept snapshots: the base is the older one, the target the newer one.
- The project needs at least two snapshots.

The tab "Scan" of the project page lists the latest scans and the kept snapshots. The button "Compare with current" in a row opens this screen with that snapshot as the base and the newest snapshot as the target.

## Impact

The tab "Impact" shows which symbols changed between two snapshots and which places in the code this hits. It is the view for the question what breaks when you take a change over. If you ticked several newer snapshots in the snapshot list, the tab shows the impact of the combined target; the places are read in the older snapshot as before.

### How to open

Open **Change** in the left bar (available as soon as a project is open). The tab "Impact" is the default and compares the newest snapshot with the one before.

### Layout

Five figures stand at the top:

- the changed symbols (new, changed, removed),
- how many of them are public,
- the usages they hit,
- the places not adapted,
- the files that hold them.

The table lists every removed, changed or new symbol with the kind of change, its visibility and the state of its usages: "n open" or "adapted".

Select a row, with the mouse or with the arrow keys, and the panel at the right shows:

- what changed: the old and the new signature, with the syntax colours of the language as in the explorer, a sign in front, tinted red or green,
- the direct usages of the symbol, grouped by file, with how sure the index is ("sure" or "probable").

A usage is "adapted" when the symbol that holds it is itself changed, moved or removed in the same difference, and "not touched" otherwise. **The usages that were not touched are the checklist**: places that use the changed symbol but were not changed. "Only open" shows just those; "All" shows every usage.

**How it is counted**

- If one line uses the symbol several times (for example twice in line 40), it is listed once with the chip "×2" (the tooltip names the columns). The console (`codeskimr change`) and the Markdown text do the same.
- The places are counted, not the lines: "3 places open" can be two lines. The answer of REST and MCP stays a list with every place and its column.
- Places that use a symbol only over a [bridge rule](bridges.md) are counted apart by the view ("+ n via bridge"). They are declared, not found, and neither "sure" nor "probable".

**When there is no checklist.** A symbol whose content changed, a constant that only has another value of the same kind (chip "Value": the text in front of the equals sign is the same and both values are a text, a number, a truth value, a list or an object with the same top-level keys), and a new symbol have no checklist, because their usages cannot break by this change. The screen explains this itself: every chip of the kind of change has a tooltip. For a content-only row the tooltips say why there is no checklist and no number of usages ("—") and why the detail is empty: only a hash of the content is stored, so it is known that the body changed, but not what changed.

Under the table the screen names new layer violations and new layer cycles (dependencies between layers that the target scan has and the base scan did not have) and the critical symbols the difference touches.

### Controls

**Long lists.** The table and the panel at the right use the height down to the bottom of the window and each has a scrollbar of its own; the heading, the figures and the tabs stay in place. The head of the table stays at the top while the rows scroll.

**Sorting and widths.** A press on a column head sorts the list by that column; a second press turns the order round and a third press removes the sort, so the rows follow the order of the answer again.

- Texts sort without regard to case and with digits by value. Numbers start with the largest first. A row without a value stays last.
- The sort works on the rows that pass the filter, and the selected symbol stays selected.
- Every column has a handle on its right edge for its width (arrow keys when it has the focus, `Home` or a double click for the first widths). The widths are kept in the browser.
- Both lists have this.

**Filter.** The row over the table narrows the list:

- a search in the qualified name (anywhere in the name, case does not matter),
- the kind of change (new, changed, removed, moved),
- the kind of symbol (the letter of the badge and the kind, such as `M · method`),
- "Only public" and "Only with open places" (symbols that have places not touched).

"Reset filter" takes all choices back. The count says how many rows pass: "123 of 2,305".

- The filter is applied on the server before the lists are cut to `compare.max_symbols` (a short pause after the last change, so typing does not ask for every letter). A search therefore finds every hit. If even the hits are more than `compare.max_symbols`, the count says "123 of 780 listed (2,305 in all)".
- If the selected symbol is filtered out, the selection moves to the first symbol that is left. If none is left, the list says so and the panel stays empty.
- The filter works with the keyboard: `Tab` reaches the fields and buttons, `Space` or `Enter` press a button, the arrow keys in the table select a row.

The button "Copy as Markdown" at the top right copies the impact as text for a comment on a pull request: the numbers, the symbols to look at first with their reasons, the checklist of the places not touched, new layer violations and cycles. It is the text `codeskimr change --markdown` prints, in the language of the screen. The button says "Copied", or "Not copied" if the browser refuses the clipboard.

### What you can read

| Question                                   | Answer                                                                                                        |
| ------------------------------------------ | ------------------------------------------------------------------------------------------------------------- |
| What breaks if I take this over?           | The figures at the top: changed symbols, how many are public, the usages they hit and the places not adapted. |
| Where do I still have to adjust something? | The usages not touched are the checklist; "Only open" shows only the symbols that have some.                  |
| What changed about the symbol?             | At the right stand the old and the new signature, with red and green backgrounds.                             |
| How certain is a place?                    | Every usage is "certain" or "probable".                                                                       |
| Does the change hit the layers?            | Under the table: new layer violations, new layer cycles and the critical symbols the difference touches.      |

### Example

You added the parameter `priority` to `OrderService.Submit` and scanned again.

1. Open "Change". The figures say: 1 symbol changed, 1 public, 9 usages hit, 6 of them not adjusted.
2. Select the row `OrderService.Submit`. On the right stand the old and the new signature.
3. "Only open" shows the six places that still call `Submit` in its old form. That is your checklist: open them one by one in the Explorer and adjust them.
4. Scan again and compare the new snapshot with the starting one: the number of open places belongs to this comparison and drops with every place you adjust. At 0 you have touched everything CodeSkimr can see. It does not see calls through reflection or from other repositories.

### Limits

- Only direct usages are known. Calls by reflection, in strings or from other repositories are not seen by the comparison; the screen says so.
- If a list was cut at its limit (`compare.max_symbols`, `compare.max_usages` in the configuration), a line says so.

## Comparison

The tab "Comparison" shows which symbols are new, changed, removed or moved between any two snapshots.

![The comparison of two snapshots](../../screenshots/change/compare-petrol.png)

### How to open

In the screen "Change" choose the tab **Comparison** and there the two snapshots.

### Layout

The two selectors choose the snapshots; "Compare" reads the comparison again. The four figures count the new, changed, removed and moved symbols. The list shows each symbol with the reason (signature, visibility, value or content; a changed list of parameters counts as a changed signature; a moved symbol shows its old and new file). A symbol is the same symbol when kind, qualified name and parameter types are equal. What is left over is paired once more: a type or function with the same kind, name and signature that is removed exactly once and new exactly once counts as moved (chip "By name and shape"), together with its members. That is a well-founded guess, not a certainty. A renamed symbol still shows as removed and new.

The first column “Risk” shows the level of attention of each symbol: **High** (at least one hard reason: marked as critical, a layer break or a changed interface with open usages), **Medium** (several soft reasons, for example many callers, a clearly higher complexity, a file that is a hotspot, as in the view Hotspots, or a symbol that no test reaches) or **Routine**. The reasons stand next to it and are also in the tooltip. There is no score. “No test reaches it” comes from the counted reach of the tests in the newest target snapshot; where it was not counted, no symbol gets this reason. The reason “new convention finding” hits a symbol whose function has a finding in the newest target that the baseline does not hold and the base did not have; the step after the scan stores the findings per snapshot. For a snapshot that is older than that or was not checked there is no such reason, and a note under the numbers says so: a missing reason then does not mean that there is no new finding. If the baseline changed between base and target, a finding that the baseline now holds or no longer holds can show up as new. The reason “layer break” hits a changed or new symbol that refers into the other layer over a violation or cycle between two layers that is new (with the layers of the project as they are now). Changes of content or value only stay routine unless a hard reason holds. Three numbers over the list count the levels. “Only high” in the filter row hides everything else, and a click on the column head sorts by level. If the usages of a symbol with a changed interface were not read (for example because the list was cut or filtered), its level may be too low; a note under the numbers says how many symbols that concerns. The thresholds are in the parameters `compare.risk_many_callers` and `compare.risk_soft_for_medium`.

### Controls

The list has the same filter row, with "Only with open places" greyed out and explained by a tooltip (the comparison has no checklist), and the same scrollbar. A name or signature that is wider than the list is cut with an ellipsis; the tooltip shows the full text.

### What you can read

| Question                                | Answer                                                                                              |
| --------------------------------------- | --------------------------------------------------------------------------------------------------- |
| What is new, changed, removed or moved? | The four figures at the top and the list with the reason (signature, visibility, value or content). |
| Where did a symbol go?                  | A moved symbol shows its old and its new file.                                                      |
| Was a symbol renamed?                   | It shows as removed and new, because kind, qualified name and parameter types have to be equal.     |

### Example

You compare the snapshot of a week ago with today's. The figures say: 12 new, 30 changed, 3 removed, 2 moved. In the filter row you choose the kind "removed" and see the three symbols with the reason; one of them turns up again in the list "new" under another name, so it was renamed.

## Metrics

The tab "Metrics" shows which objects got worse and which got better in their metrics between two snapshots.

![What got worse and what got better](../../screenshots/change/metrics-petrol.png)

### How to open

In the screen "Change" choose the tab **Metrics**.

### Layout

The tab "Metrics" answers a second question with the same two snapshots: which objects got worse by their metrics and which got better. It looks at objects that exist in both snapshots (the same key as in the comparison); new and removed objects stay in the tab "Comparison". The four figures count the objects that got worse, the ones that got better, the ones that did not move and the ones that cannot be compared (new and removed). If you ticked several newer snapshots in the snapshot list, the tab uses the combined target: an object counts if any of those snapshots has it, and the newest snapshot wins.

A metric counts as moved only from a threshold, so that a change of one line is not a decline: complexity from 2, maintainability index from 5 points, coupling out from 2, stability from 100 per mille, and lines only when the object grew by 20 or more (settings `compare.metric_*`). A move that crosses the bound of the rating (for example complexity from "ok" to "poor") is marked "past the limit" or "back under the limit" and ranks first. An object can be on both sides, when one of its metrics got worse and another got better.

### Controls

The chips narrow both lists to one metric. The level chooses what is compared: members (lines, complexity, maintainability), types (and coupling out and stability) or modules (coupling and stability). Coupling and stability do not exist for members; their chips are greyed out with a tooltip, and a metric that was chosen is reset to "All" when you change the level.

Each list is a table with the columns Object, File, Metric, From → to and Change, one row per moved metric. It is sorted the way the answer is (the strongest move first) until you press a column head; the sort and the handles for the widths work as in the tab "Impact". The head of a list says how many of the objects are listed ("12 of 12", or "30 of 30 listed (212 in all)" if the answer was cut).

The button "Copy as Markdown" copies the lists as text for a comment on a pull request, for the chosen level and metric. Without an answer it is greyed out and says why. It is the text `codeskimr compare --metrics --markdown` prints.

### What you can read

| Question                       | Answer                                                                         |
| ------------------------------ | ------------------------------------------------------------------------------ |
| What got harder to understand? | The objects that got worse, the strongest movement first.                      |
| What got better?               | The objects that got better, in the second list.                               |
| Was a limit crossed?           | The mark "past the limit" or "back under the limit"; such rows stand first.    |
| How much cannot be compared?   | The fourth figure: new and removed objects, they stay on the tab "Comparison". |

### Example

The method `PriceCalculator.Total` stands in the list of objects that got worse: the complexity went from 8 to 14, with the mark "past the limit". A click on the name opens it in the explorer, and you see which new branch was added.

## Review

The tab "Review" helps a person look through a change step by step. Give a review a name and press "Start review": every symbol that the difference of the picked snapshots changes, adds or removes becomes an item, the ones that need the most attention first (high, then medium, then routine). An item that no longer exists in the newest snapshot shows "gone".

Below the review you choose what should be reviewed: "Everything since release …" (only if the project has a release that is older than the newest snapshot), "Everything since my last review" (the base is the state of your most recently used review) or "My own choice of snapshots" (the snapshots ticked in this view). A review that you give no name gets one from this choice, for example "Since v2.3.0". Only what is new or changed since the base is shown.

- The tick before an item says "I have looked at this". It holds until the symbol changes again: then the item shows "changed again" and has to be ticked once more. A change of the content and a change of the signature are told apart.
- "Later" puts an item off. "Not later" takes it back.
- "Copy as Markdown" puts the review on the clipboard as text: its name, how far it is and the symbols that are still open, the highest level first, each with the reasons for its level. You can paste it into a pull request or a message to the agent.
- The list shows "Open and changed again" at first; the choice above it also offers all items, the ones put off and the checked ones. The search field narrows the list by name.
- The figures above the list show how many items are checked, how many changed again and how many are put off.
- The column "Level" shows how much attention a symbol needs (high, medium or routine; the reasons are in the tooltip), and the figures show how far the review is on each level. The levels are read afresh with the review, so they show the current state of the hotspots and of the open usages.
- "Change scope" in the head of the review opens the same choice as when starting one (since a release, since the last review, own snapshots), without a name. Ticks and notes stay; what the new scope adds comes in open, and items that are not in it any more stay in the list without a level.
- Below the review is the table "My reviews" with all reviews of the project: name (a click shows it), number of items, progress as a bar and state ("open", "completed" or "N changed again"). With "What should be reviewed?" the first choice carries the mark "recommended".
- "Working mode" shows the queue of what is left on the left and one symbol on the right with the reasons for its place ("Why it is here", each marked hard or soft). "Checked, next" (or the key Enter) ticks the symbol and goes on, "Later" puts it off, and the keys J and K walk through the queue. The keys do not act while a button or a field has the focus. Below the reasons is "Code before and after": the code of the symbol as it was at the base and as it is at the newest target, compared line by line (removed with "-", new with "+"). It exists only for Git projects whose scans know their commit and needs the right to read source; otherwise the reason is shown there. "Task for the agent" opens the dialog of a task for the symbol, with the reasons of its place as the description; you can change title and description before you add it, and the task is the way back to the agent. "Overview" goes back to the list.
- A review is read against the newest snapshot, so a rescan updates it without a button. A review belongs to the project; it is deleted with "Delete review". Agents read the same review with the MCP tool `get_review`.
- A person who may only read can see reviews but not start, tick or delete them.

## Names, path and the jump to the explorer

If the two snapshots used different naming rules, the page reports CMP-301. To cure it, start a full scan on the tab "Scan" of the project, which reads the whole project again; then repeat the comparison.

Every list shows only the name of the symbol; what holds it (the namespace or type in front) is in the column "Path" of its own. Both columns can be sorted and resized; the full name is the tooltip. A click on the name opens the symbol in the explorer, also in the usages on the right. Removed symbols are not in the last snapshot any more: their name is greyed out and says why. A separator between the table and the panel ("Impact") and between the two lists ("Metrics") changes the width; the width is remembered.

## Names, path and the jump to the explorer

Every list shows only the name of the symbol; what holds it (the namespace or type in front) is in the column "Path" of its own. Both columns can be sorted and resized; the full name is the tooltip. A click on the name opens the symbol in the explorer, also in the usages on the right. Removed symbols are not in the last snapshot any more: their name is greyed out and says why. A separator between the table and the panel ("Impact") and between the two lists ("Metrics") changes the width; the width is remembered.

## On the command line

The same answer is available outside the UI:

| Command                   | What for                                                                                                                       |
| ------------------------- | ------------------------------------------------------------------------------------------------------------------------------ |
| `codeskimr scans`         | the list of scans                                                                                                              |
| `codeskimr compare`       | the comparison; with `--metrics` for the tab "Metrics", with `--metrics --markdown` as text                                    |
| `codeskimr change`        | the impact; with `--markdown` for a comment on a pull request (the screen has the button "Copy as Markdown" for the same text) |
| MCP tool `impact_of_diff` | the same for agents                                                                                                            |

The filter of the screen is applied on the server before the lists are cut, so a search finds every hit even if the answer lists only the first symbols of a very large difference. The console has the same filter:

```
codeskimr change --match Price --cause removed --public --only-open
```

The screen remembers what you set: the view, the filter, the search text, the sort and the chosen snapshots are part of the address, and the selected row and the scroll position are kept for the browser's Back button, so a jump into the explorer and back finds the list as you left it. After a new scan the selected row and the scroll position are not restored (the rows may be gone); the filter stays.

## Keys

| Key                                 | Action                                                    |
| ----------------------------------- | --------------------------------------------------------- |
| `←` `→` on a tab                    | the previous or next tab                                  |
| `↑` `↓`, `Home`, `End` in the table | select the previous or next symbol, the first or the last |
