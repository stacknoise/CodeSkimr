# Statistics

The statistics rank the symbols of the open project: which are used most, for which no usage was found, which functions are the most complex, the largest and the most coupled. The entry in the navigation rail is available as soon as a project is open.

![The overview of the statistics](../../screenshots/stats-petrol.png)

## Overview

Four numbers (symbols, usages, symbols without a usage, functions above the complexity limit) and four cards with the first five rows of a ranking. A click on a row opens the symbol in the explorer; "Show all" opens the full ranking. The **Language** dropdown above the numbers cuts the numbers and the cards to one language of the project; the count of symbols in the first number then counts only that language.

## The rankings

The rankings order the symbols of the project by one measure: how often they are used, whether they seem unused, and how complex, large and coupled they are.

### How to open

Open **Statistics** in the left bar (available as soon as a project is open). On the overview, "Show all" on a card opens the whole ranking; "Show all" on a card of types opens the ranking cut to types.

### Layout

| Tab            | Shows                                                       | Sorted by                                |
| -------------- | ----------------------------------------------------------- | ---------------------------------------- |
| Most used      | types and functions that others use                         | certain usages (or all, the upper bound) |
| No usage found | symbols for which the scan found no usage                   | assessment, then file and name           |
| Complexity     | functions and methods                                       | cyclomatic complexity                    |
| Size           | types and functions                                         | lines of code                            |
| Coupling       | types and functions that have the value (in practice types) | how many others they depend on (Ce)      |

### Controls

- Filters: kind (all, types, functions; not on the complexity tab, which holds functions only) and language.
- Select a row and the panel at the right shows its numbers.
- `Enter` or a double click opens the symbol in the explorer, `U` shows its usages, the cursor keys move the selection.
- "Include tests" at the top right counts test code as well: it appears in the lists, and calls from test code count as usages. It is off by default, because the test runner calls test functions and nobody else does: they would fill the list of unused symbols.

### What you can read

| Question                               | Answer                                                                                              |
| -------------------------------------- | --------------------------------------------------------------------------------------------------- |
| What must I never break?               | "Most used": the symbols that most things build on.                                                 |
| What can go?                           | "Without usage", then check each entry (see below why "no usage" does not always mean "dead code"). |
| What is hard to understand or to test? | "Complexity": functions with many branches.                                                         |
| Where does the code grow?              | "Size".                                                                                             |
| What depends on too much?              | "Coupling": types that depend on many others and therefore break often.                             |

### Example

`PriceCalculator.Total` stands in "Most used" at place 2 and in "Complexity" at place 3. That is the most dangerous combination: many depend on it, and it is hard to change. Write tests first, then split the function.

## Certain and "up to"

Usages are always two numbers, for example "28 certain, up to 73". Level 1 reads the source text. A usage is certain if the name could be resolved without doubt. The others are probable: they may belong to another symbol with the same name. The second number is therefore an upper bound. With level 2 (see [Language indexers](indexers.md)) the compiler confirms the usages and the two numbers move together.

Only direct usages are counted, and a symbol using itself does not count. Whether a usage counts depends on the symbol it comes from.

Calls from test code count only with "Include tests". Test code is:

- test files,
- folders and modules with the names of the test folders, for example `mod tests` inside a Rust production file,
- functions and classes that the language pack recognises as tests by their attributes or names, for example `#[test]` and `#[cfg(test)]` in Rust, `@Test` in Java and Kotlin, `[Fact]` in C# and classes of `unittest.TestCase` in Python.

A function that only its own tests call is listed under "No usage found" and does not appear under "Most used" without that switch. With it, the calls from tests count too, and helpers of the tests that many tests call count as used.

## "No usage found" does not mean dead code

The scan does not see calls through macros or reflection, entry points that a framework or the operating system calls (`main`, handlers), and users in other projects. Every row therefore has an assessment:

