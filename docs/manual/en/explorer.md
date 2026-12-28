# Explorer and search

The explorer shows the active project ([Projects and scan](projects-and-scan.md)) from its newest snapshot.

## An example: from the name to the impact

You want to know what happens if you change `OrderService.Submit`.

1. Type `Submit` in the quick search (`Ctrl+K`) and press `Enter`. The Explorer jumps to `OrderService.Submit`; the tree on the left shows layer and namespace, the column on the right signature, documentation and lines.
2. In the source column choose **Explanation**: the flow diagram shows the branches. **Sequence** shows whom the method calls.
3. Press `U`: [Usages](usages.md) lists all places that call `Submit`.
4. With **Check a rename** you see what a rename would hit, without changing anything.

The sections below describe each of these steps.

## Tree

![The explorer: tree, details and source](../../screenshots/visual/explorer-petrol.png)

Layer, namespace, type; below a type the groups "Fields etc." and "Methods" and nested types with their members. Types that belong to no layer come last. At the start everything is closed and the overview of the project is shown. Above the tree stands the fixed entry **Overview**, and the path above the selected symbol starts with **Overview** too. Both only clear the selection and show the overview again; open nodes, the filter and the scroll position stay. The entry is highlighted while nothing is selected, and reachable by keyboard like any button (`Tab`, then `Enter` or `Space`).

- A click on the caret only opens or closes. A click on a type that is not selected selects it; a click on the selected type opens or closes it. Groups open and close on their own. Selecting never changes what else is open.
- Every level of the tree is in alphabetical order (case does not matter): namespaces, types and the members in their groups. The layers keep the order of the configuration.
- The filter above the tree keeps the types whose name contains the text, with their layer and namespace opened.
- Keys: `↑` `↓` move, `→` opens (or goes to the first child), `←` closes (or goes to the parent), `Home` and `End` jump, `Enter` and `Space` select or toggle, `Ctrl+←` closes everything, `Ctrl+.` shows the selection.
- At the right edge the tree shows two columns with a head: **Languages** (the short names of the languages) and **Count**. Drag the handle left of a column head (or use the arrow keys) to make the column wider or narrower; a double click restores the default width. The widths are remembered. In a narrow tree the numbers keep their room and the language tags give way first.

The tree is virtual: it stays fast with hundreds of thousands of entries.

## Details

For the selected type: breadcrumb, name with kind and visibility, documentation, ten metric tiles and a table of members (chips All, Properties, Methods, "public only").

The metrics are lines of code, cyclomatic complexity, maintainability index, instability and more. Each one is coloured good, medium or poor against limits from the configuration (group `metrics.*`, see [Parameters](parameters.md)). **The number is always shown next to the colour**; the tooltip of a column names the limits.

Basic-tier languages ([overview](index.md)) have no maintainability index and no documentation, and no visibility except Dart, where a name starting with `_` is private, and Swift. In Swift the keywords `open`, `public`, `package`, `internal`, `fileprivate` and `private` give the visibility (a declaration without keyword is `internal`; the cases of an enum have none). In Swift an `extension` is no entry of its own: its members appear below the type they extend, as `Type.member`. In R a function is a name that is assigned a function (`f <- function(...)`); R6, reference and S4 classes with their methods are found where the code names them in the call, other values are no symbols.

## Source column

The right column shows file, position and code of the selected member (or of the type).

- The code is read from the project folder **as it is now**, not from the scan. If you edited the file since, lines can be shifted until the next scan. A note above the code says so when the file changed since the last scan; scan the project again then.
- The source text comes from the folder of the project; for a Git project from the copy that CodeSkimr keeps in its own data folder, as of the last fetch. If that copy is gone (for example deleted by hand), the column says so until the next scan.
- A file that is gone gives `SRC-201`, a file over 16 MiB `SRC-501`. Paths outside the project folder are refused, also through links.
- A declaration is always shown whole; only a safety cap of 100,000 lines cuts it, with a note.
- When you jump here from a list that shows a line (usages, rules, conventions, syntax errors), the tree on the left opens down to the symbol and marks it. The code shows that line on a coloured band in the middle of the column.

