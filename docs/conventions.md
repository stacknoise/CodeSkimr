# Convention check (WP-35)

Blueprint 10.4 (`check_conventions`), 10.2 (`codeskimr check`), 11.6 (E-04) and 17.4 (dogfooding). The check reads files the way a scan does and reports where they break the code rules of blueprint section 3. It uses the same `CHK` error codes as agents and CI (`errors/error-codes.toml`).

## What is checked

| Code | Rule | Status |
|---|---|---|
| `CHK-104` `function_too_long` | R-02: at most `conventions.max_function_lines` code lines per function (default 40) | checked |
| `CHK-102` `duplicate_block` | R-01: two functions whose syntax fingerprints are at least `conventions.duplicate_similarity_percent` similar (default 85) | checked, within the checked files and (MCP) against the stored project |
| `CHK-101` `literal_found` | R-06: no literals in a function except the exceptions of its language pack (ADR 0058) | checked for the languages whose pack reports literals (Rust, Kotlin, Python, TypeScript, TSX, JavaScript, C# and Java so far; ADR 0249), else listed in `not_checked`. The Dylint lint `no_literals` still guards Rust in CI of this repository. Python, TypeScript, TSX and JavaScript also leave out texts that only describe (ADR 0135, below) |
| `CHK-103` `layer_violation` | R-04 | a symbol (function or type) uses a layer that its layer may not use (`may_use`, ADR 0054); checked by the MCP tool against the stored references of the last scan, not by `codeskimr check` (ADR 0082) |
| `CHK-105` `complexity_too_high` | R-02: cognitive complexity at most `conventions.max_cognitive_complexity` (default 15) | checked for the languages whose pack counts it (ADR 0048; Rust, Kotlin, Python, Java, TypeScript, TSX, JavaScript and C# so far), else listed in `not_checked` |
| `CHK-106` `too_many_parameters` | R-02: at most `conventions.max_parameters` parameters (default 5), without the receiver; a constructor has its own limit `conventions.max_constructor_parameters` (ADR 0159, `0` = the same as `max_parameters`); the table "Rules and limits" shows it as a second row `CHK-106` (row id `CHK-106.constructor`), which switches on and off together with the first | like `CHK-105` |

The report always lists the rules it did not check (`not_checked`), so a clean report is never read as "all rules are met". `CHK-101`, `CHK-105` and `CHK-106` appear there as soon as a function of a language whose pack does not count them is among the checked files. `not_checked_languages` says for which languages: one row per rule and language with the number of checked files that have a function without the figure (`{ "code": "CHK-101", "language": "dart", "files": 12 }`, #1852). The text of `codeskimr check` puts them in brackets behind the code, and the screen "Conventions" lists them under the note. A rule that is switched off keeps its rows; `CHK-103`, which needs a stored project and no pack, never has one.

## Where it lives

- `codeskimr_domain::similar_pairs` finds all similar pairs in a set of fingerprinted bodies. It works on an inverted index of the hashes, so bodies that share no hash are never compared; a hash that very many functions share still costs the square of that number (to be measured on a large project before it is capped). Its value is the same Jaccard similarity as `Fingerprints::similarity`, with repeated patterns counted (ADR 0168: a constructor with 9 stored parameters is not 100 % similar to one with 3) (a test compares them), and it is the function `find_similar_code` will use as well (blueprint 10.4: one implementation).
- `codeskimr_application::conventions::ConventionChecker` is the use case. It takes the ports `FileDiscovery` and `FileAnalyzer` that a scan uses, so both see the same files (`scan.excluded_folders`, the installed language packs). It needs `read_source` (`AUTH-401` otherwise) and stores nothing.
- `codeskimr_cli` renders the report (`check.rs`), `crates/app/src/check.rs` runs it.

## How a request is read

- `paths` select files from the project's own file list: a file, or a folder with everything below it; no path or `.` selects everything. Separators may be `/` or `\`, a leading `./` is dropped. A path is never opened itself, so `..` or an absolute path outside the root selects nothing (blueprint S-05); it can never widen the selection. A named path that selects no file is listed in `unmatched`, and `codeskimr check` exits with 1 then, so a typo cannot pass as a clean check.
- The files are analysed afresh, so the check sees edits that no scan has seen. A file that cannot be analysed (no language pack, parse timeout `PRS-501`) does not stop the check; it is listed in `unchecked` with its code.
- Duplicates are found among the selected files. To find a copy of code that is outside the selection, select the whole project (CI does). `find_similar_code` (WP-37, `docs/mcp.md`) compares against the stored project: the fingerprints are persisted with every snapshot (`docs/storage.md`). `check_conventions` over MCP does the same: a function that no other checked function copies is also compared with the stored functions of the newest snapshot. Stored functions in the checked files themselves (their older versions) and in tests are never an original: tests are the files in `test_folders`, those that match `conventions.test_patterns` and those that the language pack names as tests (for example `*.test.tsx`, `*.spec.ts`), so a copy of a test is not reported as a copy of "stored code". These files are left out of the query itself, so the older versions of the checked files do not take up the places of the hits that a real original needs, and when no other stored file is left nothing is asked at all (a whole-project check takes about as long as `codeskimr check`, #969). The language pack is asked only for the languages of the checked files. Without a snapshot, or in `codeskimr check` on the command line, only the checked files are compared.
- A function reports at most one duplicate finding: on the later function in path and line order, naming the earlier one and the similarity (rounded down to a whole percent). Findings are ordered by file, line and code.
- Length is the code lines of the whole declaration, signature included (ADR 0015: no blank or comment-only lines). Clippy's `too_many_lines` in CI counts from the opening brace of the body, so a function with a signature over several lines can be reported here (`CHK-104`) with 41 to 43 lines while clippy accepts it. CI stays the authority; the difference is at most the extra signature lines. A nested function counts for itself and for the function around it. A function and one nested inside it are never reported as duplicates of each other.

## Leaving folders and files out

Three settings leave code out, each with its own reach: `scan.excluded_folders` leaves folders out of the whole scan (and so out of every check; the default is `bin`, `obj`, `.git`, `.claude`, `node_modules`, `target`, `dist`); `conventions.test_folders` skips the files below a folder with one of these names in all convention checks; `conventions.test_patterns` (ADR 0150) skips the files that match a glob relative to the project, for example `**/Migrations/**` or `**/*.g.cs`. All three are per project, in its `.codeskimr.toml`, and editable in the dialog "Parameter".

## Fewer false alarms (ADR 0135)

For Python, TypeScript, TSX and JavaScript, these are no `CHK-101` literals: the empty string; a string given directly to the exception that is raised (`raise E("...")`, `throw new E("...")`), to the parent constructor (`super().__init__("...")`, `super("...")`) or, as the first argument, to a logging call (Python `debug`, `info`, `warning`, `warn`, `error`, `exception`, `critical`, `log`; `console.debug|info|log|warn|error|trace`). A TypeScript, TSX or JavaScript template string and a Python f-string whose fixed parts hold no letter (`` `${a}${b}` ``, `` `${a} ${b}` ``, `` `${x}%` ``, `f"{a}-{b}"`) are no literals either: they only join values. With a letter in the fixed part (`` `id-${a}` ``) it still counts. Also no literals (ADR 0149): a string key of a dict literal (Python) or object literal (TypeScript, TSX, JavaScript), the text a `typeof` is compared with (`typeof x === "string"`), and the type name given to `cast` in Python (`cast("Item", x)`); the value of a dict entry still counts. A tagged `html` or `svg` template (TypeScript, TSX, JavaScript) is no literal when it holds only markup and no text of its own: tags, the attributes `class`, `id`, `role`, `aria-*`, `data-*`, `viewBox` and `d` (a number other than 0 and 1 in such a value still counts), substitutions, and text without a letter (punctuation, symbols). A template with a sentence, with another attribute that carries a text (`title`, `alt`) or with a size (`d="M0 0h24"`) still counts. In Java, C#, C and C++ the empty string (`""`, C# also `@""`) is no literal either; every other text and number there still counts. A message may be interpolated (`f"bad {value}"`, `` `bad ${value}` ``); a text put together with an operator (`"bad " + name`), a returned or compared text, a string inside an interpolation and every number still count.

A *plain constructor* (every statement only stores a parameter in a field, gives a field a fixed start value (a literal or an empty list, dict, tuple, array or object; ADR 0147), calls the parent constructor or documents; a TypeScript constructor with parameter properties has an empty body; in C# also a check such as `ArgumentNullException.ThrowIfNull`, and a body that is empty because the call of the parent stands in the initializer) is not reported for `CHK-102` (no marker needed) and not for `CHK-106`. A branch or any other call makes it a normal function again. The other languages (Rust, Java, …) are unchanged.

A *plain mapping* (ADR 0160) is a function that is no constructor and only builds a value from names and fields (no branch, no loop, cognitive complexity 0; in Rust one struct expression, alone or in `Ok(...)` or `Some(...)`, whose fields are names, fields, enum variants, numbers or calls of methods and associated functions with names as arguments, such as `row.get(0)?` or `Self::new(a, b.c)`). It is not reported for `CHK-102` without a marker; every other rule still applies to it. TypeScript, TSX, C#, Python and Java know the same idea: one returned object literal, object creation or call whose members are names, field chains, fixed values or method calls with names as arguments (names only: a text as argument makes the member not plain). There is no setting; a project that wants a rule off uses `conventions.disabled_rules`.

## Output formats (ADR 0159)

`codeskimr check --format text|json|markdown|sarif` prints the result as text for people (the default), as one line of JSON, as Markdown for an issue or a comment, or as SARIF 2.1.0 for the code scanning of a code host. The screen "Conventions" offers the same two texts as the buttons "Copy as Markdown" and "Save as SARIF". Both are built by the same code as the console output. In SARIF every finding is an `error`, paths are percent-encoded and relative to `%SRCROOT%`, and the known findings of the baseline are `suppressions` of kind `external`.

## Baseline of known findings (ADR 0142)

A project can keep the findings it knows and lives with for now in `.codeskimr-conventions-baseline.toml` next to its `.codeskimr.toml`. Each entry is a table `[[known]]` with `rule`, `path` and `symbol` and an optional `note` (the reason, ADR 0176; it is no part of what names the entry and stays when the file is written afresh); lines are not part of it, so moving code does not make a known finding new. The check (console, MCP, UI) leaves the known findings out of `findings` and counts them in `known`. `baseline_entries` is the number of entries in the file; the difference to `known` is the entries that no finding matches any more (paid debts), which the next `--update-baseline` drops. An entry hides one rule at one symbol and nothing else. A known finding that gets worse stays known: the baseline records the debt, not its size. `codeskimr check --update-baseline` writes the file from a check of the whole project; `--include-known` and the MCP parameter `include_known` list the known findings. The file is plain text and belongs into the repository, so shrinking it is a change like any other. The screen lists the entries and removes single ones or sets notes with the commands `conventions.baseline_entries` (right to read source) and `conventions.baseline_edit` (right to manage); the second never adds an entry.

## Reasoned exception for mapping functions (ADR 0070)

A pure mapping function (it copies the fields of one shape into another, no branch, no loop) can be excused from `CHK-102` with a comment directly above its declaration:

```rust
/// The budgets as the status bar shows them.
// codeskimr: allow CHK-102 maps the budgets of the configuration into the status view
fn from(budgets: &Budgets) -> Self { ... }
```

The marker `codeskimr: allow CHK-102` needs a reason of at least 8 letters or digits after it. It counts only in the comment block right above the declaration (up to 12 lines, attributes and doc comments included, ended by a blank line), only for a function whose cognitive complexity is 0, and only if the language pack counts that (Rust, Python, Java, C#, TypeScript and TSX so far; the marker is written in the comment style of the language, `//` or `#`). It removes the `CHK-102` finding of that function and nothing else; `CHK-104`, `CHK-105` and `CHK-106` still apply. List all exceptions with `rg "codeskimr: allow CHK-102"`.

## Reasoned exception for wiring (ADR 0150)

A function that only wires parts together (a composition root: it builds the services and hands them on, no branch, no loop) can be excused from `CHK-106` the same way, with a comment directly above its declaration:

```python
# codeskimr: allow CHK-106 composition root: builds and wires the services of the program
def build_services(config, store, clock, events, mailer, log): ...
```

The rules of the marker are those of `CHK-102` above (reason of at least 8 letters or digits, comment block of up to 12 lines right above the declaration, cognitive complexity 0, a pack that counts it); it removes the `CHK-106` finding of that function and nothing else. The marker of one code does not excuse the other. List all exceptions with `rg "codeskimr: allow CHK-106"`.

## Reasoned exception for wiring (ADR 0150)

A function that only wires parts together (a composition root: it builds the services and hands them on, no branch, no loop) can be excused from `CHK-106` the same way, with a comment directly above its declaration:

```python
# codeskimr: allow CHK-106 composition root: builds and wires the services of the program
def build_services(config, store, clock, events, mailer, log): ...
```

The rules of the marker are those of `CHK-102` above (reason of at least 8 letters or digits, comment block of up to 12 lines right above the declaration, cognitive complexity 0, a pack that counts it); it removes the `CHK-106` finding of that function and nothing else. The marker of one code does not excuse the other. List all exceptions with `rg "codeskimr: allow CHK-106"`.

## Configuration

```toml
[conventions]
max_function_lines = 40
max_cognitive_complexity = 15
max_parameters = 5
max_constructor_parameters = 0
duplicate_similarity_percent = 85
duplicate_min_lines = 8
duplicate_max_owners = 50
test_folders = ["tests", "benches"]
test_patterns = []
exempt_calls = ["t", "tr", "translate", "gettext", "ngettext", "_", "ensure*"]
```

`max_function_lines`, `max_cognitive_complexity`, `max_parameters` and `duplicate_similarity_percent` must be positive (`max_constructor_parameters` may be `0`), the similarity also at most 100 (`CFG-101`). `duplicate_min_lines`: a function with fewer code lines is never compared for duplicates (three-line helpers and parallel test functions are alike by nature). Measured on this repository: 5 lines give 21 duplicate findings, 8 give 9, and what stays are mostly real copies. `jscpd` in CI is stricter by tokens, not by lines. `duplicate_max_owners`: a fingerprint that more functions share than this (getters, constructors, boilerplate) does not make two functions candidates; it would cost the square of its owners. The similarity of a candidate pair is still computed from all fingerprints. `exempt_calls` (ADR 0149): the first string argument of a call named here is no `CHK-101` literal (a translation key, a field name). An entry is the last name of the call (`t` matches `t(...)` and `i18n.t(...)`, `self.text(...)` is named `text`), or a prefix that ends in `*` (`ensure*` matches `ensure_name`); it holds letters, digits and `_` only, anything else is refused (`CFG-101`). Keyword arguments and every further argument still count. The list replaces the default, so a project that needs its own names writes the default ones again. It is read for Python, TypeScript, TSX and JavaScript. The dialog "Parameter" edits the list line by line like the other lists. `allowed_numbers` and `allowed_strings` (ADR 0246): numbers and texts that are no `CHK-101` literals. They hold the standard values `0`, `1` and the empty text by default, and a list replaces the standard one (ADR 0246, addendum): a project that wants a magic `0` or `1` reported leaves it out, a list written as `[]` allows nothing. Only the plain values are meant: the other exceptions of the language packs (docstrings, describing texts, format texts, field numbers such as `.0`) stay. In the dialog the empty text stands as two quotes (`""`). A project file written before the addendum with a list such as `["2"]` no longer allows 0 and 1; add them to the list. A number is written as in the code, without `_` and type suffix (`2`, `-1`, `0.5`; an entry with a minus matches only the number with a minus sign directly before it); an entry that is no number is refused (`CFG-101`). A text is the content between the quotes (`/`, `utf-8`). On the screen "Conventions" the pen of the row `CHK-101` in "Rules and limits" opens a dialog with one field per list, one entry per line, the standard values already in the fields; it writes the lists into the `[conventions]` table of the project file (the button "Back to default" writes the standard lists, which takes the keys out of the file again). `test_folders`: files below a folder with one of these names (including the fixtures in `languages/*/tests/`) are skipped by all convention checks and not counted in `files_checked`. So are the test files of a language (`test_patterns` of its pack, for example `test_*.py`) and the files that match `conventions.test_patterns` of the project (ADR 0150): globs on the path relative to the project, `*` stays inside one folder, `**` crosses folders, a pattern without a leading `**/` is anchored at the project root, so `**/*.testing.ts` skips such files at any depth; a pattern that is no glob is refused (`CFG-101`). Literals (`CHK-101`) are not reported below the top-level folder `tools/` (developer tooling that does not ship, blueprint R-06) and not in a build script (`build.rs`); the other rules still apply there. Functions that a pack marks as test code inside a file (`#[test]`, `#[cfg(test)]` modules, ADR 0141, ADR 0249) give no `CHK-101` findings. A module that is declared as test code in another file (`#[cfg(test)] mod x;`) is not recognised from its own file: name it in `conventions.test_patterns`. The similarity itself is tuned by `[similarity]` (n-gram size, window size, minimum tokens). Functions with fewer than `similarity.min_tokens` tokens have no fingerprints and are never reported as duplicates.

## The MCP tool

`check_conventions` (WP-37) runs this check for a registered project: `paths` (the files of a change; none means the whole project) and `limit`. It works on a folder project and on a Git project (the code is read in the clone, config and baseline come from the project's local file, ADR 0255) and needs the permissions `read` and `read_source`. The answer lists `findings` (code, description, path, symbol, one-based lines, and `lines`/`max_lines`, `value`/`max_value`, `literals` or `duplicate_of`/`similarity_percent`; `CHK-101` and `CHK-103` also `site_lines`, the one-based line of every single literal or reference), `total`, `files_checked`, `unchecked`, `unmatched` and `not_checked`; findings beyond the limit are cut with the notice `MCP-501`. Paths are never opened (see above), so the tool cannot be used to read outside the project (blueprint S-05).

The same check is in the UI as the screen "Conventions" (ADR 0116, command `conventions.check`): the whole folder of a folder project, with the same answer as `check_conventions`.

## Switching rules off and changing limits

`conventions.disabled_rules` lists the codes of rules that are switched off, for example `disabled_rules = ["CHK-106"]` (allowed: `CHK-101`, `CHK-102`, `CHK-104`, `CHK-105`, `CHK-106`; `CHK-103` follows the layers, ADR 0134). A rule that is off reports nothing and is listed in `not_checked`. **Severity (ADR 0161).** Every finding is an error unless its rule is named in `conventions.warning_rules` or `conventions.info_rules` (any of `CHK-101` to `CHK-106`, `CHK-103` too; a code in both lists is refused with `CFG-101`). A warning or note is reported in every format with its severity, and it does not fail `codeskimr check` (exit code `1` needs an error), unless the run has `--strict`; a new rule can so be introduced as a warning and raised later. The baseline does not depend on the severity. The answer of `check_conventions` has `severity` for each finding. The table "Rules and limits" gets a column for it in a following package. In the UI the table "Rules and limits" on the screen Conventions has a switch per rule and a dialog for the limit; both write into the `[conventions]` table of the `.codeskimr.toml` of the project (ADR 0134). The console does the same with the file or `--set conventions.max_parameters=4`.

## Not part of this package

- The duplicate check against the stored project in `codeskimr check` (it has no store; over MCP it is done, #94).
- `CHK-103` in `codeskimr check` (it has no store), and the matching `get_architecture` conventions.

## Lines of the single sites

A `CHK-101` or `CHK-103` finding stands at the function, but shows where its literals or references are: `codeskimr check` prints a line `Lines: 12, 14, 30` below the finding, `--json` and `check_conventions` give `site_lines` (one-based, ascending, a line repeats for each site in it), and the screen Conventions folds them under the measure; each line opens the file there in the editor of the settings. A pack that does not report where its literals are gives none.