- **very likely unused**: not public, in a language with exact usages. Worth a look first.
- **public**: may be used from outside the project.
- **uncertain**: the usages of this language are an approximation (Python, C#, Kotlin).

Constructors and members that override or implement another member are not listed at all: they are called through their type or through the member they stand in for, which the count of direct usages cannot show. This also holds when the base type is outside the project (`override` in TypeScript), when a member replaces a member of a base class by its name only, and for classes that hold every method of an interface, such as a Python `Protocol`. Methods that a framework calls by name, such as `connectedCallback` and `render` of web components and Lit, are not listed either. Files that end in `.testing.ts` count as test code.

Symbols that only test code uses carry the reason "only tested"; they are not dead, but nothing in production code uses them, and the filter "Only tested" shows them alone. Next to the assessment each row shows its **reason**, for example "private, no usage in its class or file" or "public: users outside the project are possible".

Check before you delete.

### Keeping symbols on purpose (exception list)

The pin button ("Keep on purpose") in a row asks for a reason and writes the symbol into the exception list.

- The symbols of the list stay out of the ranking and are hidden by default.
- The switch "Hide left-out symbols" above the table brings them back as the first rows of the table, marked "left out", with the rule as text.
- Two icon buttons in such a row show the rule (eye) and lift the entry again (arrow).
- The button writes an entry with the qualified name and the reason, followed by the date, so that the list reads like a record.
- A symbol whose name holds `*` or `?` cannot be kept by button (the entry would cover more); write such an entry by hand.

What should stay can also go into the `.codeskimr.toml` of the project directly, so that the whole team sees the same:

```toml
[[unused.ignore]]
paths = ["Data/Migrations/**"]
reason = "called by the migration tool"

[[unused.ignore]]
symbols = ["*.DesignTimeFactory"]
reason = "only for dotnet ef"
```

`paths` are patterns on the file path, `symbols` patterns on the qualified name (`*` stands for any run of characters, `?` for exactly one). If an entry has both lists, both must match. The reason is mandatory. Such symbols are no longer in the number and the list; they show only when "Hide left-out symbols" is cleared, at the top of the table, with the rule to look at. This holds for folder projects; a Git project has no project file.

## Complexity

The charts keep a fixed maximum width and the text "Above the limit" stands left of the limit line. The histogram shows how many functions have each complexity; the bars above the limit (10 by default, `metrics.cyclomatic_medium_max`) are marked. The picture "Hotspots" puts the most complex functions against their usages: a function at the upper right is complex and much used, so a change there is risky. The dot stands at the certain usages, the line reaches up to the upper bound.

## Hotspots

The tab "Hotspots" shows which files change often and are complex at the same time. This is where defects and effort gather.

![The tab Hotspots with the map of the files and the side panel](../../screenshots/hotspots/hotspots-petrol.png)

### How to open

Open **Statistics** and choose the tab "Hotspots".

### Layout

- Every file is a bubble: the further right it stands, the more often it changed in the chosen time span; the higher it stands, the more complex its hardest function is; the larger it is, the more lines it has.
- The red field at the top right holds the hotspots: files that changed in at least a fifth of the scans and whose complexity is above the limit (`metrics.cyclomatic_medium_max`).
- With the source "Scans", "changed" means that the file had other content in a scan than in the scan before. A scan in which nothing changed counts for no file, and a renamed or moved file starts a new history.
- While the project reads its Git history (tab "Git history" of the project), the dropdown **Source** appears and starts with "Git history": then a change is a commit of the last 1, 3, 6 or 12 months, the complexity is the one of the newest scan, and the red field holds files with at least as many commits as months (at least 3) whose complexity is above the limit. Large bulk commits (over 30 files) do not count; bots and formatting-only commits are not filtered yet. The picture of the complexity over the scans belongs to the source "Scans". Without Git history the tab uses the scans, as before.
- Files that did not change in the time span are not listed and not drawn.
- The history of the files is collected with every scan and stays after the old snapshots are deleted.
- The picture appears as soon as at least five scans have recorded it; until then the tab says how many there are.

### Controls

- The time span (the last 10, 30 or 100 scans) and the view ("Map" or "Table") are dropdowns. The **Language** dropdown shows only the files of one programming language of the project. If there are fewer scans than chosen, the text above names the real number ("all 8 scans so far").
- "Table" shows the same files as a sortable list with the changes, the complexity now and at the start of the time span, the lines and the trend ("gets harder", "gets easier", "unchanged").
- The panel at the right shows the numbers of the selected file, its rank, and the complexity over the scans as a chart with axes: one dot per scan (date in the tooltip, value at the dot), filled where the file changed in that scan.
- The name of a file opens its first type in the explorer. A file without a type has its name greyed out, and the tooltip gives the reason.

### What you can read

| Question                                  | Answer                                                                                                               |
| ----------------------------------------- | -------------------------------------------------------------------------------------------------------------------- |
| Where is tidying up worth it first?       | With the bubbles in the red area: they change constantly and are hard to understand, which is where most bugs arise. |
| Where is it quiet?                        | Files at the bottom left rarely change and are simple; they need no attention.                                       |
| What is complex but rarely touched?       | A complex file at the top left rarely changes: it is a risk when you have to touch it, but not a fire.               |
| What changes often but is simple?         | A simple file at the right changes often, for example a configuration; that is usually harmless.                     |
| Is the situation getting better or worse? | The trend in the table.                                                                                              |

### Example

`order_service.rs` sits at the top right, changed in 14 of 30 scans, complexity 31 against a limit of 10, and the trend says "getting harder". It is the best candidate to split its hardest function into smaller ones before the next task touches it again.

## Change coupling

The tab "Change coupling" shows which files change in the same scans, even though no code connects them. Such hidden dependencies are where a change in one place is forgotten in the other.

### How to open

Open **Statistics** and choose the tab "Change coupling".

### Layout

- Every row is a pair of files. "Shared scans" counts the scans in which both files had other content than in the scan before. "Coupling" is the share of the scans of the less changed file in which the other file changed too.
- "Dependency in the code" says whether the files refer to each other. "Hidden" means that no reference connects them in either direction, also none across bridges.
- While the project reads its Git history (tab "Git history" of the project), the dropdown **Source** appears and starts with "Git history": the pairs then come from the commits of the last 3, 6, 12 or 24 months, "Shared commits" counts the commits that changed both files, and the switches for large scans and program updates disappear. This variant also finds pairs with texts, configuration and database scripts. Commits with more than 30 files are left out; bots are not filtered yet. Without Git history, or with the source "Scans", the tab works as described below.
- The source of the variant "Scans" is the history of the files that every scan keeps. It does not read the history of Git. One scan can bundle several commits, so two files that were changed one after the other can look coupled: read the list as a hint, not as proof. The more often a project is scanned, the sharper it gets.
- Scans in which many files changed (from 30) and scans after a program update are left out, because they would couple everything; scans with more than 100 changed files are always left out. A pair needs at least five shared scans.

### Controls

- The time span is the last 30, 100 or 300 scans; the minimum of shared scans is 3, 5, 10 or 20. The **Language** dropdown cuts the pairs to the files of one programming language of the project.
- "Only without a dependency in the code" keeps the hidden pairs. Two more switches turn the skipping of large scans and of scans after an update on or off.
- The columns can be sorted. The name of a file opens its first type in the explorer.
- The panel at the right shows the numbers of the selected pair and its latest shared scans with the number of files that changed in them.

### What you can read

| Question                                            | Answer                                                                                                                           |
| --------------------------------------------------- | -------------------------------------------------------------------------------------------------------------------------------- |
| Which files are connected without the code?         | The pairs marked "hidden" with a high coupling: they were changed together in most scans.                                        |
| Which pairs are expected?                           | Pairs marked "dependency": the files refer to each other, so changing together is natural.                                       |
| Is the list reliable?                               | The more shared scans and the more scans in total, the more reliable; the card "Resolution" reminds you that it counts per scan. |
| Why is a pair missing that I know belongs together? | It may have fewer shared scans than the minimum, or the scans in which it changed were left out as large scans.                  |

### Example

`OrderService.cs` and `InvoiceTemplate.cs` changed together in 37 of the 43 scans in which the template changed, and no code connects them. When you change the order, check the invoice template as well.

## Knowledge distribution

The tab "Knowledge distribution" shows for each module who wrote the lines that are in the code today. It answers where knowledge sits with one person only (the "bus factor") and needs the Git history of the project to be switched on (tab "Git history" of the project) and a scan.

### How to open

Open **Statistics** and choose the tab "Knowledge distribution". The first time it is empty: press **Read knowledge distribution**. The reading runs as a background process (see "Background processes"), blames the files of the newest scan one after the other and can take minutes for a large project. It reads at most 3000 files and at most 30 minutes; if it stops there the result is marked "incomplete" with the number of files that were not read. Stopping or a failure leaves the last result as it was. **Read again** replaces it.

### Layout

- A notice says that the data is personal: names appear only in this screen, on this computer. **Change display** leads to the setting of the project. With the display "Off" no person is named at all, but the bus factor and the share of lines without a person stay.
- Every row is a module (a namespace; files without one are grouped by their first folder as `(files)/<folder>`). "Lines" are the lines of the files that were read. The bar shows the share of the lines of each person, then the others, then the lines of nobody (older than the depth of the history, or bots).
- "Main author" is the person with the most lines in the module and the share. A module under 200 lines names no person; at most five persons are named per module, each with at least 5 %.
- "Bus factor" is the fewest persons who together hold more than half of the lines. The hint says "only one person" for 1, "tight" for 2 and "history too short" if nobody holds half of the lines.
- The colours stand for the rank in the module (largest, second, third share), never for a person: the screen does not follow a person from module to module, and there is no list of persons and no ranking of persons.
- Outside this screen (exports, MCP, REST, console) a person is a key that is another one in every module, even if the project allows names in exports.
- The notes "incomplete" and "the repository has moved on since" tell you when to read again.

### Controls

- **Read knowledge distribution** and **Read again** start the reading; while it runs the button is grey. You can stop it in the list of background processes.
- **Change display** and **Open settings** lead to the tab "Git history" of the project, where the display and the depth of the history are set.
- The column widths can be dragged.

### What you can read

| Question                                   | Answer                                                                                        |
| ------------------------------------------ | --------------------------------------------------------------------------------------------- |
| Where does one person hold most of a part? | Modules with the hint "only one person" and a bus factor of 1.                                |
| Is a good spread real?                     | Check the lines: a small module or a short history says little; the hint "history too short". |
| Why is no person named?                    | The display is "Off", the module has fewer than 200 lines, or nobody has 5 %.                 |

### Example

In the module `Shop.Pricing` one person holds 88 % of the lines: bus factor 1, hint "only one person". Plan a second person there before the first one is gone.

### Limits

The share is the share of lines that `git blame` assigns to a person today. The ignore list `.git-blame-ignore-revs` and bots are not filtered yet; files whose blame reaches a limit (too big, too slow) are not counted and appear as "files not read". Time and depth of the history are the settings of the project.

## Code map

The tab "Code map" shows the whole project at a glance. Every file is an area.

![The code map of the files by lines and complexity](../../screenshots/code-map/code-map-petrol.png)

### How to open

Open **Statistics** and choose the tab "Code map".

### Layout

- The map opens on the overview: one area for every folder (the first two folders of the path; a file in no folder stands in the group "."), with its name, its lines and its number of files as far as they fit. Its colour is the complexity of its files, averaged by lines.
- A click on a folder shows what is inside: the subfolders as frames with their files. A heading that does not fit is cut, a frame too small for a heading has none; its tooltip names it.
- Small files are bundled per folder into one hatched area with the label "+ n"; it keeps their lines and the highest complexity among them. A click on the area (or Enter on the keyboard) shows the bundled files one by one; the path above the map gets a step of its own for it, and a click on the previous step or Esc goes back.
- The size of an area is the number of lines of the file.
- The colour is the highest cyclomatic complexity of its functions and methods, in six steps relative to the limit (`metrics.cyclomatic_medium_max`): the darker the area, the harder the file. The legend above the picture names the steps.
- Large areas show the name of the file, the tooltip of every area names the file with its lines and complexity.
- Test files count as well.

### Controls

- Open a folder with a click on its area or its heading, or with Tab and `Enter`. Above the map the way there is a breadcrumb ("All folders › src/api"), every step but the last is a link, `Esc` goes one folder back, and the dropdown "Folder" jumps to any folder.
- Select a file with a click, or with Tab and `Enter`.
- The panel at the right shows the file, the lines, the complexity against the limit and the folder group; the button opens the first type of the file in the explorer.
- The colour "Violations" is greyed out; it follows in a later version.

### What you can read

| Question                                  | Answer                                                                                                                                       |
| ----------------------------------------- | -------------------------------------------------------------------------------------------------------------------------------------------- |
| Where is the weight of the project?       | Large areas are large files; the groups show which folders carry most of the code.                                                           |
| Where does the complexity sit?            | Dark areas are files with a hard function. A large dark area is a candidate for splitting, a small dark area is usually one tricky function. |
| Is the complexity spread or concentrated? | A folder with many light areas and one dark one says: an outlier, not a pattern.                                                             |

### Example

In the folder `src/billing` a dark area stands out that is twice as large as its neighbours. A press names `invoice.rs` with 1,800 lines and complexity 27; the button opens the file in the explorer, and you see which function causes the colour.

### Limits

Only the 2000 largest files are drawn; a note gives the lines of the rest.
