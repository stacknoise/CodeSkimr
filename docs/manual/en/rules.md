# Rules

The screen **Rules** (left bar) checks the architecture rules of your project file `.codeskimr.toml` against the last snapshot and lists their violations. The layers have a screen of their own, **Layers**, in the left bar (the editor of the layers, see [Projects and scan](projects-and-scan.md)).

## What a rule is

| Rule             | Meaning                                             | In the file                                             |
| ---------------- | --------------------------------------------------- | ------------------------------------------------------- |
| Layers           | a layer may use only the layers in its `may_use`    | `[[layers]]` with `may_use`                             |
| No cycles        | modules must not depend on each other in a ring     | `[rules]` `cycles = "deny"`                             |
| Ban              | module A must not use module B                      | `[[rules.forbid]]` with `from`, `to`, optional `reason` |
| Public interface | the inside of a module may be used from inside only | `[[rules.public_api]]` with `module`, `internal`        |

A violation is a symbol that reaches a symbol it must not reach, with every place.

- The field **Language** above the buttons shows only violations that have at least one place in a file of the chosen language. The numbers at the top follow the choice; the resolved baseline entries stay as they are.
- Both names are links that show the symbol in the explorer; for a ring every module of the ring is such a link, and the link **Show in the graph** comes with it. A name that the last snapshot does not know is off, with the hint to scan again.
- The arrow at the left of a violation opens an explanation below it: why it is a violation (for a layer rule, which layer each side belongs to and what the layer may use) and every place of the reference. In the console, `codeskimr rules --explain` lists every place.
- **Update baseline** writes all current violations as known into the baseline (`.codeskimr-baseline.toml`). The CI (`codeskimr rules`) then fails only for new ones. The card at the top shows how many violations the baseline knows, and every known violation carries the mark “known”.
- **View entries** opens the dialog of the baseline with the tab “Rules” preselected (the same dialog as on the screen “Conventions”, see below). The button is off while the baseline has no entries and for a Git project.

## An example: introducing a rule

The team has decided that the UI must never access the data layer directly.

1. Choose **Add rule**, then **Ban**. Enter `Shop.Web` as the from module and `Shop.Data` as the to module, and "Access only through the services" as the reason.
2. Below the form you see how many violations the last snapshot finds, for instance "5 violations, 0 of them recorded". You know what the rule triggers before you save.
3. **Save** writes the rule into `.codeskimr.toml`:

```toml
[[rules.forbid]]
from = "Shop.Web"
to = "Shop.Data"
reason = "Access only through the services"
```

4. The five violations now stand on the screen, each with the places in the code. A press on a name opens the symbol in the Explorer. Fix them step by step, or record them as legacy so that only new violations fail the check in CI.

## What the rules did not check

The rules judge certain references only. A reference whose target the resolver is not sure about is left out, so "0 violations" can also mean "not checked there".

`codeskimr rules` and the tool `check_rules` therefore say how much they looked at: _Checked N references. M more were left out because the resolver is not sure about their target. Pairs of symbols among them that would break a rule: K._

- Those K pairs are listed below the rules as **Possible violations**. They are only a hint where to look: they are not counted, not in the baseline and do not change the exit code.
- The screen Rules shows the same list in a dashed box below the rules, marked "not counted", with the rule each pair would break.
- Level 2 for the language makes such references sure.
- The screen Rules shows it as a bar on the card "How sure is this result?" and on each rule: how many of the references that the rule is about were judged and how many were left out.
- Bars per language on the overview of the project are filled from the next scan on: a snapshot written before shows no language bars until the project is scanned again.

## Creating and changing rules in the UI

![The screen "Rules" with a violated ban](../../screenshots/rules-editor/ui-rules-petrol.png)

You do not have to write the file by hand. **Add rule** opens a menu:

- **Ban** and **Only through the public interface** open a dialog. The module fields offer the namespaces of the last snapshot; you can also type a prefix of your own. Under the form the dialog shows how many violations the last snapshot would find with the rule as typed (and how many of them are already in the baseline), and the text that is written into the file. **Save** writes the rule at once.
- A module and the modules it holds (`shop` and `shop::price`) never count as a ring; a ring between modules that do not hold each other still does.
- **Forbid cycles** is a switch; it is off in the menu once it is on. The card "No cycles between modules" has a switch "Cycle rule" in place of the pen and the bin. Switched off, the card stays with the note "off", and you can switch it on there again.
- **Layers** opens a table "who may use whom": a row uses the columns. Without the tick "Limit" a layer may use anything; with it, only the ticked layers. Names and namespaces of the layers stay in the tab **Layers**.
- A layer may list the module **(root)** as one of its namespaces. It then owns all code that lies outside every namespace, and the layer rules judge that code like any other.

Every rule card has a pen (change) and a bin (delete; a dialog asks first). Only the `rules` tables (and the `may_use` of the layers) are rewritten; everything else in the file stays, and so do comments outside the rules tables. An invalid rule (a module inside the other, the same pair twice, an unknown layer) is refused with `CFG-101` and the file stays as it was.

For a Git project, **Add rule**, the pen and the bin write into the local project file of CodeSkimr; a `.codeskimr.toml` in the repository is ignored.

## Checking the code rules on the screen "Conventions"

![The screen "Conventions"](../../screenshots/conventions-check/ui-conventions-petrol.png)

The screen "Conventions" (its own item in the left bar, next to "Rules") checks the code of the project folder against the code rules, as the console command `codeskimr check` does: a function that is too long, too complex or has too many parameters, literals in the code, and two functions that are copies of each other. It reads the files as they are now, so it also sees edits that no scan has seen. Nothing is stored.

**Check now** starts it for the whole folder of the project. A large project takes about as long as the analysis of a scan. The strip shows how many files were checked, how many findings there are and how many files could not be analysed.

Above the table you filter the findings by text, by rule, by severity (error, note, warning; only severities that occur among the findings are offered) and by language (only findings in files of one programming language of the project). The filter is kept in the address of the page and survives going back. The findings are in a table that you can sort by every column and whose columns you can widen. The program filters and sorts all findings, however many there are, and shows them 100 at a time; "Show more" under the table loads the next ones. Each finding has these buttons:

| Button       | Effect                                                                                                                                                                                                      |
| ------------ | ----------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------- |
| **Open**     | opens the file at the line in the editor of the settings                                                                                                                                                    |
| **Compare**  | (icon next to the pen) exists only for findings of duplicated code (`CHK-102`) and shows the copy and the original side by side (see "Compare two symbols" in the chapter Explorer); off for other findings |
| **Explorer** | shows the function in the explorer as the last snapshot has it; off, with a hint, for a function that scan does not know, such as one in a file written after it                                            |

For a finding of duplicated code (`CHK-102`) the column "Measured" names the function that was copied after the similarity: its name is a link that shows it in the explorer (only the name leads there) and does not wrap. Its path (namespace and class), its file and its line stand in the columns "Target path", "Target file" and "Line in target file"; like the other columns they can be sorted and shown or hidden with the gear, and they stay empty for a finding without a copy. If the last scan does not know the function, the name is off.

**Copy as Markdown** puts the result into the clipboard, for an issue or a comment. Below the table the tab names the rules this check does not cover (a clean result says nothing about them) and the files it could not read.

For a project from a Git address the file lies next to the local project file in the data folder of CodeSkimr.

### Rules and limits

In the tab "Rules and limits" (next to "Check") the table lists the rules of the check, `CHK-101` to `CHK-106`, with what each one checks. `CHK-101` also checks Rust code; `CHK-101`, `CHK-105` and `CHK-106` also check Kotlin code.

- The switch in front of a rule turns it on or off; a rule that is off reports nothing.
- The pen opens a dialog for the limit of the rule (how many lines, how complex, how many parameters, how similar). It explains the rule, shows the default and says how many findings the files would give with the limit you type, for example "with 12 the check finds 9 instead of 2 (7 more)".
- `CHK-101` (literals) has no limit. Its pen opens a dialog "Allowed numbers and texts" with two fields, one entry per line. Write numbers as in the code (`2`, `-1`, `0.5`); an entry with a minus applies only to the number with a minus sign directly before it. Write texts without quotes (`/`, `utf-8`). The check does not count these values as literals. The fields are filled with the standard: the numbers 0 and 1 and the empty text (written as two quotes, `""`). Remove one of them and the check reports it again. Other exceptions the check knows (describing texts, documentation) stay. "Back to the default" restores the standard. An entry that is no number is refused. The column "Limit" shows how many values are allowed as soon as the lists differ from the standard.
- "Back to the default" takes your value out of the file. A limit that is not the default is marked in the table.
- `CHK-106` has two rows: the limit for functions and below it the one for constructors ("CHK-106 (constructors)"). Without a value of its own the constructor row follows the limit for functions. The switch of both rows belongs to the same rule and turns it on or off for both.

