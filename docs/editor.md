# The editor commands (ADR 0261, package 1b)

The extensions for VS Code and Visual Studio call four read commands of the running app over `POST /api/v1/commands/{id}` on `127.0.0.1`, with the key of a paired editor (`Authorization: Bearer cske_…`, see `docs/server.md`, "Editor keys"). The installation token works too. The commands only read, need the right `read`, return no source and are neither MCP tools nor CLI commands. They live in `crates/screens/src/editor_queries/` (ADR 0213).

Every answer carries `schema` (now `1`), `stale` and `preliminary`:

- `stale` is `true` if a file of the folder changed since the newest scan, `false` if not, `null` if that cannot be told (a Git project: its clone only changes with a scan). It is the check of the MCP tools (`crates/app/src/freshness.rs`). The extension compares the hash of the saved file with `file_hash` itself.
- `preliminary` is `true` if a number rests on a use that no level 2 check confirmed (`uses_presumed` greater than 0).

Lines and columns are **zero-based**, as in both editors. The extension never scans.

## Paths and projects

`path` is a plain path relative to the root of the working copy, with `/` as separator. It is refused with `EDT-101` if it is empty, absolute, has a drive, a backslash, a control character, an empty part, `.` or `..` (S-05), and never repaired. For a sub project (ADR 0256) the core cuts the sub path off the front (`src/backend/a.cs` is `a.cs` of the sub project `src/backend`); a file outside the sub path is `EDT-203`, as is a file that the newest scan does not hold. For a Git project the editor never sees a path of the clone: the core reads the clone by itself. A folder project matches by its `folder` (or a folder below it, ADR 0256), a Git project by its normalised `remote` and then its `branch`.

The **normalised remote** has no scheme, credentials, port, `.git` or trailing slash and is lower case (`codeskimr_domain::normalised_remote`). The test vectors are in `docs/editor/contract/remote_vectors.json`; the shells must give the same result.

## The commands

| Command | Input | Answer |
|---|---|---|
| `editor.projects` | none (`null`) | `projects`: `id`, `name`, `kind` (`folder`, `git`), `remote`, `branch`, `folder` (the value of `projects.list`, `null` for Git), `sub_path`, `commit`, `scanned_at`, `stale`. A main project is only a bracket and is left out. No path of the data folder or the clone. |
| `editor.file_overview` | `project`, `path` | `project`, `snapshot`, `commit`, `scanned_at`, `path`, `file_hash` (BLAKE3 of the file as scanned, 64 hex digits), `symbols` (below) |
| `editor.symbol_at` | `project`, `path`, `line`, `column` | `file_hash` and `symbol` (the innermost symbol that holds the place, `null` if none) |
| `editor.file_findings` | `project`, `path` | `file_hash` and `findings` |

A symbol has `id`, `name`, `qualified_name`, `kind`, `parent`, `line`, `column`, `end_line`, `end_column` and the numbers of the CodeLens: `uses_checked` (certain or confirmed by level 2), `uses_presumed`, `layer` (the layer that holds it), `used_in_layers` (how many layers use it), `tests` (how many tests reach it), `unused` (`likely`, `public`, `approximate` or `null`) and `critical`. `used_in_layers` and `tests` need a walk each; a file with more than 200 symbols gets them for the first 200 only, the others show `null`. Only these two numbers are bounded; the list of symbols itself is not capped. The check reads working-copy files only through the folder walk of the project, which never follows links, so a link out of the project folder is neither read nor checked (S-05). `symbol_at` always has them.

A finding has `source` (`convention` for the code rules, `rule` for the architecture rules of ADR 0104), `rule` (the code, for example `CHK-104`), `severity`, `line`, `end_line`, `site_lines` (the single places, for example the literals), `symbol`, `message` (English) and `state` (`new`, or `known` if the baseline holds it). The check reads the file in the core, as the local owner, because the key has no right to read source; the answer holds no line of it. The baseline entries themselves are not listed.

## The recorded answers

`docs/editor/contract/` holds, per command, one request and the answer of the app for a small project (`projects.json`, `file_overview.json`, `symbol_at.json`, `file_findings.json`), the codes of the errors (`errors.json`) and the test vectors of the remote and the hash (`remote_vectors.json`, `blake3_vectors.json`). The shells test against them. `crates/app/src/editor_queries_tests.rs` makes the answers again and compares; after a change of the contract run it with `CODESKIMR_UPDATE_CONTRACT=1` to write the files, and raise `schema` if the change is not compatible.

## Limits

- The findings are checked afresh for each call (one file), so a call costs one parse of the file.
- A Git project without a clone gives `PRJ-101` for the findings; the overview and the symbol need only the scan.