![The explorer after a jump from the hit list: the line of the hit is on a coloured band](../../screenshots/explorer-line/line-band-petrol.png)

Reading source text needs the installation token. The browser has it after `codeskimr open`; nothing for you to do.

## Quick search

![The quick search](../../screenshots/visual/search-petrol.png)

`Ctrl+K` (`Cmd+K` on a Mac) puts the cursor into the search field of the top bar. While you type, types, members and commands of the active project appear right under it; `↑` `↓` choose, `Enter` opens the entry, `Esc` empties the field. The button **Advanced search** (or `Ctrl+Shift+K`) opens the quick search with the same text.

In the quick search:

- Type to find types and members by name (fuzzy; with a dot such as `Money.Of` the owner must match too). A prefix narrows it: `t:` types, `m:` members, `k:` constants, `>` commands (go to a screen, scan the project again). The chips All, Types, Members, Constants and Commands do the same.
- The chip **Explanations** (prefix `e:`) searches the words of the AI explanations that were kept for symbols of the project, in the language of the app. Each hit shows the symbol, whether it is an explanation or a pseudocode, whether it is **Current** or **Outdated** (the code of the symbol changed since the answer was written), and the place of the answer where the words are, marked. `Enter` opens the symbol in the explorer, also when the answer is outdated. The chip is greyed out when you do not have the right to use the AI explanation. Only the words you type are looked for, as words; no operators.
- `↑` `↓` choose, `Enter` opens the hit in the explorer, `Tab` and `Shift+Tab` change the chip, `Ctrl+C` copies the qualified name when no text of the input is selected, `Esc` closes.
- At most 50 hits are shown, best first. A project without a scan gives no hits.

## Explanation of a function

The tab **Explanation** shows the code with line numbers next to a **flow diagram** of how it runs. The diagram shows the structure of the code, branches and loops, not what it means for the business.

![The tab "Explanation" with the flow diagram next to the code](../../screenshots/explain/explain-flow-petrol.png)

### How to open

Select a function, method or constructor in the explorer; the switch for the explanation then appears above the source column.

- For a selected function, method or constructor the source column has a switch **Source | Explanation**.
- For a member that is not a function (field, property, constant, event, enum value, type alias, nested type) **Explanation** can be chosen, but only as the AI explanation; **Sequence** is greyed out. For namespaces and modules **Explanation** can be chosen as the AI explanation of an overview of their children; **Sequence** is greyed out (the tooltip says why).
- The chosen tab stays when you select another method.

### Layout

The diagram has a box for:

- the start and every step,
- every decision, with the `true` and `false` ways, by whether the condition holds as written in the box,
- every loop (an arrow back to its head),
- a `try` with its error way,
- the end.

How it is drawn:

- The diagram is drawn from the syntax tree on your machine, offline and at once. It is available for C#, TypeScript, TSX, JavaScript, Rust and Java.
- The words on the lines (`true`, `false`) stand beside the first vertical stretch of the line.
- The lines run straight and at right angles: vertically out of the box, sideways only in the gap between two rows, and the way back of a loop around the right side.
- Notes appear above the diagram when they apply: the file changed since the last scan, so the lines may not fit the diagram (scan again). The function has more nodes than the setting `explain.flow.max_nodes` allows: then the inner branches are folded into dashed boxes ("3 steps folded") that open on a click. Or the code is longer than the lines shown.
- A language without a flow description has no flow diagram: the entry is greyed out in the dialog "Choose view". If the AI explanation is set up, it opens at once and works from the source of the method; otherwise a note and the source stand there.
- In Kotlin a `for` or `while` whose body has no braces and starts on the next line shows no body in the diagram (the Kotlin grammar reads the body as the next statement); with braces the loop is drawn in full. `forEach`, `repeat` and other calls with a lambda are one step.

### Controls