**Severity.** Every finding is an error unless its rule is named in `warning_rules` or `info_rules` in the `[conventions]` table of the project file:

```toml
[conventions]
warning_rules = ["CHK-106"]
```

That is how a new rule is introduced gently: it is reported, but it does not fail the check. Where the severity shows:

- `codeskimr check` prints a warning as `warning CHK-106` and a note as `note CHK-106`.
- The JSON has `severity` (`error`, `warning`, `info`) for each finding, SARIF has the levels `error`, `warning` and `note`, and the Markdown lists the errors first and marks the others.
- The exit code is 1 only if there is an error (or a path without a file). `--strict` counts warnings as errors for one run, for a CI that wants to be strict. Notes never fail.
- On the screen Conventions the table "Rules and limits" has a column "Severity" with a choice per rule. It writes the two lists into the project file at once. The two rows of `CHK-106` share it, and the layer rule `CHK-103` has a severity like the others, even though its switch follows the layers.
- In the result of a check each finding carries a pill with its severity (red for an error, orange for a warning, grey for a note), and the strip counts errors, warnings and notes apart.

Both are saved in the file `.codeskimr.toml` of the project, so everyone who gets the project from Git has the same rules. The rule `CHK-103` follows the layers and the rules of the project; change it on the screen "Layers". Your own rules, such as "this folder may not use that one", are the architecture rules on the screen "Rules". On the console the same is done in the file or with `--set conventions.max_parameters=4`.

### Baseline of known findings

![The screen "Conventions" with a baseline: known findings hidden](../../screenshots/conventions-baseline/ui-baseline-petrol.png)

A project that starts to use the check usually has findings that it knows and lives with for now. The **baseline** remembers them, so that the check reports only what a change adds. The same holds for the console (`codeskimr check`), the screen and the MCP tool `check_conventions`, because all three use the same check.

**What it is.** A project folder may have a file `.codeskimr-conventions-baseline.toml` next to `.codeskimr.toml`. It has one entry `[[known]]` per known finding, with the rule, the path and the symbol (and, optionally, a `note` with the reason):

```toml
[[known]]
rule = "CHK-104"
path = "src/Shop/Order.cs"
symbol = "Shop.Order.Total"
```

- Lines are not part of an entry, so moving code does not turn a known finding into a new one.
- The file is plain text. Commit it with the project, so everyone who gets the project from Git has the same baseline; shrinking it is a change that is reviewed like any other.
- The held state of the architecture rules, `.codeskimr-baseline.toml`, is another file; the two do not read or write each other.

**What it hides.** An entry hides the findings of one rule at one symbol and nothing else:

- A symbol that gets a second finding of another rule shows that finding as new.
- A known finding that gets worse, for example a longer function, stays known: the baseline records the debt, not its size.
- A finding without an entry is new.
- The layer rule `CHK-103` and the architecture rules are not part of the baseline; they have their own switches and exceptions.

**New and known findings on the screen.** Between the figures and the table a strip says how many findings are known (_"12 known findings are hidden by the baseline"_), or that the project has no baseline yet.

- The figures count the new findings and add a figure **Known (baseline)**.
- The table lists the new findings only.
- The switch **Show known** adds the known ones: they are muted and carry the pill "known". The switch is off while no finding is known.
- **Copy as Markdown** lists the new findings only.

**Creating and updating it in the UI.** The button **Update baseline** in the strip opens a dialog. It checks the whole project folder and writes every finding it finds, known and new, as the new baseline. It says what that does: how many new findings come in, how many entries drop out because their finding is fixed, and how many stay.

