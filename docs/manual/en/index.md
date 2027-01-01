# CodeSkimr: overview

CodeSkimr reads a code repository once and builds a database from it: which namespaces, types and members exist, who uses them, how big and complex they are and how the parts of the program depend on each other. You browse that database in the browser, ask it from the command line, or let a code agent ask it through MCP.

Everything runs on your machine. The server only listens on `127.0.0.1`; your code is not uploaded anywhere.

## Getting started in five minutes

1. **Add a project.** Press `N`, paste your folder (for instance `D:\Projects\shop`) and choose "Add & scan". The scan runs in the background; a bar shows the progress.
2. **Browse.** Open the Explorer. Type `Submit` into the quick search and press `Enter`: you see the signature, the source and the layer of the symbol.
3. **Check the impact.** Press `U`. The screen shows who calls `Submit` and what a change reaches.
4. **Look at the architecture.** The dependency map shows whether the project keeps to its layers.
5. **Let an agent ask.** Set up [MCP](mcp.md); afterwards your agent asks CodeSkimr before it writes new code.

## Which question, which chapter

| I want to know …                               | Go to                                                                               |
| ---------------------------------------------- | ----------------------------------------------------------------------------------- |
| where something is defined and how it is built | [Explorer](explorer.md)                                                             |
| who uses something and what a change hits      | [Usages](usages.md)                                                                 |
| whether the program keeps to its architecture  | [Dependency map](dependency-map.md), [Rules](rules.md)                              |
| which code is large, complex or changed often  | [Statistics](statistics.md)                                                         |
| what a commit or a new scan changed            | [Change](change.md)                                                                 |
| how a single function runs                     | [Explorer: explanation and sequence diagram](explorer.md#explanation-of-a-function) |
| how I give a code agent the same knowledge     | [MCP setup](mcp.md)                                                                 |
| what a code agent should know about my project | [Instructions](instructions.md)                                                     |
| what a message like `SRC-401` means            | [Error codes](errors.md)                                                            |

## The pieces

| Piece                        | What it is for                                                                                                                                              | Chapter                                               |
| ---------------------------- | ----------------------------------------------------------------------------------------------------------------------------------------------------------- | ----------------------------------------------------- |
| Projects and scan            | register a folder or a Git repository and read it                                                                                                           | [Projects and scan](projects-and-scan.md)             |
| Explorer and search          | browse layers, namespaces, types and members; find symbols fast                                                                                             | [Explorer](explorer.md)                               |
| Dependency map               | see the layers of your program and which one uses which                                                                                                     | [Dependency map](dependency-map.md)                   |
| Usages                       | who uses this member, and what breaks if you change it                                                                                                      | [Usages](usages.md)                                   |
| Statistics                   | rankings: the most used symbols, the ones nobody uses, the most complex                                                                                     | [Statistics](statistics.md)                           |
| Background processes         | what runs now, from the browser, the console or an agent; cancel and retry                                                                                  | [Background processes](background-processes.md)       |
| Rules                        | architecture rules in the project file (layers, bans, cycles, public interface), their violations, creating them in the UI, and the check of the code rules | [Rules](rules.md)                                     |
| Architecture drift           | how layer violations, cycles and coupling develop from scan to scan                                                                                         | [Architecture drift](drift.md)                        |
| Change                       | compare two snapshots and see which usages a difference hits, with a checklist of the places not touched                                                    | [Change](change.md)                                   |
| Work in progress             | the branches that agents work on: changes, checking, objections, plan approval                                                                              | [Work in progress](work-in-progress.md)               |
| Notes, tasks, critical marks | mark symbols as critical, write notes, track tasks, get alerts when a critical symbol changes                                                               | [Notes, tasks and critical marks](annotations.md)     |
| Instructions                 | write down what agents must know about your project, and review proposals of agents                                                                         |
| Design patterns              | learn the common patterns step by step, with diagram, code and a try-out                                                                                    | [Design patterns](patterns.md)                        |
| Language indexers (level 2)  | make usages exact by letting the language's own tool check them; off by default                                                                             | [Language indexers](indexers.md)                      |
| MCP server                   | give code agents the same knowledge                                                                                                                         | [MCP setup](mcp.md)                                   |
| Editors                      | connect VS Code and Visual Studio with a short code and manage their keys                                                                                   | [Connecting editors](editors.md)                      |
| Pull request comment         | the impact of a change in every pull request                                                                                                                | [PR comment](pr-comment.md)                           |
| Sources and credentials      | scan private Git repositories without putting secrets anywhere                                                                                              | [Sources and credentials](sources-and-credentials.md) |
| Connect GitHub               | connect a private GitHub repository with an OAuth app, no password                                                                                          | [Connect GitHub](github-connection.md)                |
| HTML export                  | one self-contained file of a project for people without CodeSkimr                                                                                           | [HTML export](export.md)                              |
| Third-party software         | the libraries inside the program with their versions and licence texts                                                                                      | [Third-party software](third-party.md)                |
| Error codes                  | what a code such as `SRC-401` means and what to do                                                                                                          | [Error codes](errors.md)                              |

## Supported languages

Two tiers exist.

- **Full tier:** C#, Java, Kotlin, Python, Rust, TypeScript, TSX, JavaScript, C, C++, PHP and Go (for C and C++ the code in inactive `#if` branches counts too and macros that generate declarations are not seen; for PHP, calls on a variable such as `$order->total()` are matched by name and shown as probable, and dynamic features such as `new $class` are not followed; for Go, a name that starts with a capital letter is public and every other name is visible inside its package only, and calls on a variable such as `cmd.Run()` are matched by name and shown as probable). Types, members, signatures, documentation comments, visibility, metrics and references.
- **Basic tier:** ABAP (from abapGit folders), Dart, R, Ruby and Swift. XAML files have no symbols: the handlers, bindings, set properties, `x:Static` constants and own markup extensions they name count as usages of the C# code (shown as probable), and they are read in every project. Types, namespaces and functions with position and size, lines of code, complexity by decision points, and calls by name. No documentation comments and no visibility.

The tab "Scan" of a project shows the tier of every language it found in a project.

## Going back

Many screens keep their state in the address, so the browser's back button brings a page back as you left it: the tab, filter, search text and sort of Statistics, Conventions and Change, the tab of Bridges, and the sides of a comparison. A click in the left bar starts a page with its default values. After a new scan an old state is dropped.

**Tables.** A table starts with every column as wide as its longest content (long cells are capped), and the narrow columns for icons only as wide as their button. A press on the handle of a column head drags the width; a double-click fits the column to its content again. Columns with buttons carry the head "Actions" in every table.

**Showing, hiding and ordering columns.** The gear stands at the right end of the head of the last shown column (if a column is moved or hidden, the gear moves to the new last column) and opens a menu with one switch per column. What you switch off disappears from the head and the rows; a band above the table says how many columns are missing and brings them back with "Show all". Drag the grip in front of a column to move it (or press the arrow keys up and down while the grip has the focus). The first column, usually the name, always stays first and visible; the column "Actions" can be moved and hidden like any other. The browser remembers what is shown and in which order, for each table on its own.

## Language of the program

The UI and the messages come in German and English. The browser UI has a switch `EN | DE` in the footer and a language field in the settings. The command line follows `CODESKIMR_LANG`, then `LC_ALL`, `LC_MESSAGES` and `LANG`: a value that starts with `de` gives German, everything else English. On Windows, where `LANG` is usually not set, use `CODESKIMR_LANG=de`.

## Look of the UI

The settings have six tabs: Appearance, Analysis, Access, Parameters, Info and Diagnosis.

**Tab "Parameters".** The search field in a row of its own below the tabs searches the parameters.

- It looks in the key, the value, the heading of the group and the explanation under each key. Every word you type must hit (so "timeout parse" finds `scan.parse_timeout_ms`).
- The hits are marked in yellow, and a group without a hit disappears.
- "Change" saves a number, a switch or a list that is not security relevant in the app. It counts from the next scan (or from the next start, which the dialog says). "Default" takes a saved value back.
- The dialog explains in a sentence what the parameter does.

**What can be changed.**

- The performance budgets (group "Performance budgets") count from the next start.
- In the group "Level 2", time limit, memory, output, index size, share of mapped uses (`level2.min_mapped`) and number of new symbols count from the next scan, the number of parallel runs from the next start.
- The switch `level2.enabled` and the two pauses stay grey because they protect against foreign code running unasked. The tooltip names the reason.

**Lists.** A list (test folders, test patterns, describing calls) is written one entry per line, like in the file.

- For the folders and the patterns the dialog shows next to it which files of the newest scan of the open project each entry matches, and says so if a glob is no glob.
- Without an open project or a scan the preview is greyed out and tells why.

**Tab "Access".** "Sign in with GitHub or GitLab" signs in with a device code instead of a pasted token.

- The app shows a code and a page, you approve it in the browser, and the token goes straight into the keystore of the system.
- The OAuth app (its client ID, which is public) is created at the provider; for an own server, enter its https address.
- You can close the window while the sign-in waits. It finishes in the background, and the list "Sign-ins" shows the result.

A list in the dialog of the tab "Parameters", here the test patterns, is one entry per line. The right half shows for each entry how many files of the newest scan it matches and names the first five; "no file matches" and "no valid glob" tell you early that an entry does nothing or cannot be saved.

![The dialog of a list with the preview of the files each entry matches](../screenshots/settings-edit/ui-list-dialog-petrol.png)

After saving, the table shows the list in one line with the source "Saved in the app"; "Default" takes it back.

![The table of the parameters with the saved list](../screenshots/settings-edit/ui-list-table-petrol.png)

Three themes exist: Hell, Petrol (default) and Dunkel. Choose one in the settings on the tab **Appearance**; the card shows a live preview. On first start a dark operating system gets Dunkel. Below the language card you can choose a colour for each programming language; the chips of the languages in the explorer tree, in the symbol detail and in the language bar of the projects take it. "Reset" returns a language to the theme colour. The choice is kept in this browser.

Theme and language are kept **by the server** (file `preferences.json` in the data folder, see [Installation](installation.md#where-data-lives)), so every browser that opens the same installation shows the same choice. The browser keeps a copy so that the first screen needs no request; if the server holds a choice it wins over that copy. The file holds no secret.

## The log (tab "Diagnosis")

When something goes wrong, the log tells what the program did. You do not need a console for it: open the settings, tab **Diagnosis**.

- **Level.** Off, Warnings (the default), Info, Debug or Trace. The choice counts at once, without a restart, and also for a console window of the same run. From Debug on, large scans get slower and the file gets big. A level other than the default **goes back to the default after 24 hours** by itself, so a forgotten Trace cannot fill the disk; the tab shows the time that is left. After a restart the default counts again (or `CODESKIMR_LOG`, if you set it).
- **File.** The log is also written to `logs/codeskimr.log` in the data folder (see [Installation](installation.md#where-data-lives)). At 10 MB the file is renamed and a new one starts; five files are kept at most, so the logs take 50 MB at most. Logins, tokens and source text are not in it: they are removed before a line is written.
- **Buttons.** "Copy log" copies the last 2000 lines (for a bug report), "Open folder" opens the folder with the program of your system (only on the machine of the app), "Empty file" empties the file and removes the old ones. Below them you see the last lines.

The level is the same as the environment variable `CODESKIMR_LOG`, while a level chosen in the tab applies to the program itself (libraries stay at Warnings); the tab replaces starting the program from a terminal for that purpose. Note that `CODESKIMR_LOG=trace` also writes the libraries the program uses at Trace into the log file; the removal of logins and tokens works by patterns, so read such a log before you pass it on.