- The handle between the two columns changes their width; the width is remembered.
- Boxes and lines are linked: a click on a box marks its lines in the code (for a branch, loop, `switch` or `try` the whole block, with a bar on its head), a click on a line marks its box, and with the keyboard `Enter` on a box does the same.
- **Choose view…** opens a dialog for the way the code is explained. The view you choose is remembered in this browser.
- On the console, `codeskimr explain <symbol>` prints the same flow as an outline, one line per node with its kind, its lines and its ways out (`true 3, false 7`); `--json` gives the REST command `symbols.explain`. There is no MCP tool for it.

![The dialog "Choose view"](../../screenshots/explain/explain-choose-petrol.png)

In the dialog "Choose view":

- The flow diagram is the default.
- The **AI explanation** is greyed out until you have set it up in the settings (tab **AI explanation**); the dialog then has the button "Set up AI".
- The limit `explain.flow.max_nodes` can be changed in the dialog "Parameter" (it counts from the next start of the program).

Explanations that agents write:

- If an agent wrote an explanation for the symbol, it stands above the view under its own heading **From the agent (name, day)**, apart from the AI explanation. The name is what the agent reported, so it is no proof of who wrote the text, and nobody reviewed it. The change note and the revision stand under the text. If the code changed after the text was written, a note says that the text may be outdated.
- **Delete** asks once more ("Delete for good") and then removes the text; this cannot be undone. An agent never replaces an explanation you asked the AI for.
- On the overview of the Explorer (no symbol selected) the box **Explanations of agents** has the switch **Agents may write explanations**. It is off by default; while it is off, agents do not see the tool. When it is on, the box shows how many symbols have no text, an outdated one or a current one, and the button **Copy order for agent** copies the instruction to give an agent after a merge to `main` (CodeSkimr cannot start an agent itself).
- The text of an agent is only shown, never carried out as an instruction.

### What you can read

| Question                                | Answer                                                                            |
| --------------------------------------- | --------------------------------------------------------------------------------- |
| How many paths go through the function? | Every decision splits the path; many branches in a row explain a high complexity. |
| What happens on an error?               | The error path of a `try` stands as its own strand.                               |
| Where is work done in a loop?           | The arrow back shows which steps repeat.                                          |
| Where are the early exits?              | An arrow that runs straight to the end is an early return.                        |

### Example

The method `Submit` first shows a decision "order == null" with `true` straight to the end, then a loop over the items with a second decision inside. You read: there is an early exit, a loop, and the check can fail only in the loop. A press on the box of the check marks its lines in the code.

## Sequence diagram

The sequence diagram draws who calls whom: one column per class, one arrow per call, numbered in the order of the source text (not of a run).

![The sequence diagram of a method with a frame and the selected call](../../screenshots/sequence/sequence-petrol.png)

### How to open

For a selected function, method or constructor, the switch next to **Source | Explanation** also offers **Sequence**.

### Layout

- Calls of the called methods follow one step deeper, up to the chosen **Depth** (3 by default, at most 6).
- A call the program is sure about is a solid arrow, followed by a dashed arrow back when the called method has done its work. Calls inside one class and presumed calls have no arrow back.
- A call that could go to several symbols is a dashed arrow with the chip **Presumed**. It is not followed further, and its panel lists the possible targets.
- Calls inside a loop or a branch of the code stand in a frame named **loop**, **if** or **else**. The frames need the right to read source and are left out for a method whose code cannot be read.
- At most 200 calls are drawn; the line over the picture says how many were cut.

### Controls

- **Show** limits the picture to checked calls only.
- **Copy as Mermaid** puts the diagram on the clipboard as text.
- A click on an arrow shows the call in the panel, with a jump to the code. A click on a symbol of the call jumps to it in the explorer.
- **Back** next to **Show** leads back to the symbol you came from, over as many jumps as you made. It is greyed out while there is none.

### What you can read

| Question                        | Answer                                                                                                                        |
| ------------------------------- | ----------------------------------------------------------------------------------------------------------------------------- |
| Who takes part in this method?  | The columns are the classes it touches.                                                                                       |
| In what order does it happen?   | The numbers on the arrows follow the source.                                                                                  |
| How deep does the method reach? | The depth shows how far calls continue; a long staircase to the lower right is a long call chain.                             |
| What is uncertain?              | A dashed arrow with **Presumed** names several possible targets; set **Show** to verified calls to see only the certain part. |
| What repeats or is conditional? | The frames **loop**, **if**, **else**.                                                                                        |