- If new findings exist, a warning reminds you that they count as known afterwards. Look at them first with **Look at the new findings** if they are not part of your change.
- **Write baseline** writes the file and checks again.
- You need the right to manage. The button is off, with the reason as tooltip, while a check runs.

![The dialog "Update baseline"](../../screenshots/conventions-baseline/ui-baseline-dialog-petrol.png)

![Known findings listed with the switch "Show known"](../../screenshots/conventions-baseline/ui-baseline-known-petrol.png)

**Seeing and changing single entries.** The button **View entries** opens a dialog with every entry of the baseline: rule, symbol, path (the name with the symbol that contains it), file, state and note.

- The state is _Finding still there_ or _done_ (nothing matches the entry any more), taken from the last check; you do not set "done" by hand, it follows from the check. A done entry drops out at the next update anyway; **Mark for deletion** marks them all for removal at once.
- Filter by rule, state or text, sort by any column, widen the columns. Only the name of a symbol leads into the explorer.
- The cross at the end of a row only **marks** the entry for removal. The row shows "will be removed", **Undo** takes the mark back.
- A double click on a note lets you write the reason, for example an issue number. It is saved as `note` of the entry and stays when you update the baseline.
- Nothing is written until you press **Save**; **Cancel** and `Esc` drop the changes. A removed entry's finding is reported as new again.
- You need the right to manage. The button is off, with the reason as tooltip, for a project from a Git address, while a check runs and while the baseline has no entries.

The second tab **Rules** lists the violations the baseline of the architecture rules (`.codeskimr-baseline.toml`, see "Update baseline" on the screen Rules) keeps as known: rule, from, to and state (_Finding still there_ or _done_, from the newest scan). It works the same way (filters, sort, marking, **Mark for deletion**, **Save**), but has no notes; the names of the symbols lead into the explorer. A removed violation counts as new again, and the CI then fails on it.

![The dialog "View entries"](../../screenshots/conventions-baseline/ui-baseline-entries-petrol.png)

**Creating and updating it on the console.** What the screen does, the console does too:

```
codeskimr check --update-baseline     # write the baseline from a check of the whole project
codeskimr check                       # report new findings only; says how many it hid
codeskimr check --include-known       # list the known findings after the new ones
```

`--update-baseline` cannot be combined with paths (`CLI-101`), because a partial run would delete the entries of the files it did not look at. A baseline that cannot be written gives `CFG-108`; a file that is not valid gives `CFG-102`. The MCP tool `check_conventions` applies the baseline, answers how many findings are `known` and lists them with `include_known: true`. No MCP tool writes the baseline: an agent cannot make its own findings go away.

**Resetting it.** Delete the file (and commit that): the project has no baseline then and the check reports everything. To start over from today's state, update the baseline again; the entries of fixed findings drop out on their own, so the file shrinks as you pay off the debt.

## Bridge rules

A project can declare that symbols of two languages share a contract, such as a route that a C# service offers and a TypeScript client calls. The rules are written in `.codeskimr.toml` as `[[bridges.rule]]`. The screen [Bridges](bridges.md) shows, adds, changes and deletes them; the screen "Usages", the view "Change" and `find_usages` show the links it makes, marked "via bridge". The checks of this page (rules, layers, conventions) do not read bridges.

## Letting agents change layers and rules

An agent can write layers and architecture rules itself through the MCP tool `edit_architecture`, so you do not have to type them in for it. This is off by default. On the page "Rules" you choose per project what an agent may do: **not at all**, **only tighten** (add layers and rules, narrow what a layer may use) or **everything** (also remove rules, widen what a layer may use or switch the cycle check off). The setting can only be changed here, never by a project file or by an agent.

The tool first shows what it would change: the layers and rules now and afterwards, every change (the ones that loosen the architecture are marked) and the changed lines of `.codeskimr.toml`. Only a second call with the key of that preview writes the file. Only the `layers` and `rules` tables are replaced, so other settings in the file stay; comments inside the replaced tables are lost. Every call appears in the MCP log.

CodeSkimr never commits. The change is an unsaved change of `.codeskimr.toml` in Git; the agent commits it with the work it belongs to, and you can see exactly what changed in the diff and discard it.