### Example

`OrderService.Submit` calls `Validate` (same class), then `PaymentGateway.Charge`, then `Mailer.Send`. You see that `Charge` has a return arrow and `Send` sits in an **if** frame: a mail goes out only under a condition. Depth 3 additionally shows that `Charge` calls a bank interface.

## AI code review

The AI code review sends the code of a symbol, a module or a namespace to your AI provider and lists what the model finds: errors, risks, hard-to-maintain places. It is an extra, off by default, and shares the setup of the AI explanation. Nothing is stored: the result stays in the memory of the program until you close it.

### How to open

The tab **AI code review** stands next to **Sequence**. It is greyed out until you have set up the AI in the settings (tab **AI explanation**); the tooltip says so. It is offered for every symbol that has code, and for modules and namespaces.

### Layout

- **Start page.** Opening the tab sends nothing. On the left the page lists what is sent (symbol, size, provider, the check for keys before sending) and what is not sent. On the right it shows the instruction to the AI and the exact code, as it will be sent. The dropdown **Focus** (General, Errors and security, Maintainability, Performance) changes the instruction.
- **Module or namespace.** These have no text of their own, so the whole code of their files is sent. The start page then lists the files with a tick each, with their path below the project folder and their lines. Files that look generated are off, and you can tick them. Files that look sensitive (by name, for example `.env` or `*.pem`, or because a secret was found in the text) are left out, with the reason, and cannot be ticked. A file that cannot be read, is too big or lies outside the project folder is left out too. **View text** shows the exact text of one file as it will be sent. A bar shows the size against the limit; above the limit the review does not start, and nothing is cut, so untick files. **Send all code and start review** starts the review at once; under the button a note says to whom the code goes. Every change of the ticks asks for a new preview.
- **Running.** The review runs in the background. You may switch the view; the review also shows in the panel **Background processes**, where you can cancel it. The provider still bills what was already sent.
- **Result.** On the left the code with the marked lines, on the right the findings with severity, title, lines and text. For a module or a namespace a dropdown **File** chooses which file you see, and a finding opens its own file.

### Controls

- **Start review** sends the code you saw on the start page. The code is checked again when you start; if it differs from what the page showed, nothing is sent.
- A click on a finding, or **Show lines**, marks its lines; a click on a line marks the finding that covers it. A finding whose lines or file were not part of the sent code has no link.
- **Create task** makes a task of a finding for the symbol, after you read and may change its text. The task is marked **From AI code review**; only the task is stored, never the code or the result.
- **Copy as text** puts the findings on the clipboard. **Run again** leads back to the start page; the old result stays visible until the new one is there.
- When a review is done, the bell in the top bar has an entry **AI code review finished** with **View**, which jumps to the symbol and the tab. A running review has **Cancel** there. There is no entry while you are looking at the tab of that symbol.

### What you can read

| Question                   | Answer                                                                                                      |
| -------------------------- | ----------------------------------------------------------------------------------------------------------- |
| What leaves my computer?   | The list on the left of the start page and the code on the right, nothing else; for units the ticked files. |
| Which files were not sent? | The files marked left out or generated and not ticked, with the reason.                                     |
| How large is it?           | Lines, characters and an estimate of tokens; the bar shows the share of the limit.                          |
| How serious is a finding?  | The chip **high**, **medium**, **low** or **note**.                                                         |
| Can I trust a finding?     | Every result says that it comes from an AI and may contain mistakes. Check each finding against the code.   |

### Example

You open the namespace `Shop.Domain`. Of 48 files, 47 are ticked and `Orders.Generated.cs` is off. You open **View text** for `Customer.cs`, see nothing secret, and start. Ten minutes later the bell says the review is finished. In the result you choose the finding "Name is never set", it opens `Customer.cs` and marks line 12, and **Create task** puts it on the symbol.

### Limits

- The review is available in the interface only, not on the console and not through MCP.
- A module or namespace with more than 2000 files is refused; nothing is cut. The unit is too large for one review; review a smaller one.
- The size limit is 400,000 characters by default (setting `explain.ai.review_max_chars`); you change it in the configuration file, not in the dialog or in a project.
- The provider may keep the text it receives under its own rules. A review sends more source text than an explanation.

## Compare two symbols

The page **Compare symbols** shows two symbols next to each other: their key figures, their similarity and their code with the differences.

![The page "Compare symbols" with two functions side by side](../../screenshots/symbol-compare/ui-compare-petrol.png)

### How to open

- **Compare** in the header of a symbol compares it with another one. The quick search opens in pick mode ("Compare X with …", symbols of the open project only), and your hit becomes the second side.
- From the convention check you reach the comparison without the search: every finding of duplicated code (`CHK-102`) has the icon button **Compare** next to the pen there (greyed out, with a tooltip, for other findings). It shows the place of the copy on the left and the place of the original on the right.
- On the console, `codeskimr compare-symbols <a> <b>` prints the same.
- If the file of a side changed since the last scan, a note above the figures says so, because the lines may not fit the symbol any more; the console prints the same note.

### Layout

- **Key figures.** A table with lines, complexity, maintainability, coupling and more: one column for each side and the **difference** (right minus left). It sorts and its columns can be dragged like every table.
- **Similarity.** Next to it a card shows the similarity in percent, measured like the duplicate rule of the convention check (a pattern of code that occurs several times counts as often as it occurs; two identical functions stay at 100 %). It is given only for two symbols whose fingerprints are stored.
- **Code.** The bar over the code switches between **Side by side** and **Mark differences**.
- For places from the convention check the sides are places with a file and lines, not symbols, so the title reads `file:line`; there are no key figures and no similarity for places.

![The finding of duplicated code with the button "Compare"](../../screenshots/symbol-compare/ui-compare-from-check-petrol.png)

![The comparison of two places, title with file and line](../../screenshots/symbol-compare/ui-compare-place-petrol.png)

### Controls

**Differences in the code**

- The bar counts the lines that are only left, only right or changed, and has the checkbox **Ignore white space**.
- The buttons **Previous** and **Next** step along the differences (greyed out, with the reason as tooltip, when there are none).
- The divider between the sides is dragged or moved with the arrow keys.
- The strip at the right edge has one button per run of different rows ("Difference 2 of 5"); a click jumps to it.
- A side longer than `compare.max_lines` (2000 by default) is shown without marks.

**Names and sides**

- A name in a head jumps to the explorer.
- **Swap sides**, **Choose another symbol** and **Close** are in the header.
- The sides, **Ignore white space** and the view are in the address of the page: a link or a reload brings the comparison back.
- After a new scan a comparison of symbols is dropped, because the symbols may have changed; a comparison of places stays.

**On the console.** `codeskimr compare-symbols <a> <b>` prints the counts, one line per side with its figures, the similarity and the rows in two columns marked ` `, `-`, `+` or `~`.

- A side is an id, a qualified name or a place `path:first-last`, which is what a finding of the convention check names.
- Comparing a symbol with itself is `CMP-401`, lines that the file does not have are `CMP-402`.
- Reading the code needs the right to read source, which the console has.

### What you can read

| Question                                   | Answer                                                                                                           |
| ------------------------------------------ | ---------------------------------------------------------------------------------------------------------------- |
| Which symbol is the heavier one?           | The column **Difference** of the key figures: a positive value means the right side has more (right minus left). |
| How similar are the two?                   | The card **Similarity** in percent; two identical functions stay at 100 %.                                       |
| Where exactly do they differ?              | **Mark differences** shows rows that are only left, only right or changed; the strip at the edge jumps there.    |
| Is a finding of duplicated code justified? | The comparison of copy and original shows how much is really the same.                                           |

### Example

You compare `OrderService.Submit` with `LegacyOrderService.Submit`. The card names a similarity of 92 %, the difference in complexity is +6 on the right side, and the strip shows 3 differences. A click on "Difference 2 of 5" jumps to the first block where only the right side has an extra check. You know: the two are almost the same function, and the difference lies in that one check.

## Git history in the explorer

If the Git history is switched on for the project and has been read ([Projects and scan](projects-and-scan.md)), the explorer shows when and how often a function was changed. The match of a commit to a symbol is an approximation: it goes by the lines the commit changed. Lines that have moved since can be matched wrongly.

### How to open

Open a type in the explorer. If the history is on, the table of the members has three more columns. Select a member, and the side panel shows the section "Git history" under "Info". If the history is off, the section says so and offers the button "Open settings", which leads to the tab "Git history" of the project.

### Layout

- **Last changed:** when a commit last touched the lines of the member.
- **Changes 12 mo.:** how many commits touched the lines in the last 12 months.
- **Trend:** a small bar picture with the commits of each month, the oldest of the last 12 months at the left.
- **Main author:** who wrote most of the lines of the member, with the share in percent (from `git blame`). The column fills once the blame of the file is computed, a dash stands until then; it sorts by the name.
- **Section "Git history" in the side panel:** the latest changes with commit, subject, author and age, the line "Main author" (who wrote most of the lines that the member has today, with the share in percent), the line "Age in the project" ("since 2025-03": the month of the oldest commit read that touched the lines; "or earlier" when there are more commits than are read) and the line "Commit of the stand" (the commit the main author was computed at, that is the head of the repository). The button "Tickets" opens the list of tickets.

![The member table of the explorer with the columns Last changed, Changes and Trend](../../screenshots/git-history/git-history-columns-petrol.png)

### Controls

- A click on the head of one of the columns sorts the table; the column "Trend" sorts by the most recent activity.
- The columns can be switched on and off with the gear, like all columns.
- In the panel, the button "All commits" opens a screen with every commit the history read for the lines of the symbol (at most 500, newest first): commit, time, author, subject and tickets, sortable like the other tables. Like the short list in the panel it matches over the lines of the commits, so lines that moved since can be matched wrongly.
- The main author comes from `git blame` and is computed when you select a member, not during the scan; the first time for a file it can take a few seconds. Lines that are older than the depth of the history, and lines of bots, count for no person and lower the share. `.mailmap` is respected; the ignore list `.git-blame-ignore-revs` is not yet, so a line that was only reformatted is attributed to the person who reformatted it. If a file is too big or the computing takes too long (more than 10 seconds), the panel says so instead of guessing. An attribution proves nothing: author fields of a repository can be forged.
- The author appears as the tab "Git history" of the project sets it: as a name, initials or a pseudonym. REST, MCP and the console never show names unless the project allows it expressly.
- The screen "Explorer · Tickets to symbols" (the button "Tickets" in the Git history of the panel opens it) names for each number the subject of the oldest commit as its title, how many commits, files, symbols and people belong to it, and when the last commit was. The symbols (those of the newest scan whose lines the commits changed, an approximation over the lines) are counted only for the 50 numbers named last; for the others and without a scan a dash stands there. For people only the number is shown, never a name; if the project shows no authors, a dash stands there. At the end of the list stands the number of commits without a ticket number.
- On the screen "Tickets", the search field narrows the list to the numbers that hold the text; the dropdown "Period" shows only tickets whose last commit is not older than that (1, 3 or 12 months of 30 days); the dropdown "Pattern" shows only the tickets that one pattern found (the two forms `#123` and `KEY-123` of the built-in rule, or the patterns of the project) and appears whenever the list has patterns to choose from. A click on a number leads to the commits with that number. The button "Open 12 in the tracker" appears only if the project has a link template, and opens the address in a new window.
- Under the list, "Symbols of the ticket" names the symbols of the newest scan whose lines the commits of the ticket changed. A click on a symbol opens a panel beside the list with the way back: the tickets of that symbol (a click on a number chooses it in the list), the latest of them with its time, and the newest commits of the symbol that name a ticket. Like the list of symbols it matches over the lines of the commits, so lines that moved since can be matched wrongly.
- Below the commits of a chosen number, the section "Symbols of 12" names the symbols of the newest scan whose lines these commits changed, with kind, file, lines and the number of commits. A type whose member is in the list already is not listed again.

![The section "Git history" in the side panel of the explorer](../../screenshots/git-history/git-history-symbol-petrol.png)

![The screen "All commits" with every commit of the symbol](../../screenshots/git-history/git-history-all-commits-petrol.png)

![The screen "Tickets" with the commits of the chosen number](../../screenshots/git-history/git-history-tickets-petrol.png)

![The screen "Tickets" with the panel of a symbol of ticket 12](../../screenshots/git-history/git-history-ticket-symbols-petrol.png)

### What you can read

| Question                                        | Answer                                                                                |
| ----------------------------------------------- | ------------------------------------------------------------------------------------- |
| Which functions are touched often?              | Sort by **Changes 12 mo.**: the members with the most commits come first.             |
| What was not touched for a long time?           | Sort by **Last changed**: the oldest places come last.                                |
| Is a function becoming calmer or more restless? | The bars in **Trend** show whether the changes lie earlier or in the last months.     |
| Who worked on it last?                          | The section in the side panel names the author and age of the latest commits.         |
| Which ticket does a change belong to?           | The number stands in the subject; the screen "Tickets" counts the commits per number. |

### Example

You sort the members of `Calculator` by "Changes 12 mo.". `Add` comes first with 3 commits, the last one 40 days ago, `Sub` has 2 commits. In the side panel you see the three commits of `Add` with author and age; the oldest is "feat: calculator with Add and Sub #12". The button "Tickets" shows that the number 12 appears in two commits.

### Limits

- Of each file the 500 newest commits are used. For files that change very often the numbers are therefore a little too low.
- The symbols of a number are an approximation over lines: lines that moved since the commit are matched wrongly. At most 200 files and 500 symbols are named.
- The columns appear only when the answer is there; while the history is off or the request fails, the table stays without them.

## Footer

The footer of every screen shows the connection, the number of projects and types, how long the program took to start, its memory, and the language switch `EN | DE`. It only shows measured values.

## Open in editor

The explorer can open a member in your editor through a link. The template is `editor.url_template` (and the allowed link schemes `editor.allowed_schemes`) in the settings or the configuration; the settings screen has a field for it. `E` or `Alt+Enter` opens the selected member in the editor (only for a project that is a folder on your machine). `G` opens the [dependency map](dependency-map.md) with the layer of the selection selected.

## Check a rename

"Check a rename" in the header of a symbol opens a dialog that shows what a new name would hit. It changes nothing. Type the new name and press `Enter`. The dialog shows three things:

- **Places in the code that would change:** declarations and direct usages, each with the line of code it stands on, sure, probable or preliminary, counted by file and layer.
- **Symbols that already have the new name:** with a note if the signature is the same (they clash) or different (it may be an overload).
- **Lines of the project folder that hold the old name as text:** documentation, configuration, strings, `nameof`, comments, which no index can attribute.

Both lists have a column **Symbol** with the name of the method, function or class that holds the place (for a declaration, the symbol itself) and next to it a column **Path** with the full name. A click on the symbol name opens it in the explorer and closes the dialog. For a text line both cells stay empty if no symbol holds the line.

The text lines are ordered by kind: first code that no index explains, then `nameof`, configuration, documentation, strings and comments last. Above each kind a line names the kind and the number of its lines (up to 5,000 lines are counted), so the list stays readable when a common word has many comment hits. If you sort by a column, the lines with the kinds disappear.

Good to know:

- A public symbol is marked: callers outside the project are not seen.
- The text search needs the right to read source and a project that is a folder on your machine.
- "Copy list" and "Copy as JSON" take the answer away; `Esc` closes the dialog.
- CodeSkimr never says whether the code compiles after the rename; the compiler does.
- The same answer comes from the tool `preview_rename` and the command `codeskimr preview-rename`.

### AI explanation

The AI explanation is an extra and off by default. On the tab **AI explanation** of the settings you switch it on and choose in the dropdown **Provider**: **Anthropic Claude** with your API key (it lives in the key store of the system, never in a file, and is never shown again) or a **local model** such as Ollama, whose address must point to this computer (`127.0.0.1`, `::1` or `localhost`). The setting holds for all projects. The field **Wait** (in seconds, group **Limits**) says how long CodeSkimr waits for the answer (60 by default, 5 to 3600); a large local model may need more.

![The tab "AI explanation" of the settings](../../screenshots/explain-ai/settings-petrol.png)

Once it is set up, the view "AI explanation" shows the code next to the explanation.

**What is sent**

- Opening it sends nothing: the view first says how many lines and characters would go to whom.
- Only the button **Send** sends the text of that one symbol and the name of the language. File names, paths, the project name and other files never go along.
- Code that looks like a key or a password, and text over the limit `explain.ai.max_chars`, is not sent.

**Which symbols can be explained**

- The AI explains functions, methods and constructors, and also types (classes, interfaces, records, structs, enums) and declarations without a body (fields, properties, constants, events, enum members, type aliases). Namespaces and modules have no text of their own: the AI explains an overview of their direct children (kind, name, signature without values, first line of the documentation). No code and no file path goes out; children from files with sensitive names are left out, and the preview says how many children are in the overview.
- If you choose a type in the tree, its page shows two tabs: **Overview** (documentation, metrics and the table of members) and **Explanation** (the AI explains the whole type). For namespaces and modules **Explanation** shows the overview of the children.
- If a type is longer than the limit `explain.ai.max_chars`, only an outline goes out: the first line of the type and the first line of each member, without the bodies. The preview says so. A type just below the limit goes out whole, with all its bodies.
- Types and declarations have no flow diagram, no sequence and no pseudocode; these entries are greyed out.

**While the AI works**

- **Simple** and **Precise** choose the level of detail.
- The view counts the seconds, shows the text as the AI writes it and says after how many seconds without data the program gives up. The time before the first word counts too, so a large local model needs a longer wait.
- If you leave the method and come back, the request goes on (and shows in the panel Background processes). The view shows the counter again and, as soon as the answer is there, the answer. The button "Send" waits meanwhile, so the same request is never started twice.

**Output: explanation or pseudocode**

- The dropdown **Output** chooses what the AI writes: an **Explanation** in words or **Pseudocode**, the flow of the method in short lines. A change reads the preview again; nothing is sent until you press **Send**.
- For the pseudocode the AI gets the code with line numbers and says for every line of pseudocode which lines of code it describes. A click on a line of pseudocode marks those lines of code, a click on a line of code marks the matching line of pseudocode.
- If the AI names lines that are not part of the method, that line of pseudocode has no link (greyed out, the tooltip says why). Code outside the method is never marked.

| Question                                | Answer                                                                    |
| --------------------------------------- | ------------------------------------------------------------------------- |
| Where are the line numbers?             | To the left of the code; the same numbers go to the AI.                   |
| Why is a line of pseudocode greyed out? | The AI named lines that are not part of the method.                       |
| Is the pseudocode exact?                | It comes from the AI and may contain mistakes; check it against the code. |

**Kept explanations**

- An explanation that is kept shows at once. **Explain again** asks the AI once more.
- An explanation is kept on this computer for as long as the text of the method, the provider, the model, the level, the language and the output stay the same. Asking again for such a method shows the kept one (chip "Kept explanation, nothing was sent") and sends nothing.
- The settings tab shows how many are kept and has the button **Forget them**.

Every explanation carries the note "AI · may contain mistakes" and should be checked against the code. The AI explanation exists in the interface only, not on the console and not through MCP.

![The view "AI explanation" with the explanation next to the code](../../screenshots/explain-ai/answer-petrol.png)

![The AI explanation of a whole type on the type page](../../screenshots/explain-ai/type-petrol.png)

![The AI explanation of a constant: the tab "Explanation" is on, "Sequence" is greyed out](../../screenshots/explain-ai/declaration-petrol.png)
