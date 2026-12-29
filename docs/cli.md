# CLI and composition root (WP-25)

Implements the first part of blueprint section 10.2: `codeskimr scan` and `codeskimr mcp`. `codeskimr serve` came with WP-41 (see `docs/server.md`) and `codeskimr check` with WP-35 (see `docs/conventions.md`). `codeskimr export` came with WP-75 (see `docs/export.md`). `codeskimr codes` lists the error codes or explains one (see below). The bare `codeskimr` starts the server and opens the browser (see `docs/server.md`); on Windows and macOS it does so in the system tray, `--console` keeps it in the window (ADR 0067); its start message ends with the hint to keep the window open, because closing it ends the server.

## Structure

- `codeskimr_cli` knows no adapter. It defines the commands with clap (help texts come from `locales/{de,en}/cli.ftl`), turns `argv` into an `Invocation` and renders the summary and the error line.
- `codeskimr` (`crates/app`) is the composition root. `main.rs` only starts `run::execute`. `wiring.rs` is the only place that creates adapters: `SqliteStore`, `SourceFetcher`, `WalkDiscovery`, `TreeSitterAnalyzer` (with fingerprints from `config.similarity`, closes #41) and the `Scanner`. `scan.rs`, `mcp.rs` and `check.rs` are the commands; `build_analysis` creates the discovery and the analyzer that scan and check share.

## `codeskimr scan <path|git-url>`

```
codeskimr scan <path|git-url> [--branch <name>] [--json] [--watch] [--credential <id>] [--name <name>] [--base tag:<name>|branch:<name>|commit:<hash>]
```

1. The argument is an existing folder (made absolute) or a Git URL (`https://`, `http://`, `ssh://`, `git://`, `git@…`, or ending in `.git`). A Git URL with secrets in it (user info for HTTP(S), a password anywhere, a query or a fragment, in any letter case) is refused with `PRJ-101` and a second line that names the reason: they would be stored in the database and printed (blueprint 12). A bare SSH user name (`git@host:org/repo`) is fine. `--branch` only applies to Git sources and is ignored for folders. On Windows the `\\?\` prefix of the absolute path is removed (UNC paths keep it). The branch defaults to `main`.
2. The source is registered as a project (the same source is registered once; scanning again reuses the project).
3. One full scan runs: fetch, discover, analyze, resolve, measure, persist. A new snapshot is written, unless no file changed and the newest snapshot was written by this program version: the scan then confirms it (ADR 0093, addendum 2026-12-02); `--json` prints `{project, snapshot, files, symbols, references, seconds, cpu_seconds, pack_load_seconds, stages, level2, warnings, left_out, tools}` on one line (`tools` is the result of the tool check, `docs/tools-check.md`; `stages` has the seconds of each stage that reported, as `{stage, seconds}` in the order fetch, discover, analyze, resolve, measure, persist, the same wire labels the events use and in both languages unchanged; unlike `seconds`, the times of the stages include the time loading language packs), otherwise a summary in the language of the user (the totals, one line "Steps: …" with the stage times (named in words, such as "Find files", like on the scan screen), a line for each language level 2 looked at and for each warning), followed by one line for each tool of level 2 that is missing, too old or whose version could not be read, with its purpose and install hint. A failed tool check never fails the scan. The warning `RES-301` has a second line: the share of the places that match several symbols among all places that refer to a symbol (one decimal) and the five names that are ambiguous most often (ADR 0163); in `--json` the warning carries `share_per_mille` and `names` then. The names are not stored with the snapshot. For each language that level 2 checked and whose build tool writes into the project (C#: `obj`, `bin`), the summary names these folders, and `--json` lists them as `build_folders` in `level2` (ADR 0164).
4. Without `--watch` the scan is full and the command ends.
6. With `--base` (ADR 0305) the command scans a state of the clone as the base of a comparison instead of the project: `tag:<name>`, `branch:<name>` or `commit:<hash>` (7 to 40 hexadecimal characters). The name is checked like the name of a Git reference (no path, no leading `-`, no `..`, no control character); a snapshot number and a release are refused with `API-101`. The tree of the commit is written into a work folder (`<data>/base-work/`, under a lock file, deleted when the scan ends, also after a failure or a cancel, and swept at the start if a crash left it behind) and scanned there like a full scan, with the project file of the project and without level 2, alerts and trend points. The snapshot is stored apart from the history (`snapshots.base_only`, ADR 0305). Limits: `compare.base_scan_*` and `compare.base_snapshots_kept`; `compare.base_scan_per_hour` counts the starts of a project in the last hour in a small file in the work folder area, and a start over it fails with `CMP-406` (retryable). `SnapshotCreated` carries `base` (only when true) for a base scan. For a Git project whose clone lacks the state (the clone is shallow), the command fetches it first (ADR 0305): a fixed reference built from the checked name (`refs/tags/<name>`, `refs/heads/<name>` or a full hash) into `refs/codeskimr/base/` of the clone, never over another reference and never moving `HEAD`, one commit deep, with the credential of the project only, under the limits `compare.base_fetch_seconds` and `compare.base_fetch_max_bytes`; the start of a hash cannot be fetched and a name the remote lacks gives `CMP-403`, and a limit that is hit gives `CMP-407` (the fetch leaves nothing behind then). A start that fetches is counted for `compare.base_scan_per_hour` before it uses the network. A source without a Git history, a commit the clone does not have (a folder source) or a tree over a limit fails with `CMP-405`; a name that fits no commit gives `CMP-403`, a hash start that fits several `CMP-404`. A sub project of a folder project has no `.git` of its own and gives `CMP-405` for now; a sub project of a Git repository works through the clone. `--base` cannot be combined with `--watch`.
5. With `--watch` (ADR 0029) the command keeps running after the first full scan. The watcher (`watcher.debounce_ms`, `watcher.max_wait_ms`, `scan.excluded_folders`) publishes `FilesChanged`; `watch.rs` turns the changes that piled up into one incremental scan, or into a full scan if the operating system lost events. Scans never overlap. Re-scans do not check the tools again (`docs/tools-check.md`). Each re-scan prints one line (`N changed files scanned again in M ms.`; with `--json` the usual summary line). A failed re-scan prints its error and watching goes on. Only folders can be watched: a Git URL fails with `CLI-102`. Stop with Ctrl+C.

`--name <name>` gives the project a display name (at most 80 characters, no control or invisible characters such as a direction override; `PRJ-102` otherwise). It is only a label: the id and the source stay. If the source is registered already, the name replaces the old one; without `--name` the name stays. A new project is named after its folder, or after the folder and its parent (`shop/src`) if the folder is called `src`, `source`, `sources`, `lib` or `www` (`GENERIC_FOLDER_NAMES`).

`--credential <id>` names a stored credential (see below) that logs in to a Git source; for a folder it fails with `PRJ-101`. Without it there is no login: the system's Git credential helper is not asked (ADR 0253), and there is never a prompt on the terminal (the clone runs with `gitoxide.credentials.terminalPrompt=false`), so a server or an MCP session cannot hang on a login.

## `codeskimr mcp`

```
codeskimr mcp [--project <folder|ID>] [--tools core|all]
```

Serves the three tools of WP-26 over stdin and stdout for the project in `--project` (default: the current folder). A Git project has no folder of its own: name it by its id, its URL or its name. The project must have been scanned before; otherwise the command stops with `PRJ-201` (not registered) or `MCP-203` (registered, but no snapshot). Nothing but the protocol is written to standard output; errors go to standard error. `--tools core` offers only the twelve tools that most conversations use, so the agent reads a much shorter tool list; the other tools are neither listed nor callable. `--tools all` (the default) offers every tool (ADR 0241).

## `codeskimr credential`

```text
codeskimr credential set <id> --user <name>
codeskimr credential delete <id>
codeskimr credential login <id> --provider github|gitlab --client-id <id> [--host <https-url>]
```

Manages the credentials in the keystore of the operating system (blueprint 12.2, `docs/secrets.md`). `set` stores or replaces one: the secret is read without echo from the terminal, or from standard input if there is none (`printf %s "$TOKEN" | codeskimr credential set work --user anton`). There is no flag for the secret, so it never lands in a shell history, a process list or an environment dump. An empty secret fails with `CLI-103`. `delete` removes the entry; a missing one is not an error. `login` runs the OAuth device flow: it prints a page and a short code, waits until the user has approved in the browser and stores the token (`NET-601` if the sign-in does not finish). The UI has the same on the tab "Access" (button "Sign in with GitHub or GitLab", ADR 0124). The name `installation-token` belongs to the local server and is refused (`CLI-101`). Only the name of the credential is ever printed.

`--client-id` is the id of an OAuth application that is registered at the platform (not a secret). `--host` selects a self-managed installation and must be an HTTPS address.

## `codeskimr level2 confirm|revoke <project>`

Allows or forbids level 2 (the indexers of ADR 0033, which run the build tools of the project) for one project. `<project>` is the project id or the folder or Git URL it was scanned from, as for `export`. `confirm` needs a terminal on standard input and output: it prints what level 2 runs and with which rights (file and network access, no sandbox, the binding to source, location and branch and not to a commit) then shows the name, the location (folder or Git address) and the branch of the project the argument resolved to (a numeric id is resolved too). A Git URL resolves only the default branch of that repository; a project at another branch is addressed by its id. It starts only if the user types the name of that project (no fixed word such as `yes`). The project is read again after the answer and nothing is stored if its name, location or branch changed in the meantime. Without a terminal it fails with `SEC-403`; nothing can pass the word as an argument or through a pipe. `revoke` forbids it again at once. Nothing else confirms level 2: not MCP, not the server, not watch mode (`tests/consent_origin.rs` checks the source). Only `codeskimr scan` starts the indexers; `scan` prints one line per language with an indexer: "Level 2: ... checked" or "skipped (reason)". With `--json`, `level2` has one entry per language; a skipped language has `reason` as an object with the stable `code` (`not_permitted`, `not_confirmed`, `unavailable`, `no_project_file`, `stale`, `cancelled`, `too_little_material` or `failed`), `params` (for `failed` the error `code` as `{ "code": "IDX-501" }`, otherwise empty) and `text`, the sentence of the console in the language of the command (ADR 0162). Before ADR 0162 the reason was the bare code; the keys of the other fields are unchanged and the fields are now written in alphabetical order.

### `codeskimr level2 container <project> docker|podman|none` and `container-root <project> [--withdraw]`

The container runtime of level 2 (ADR 0138; the global switch `level2.runtime = "container"` only turns it on, and no language pack names a container image yet). The engine and the release of a root daemon are chosen **for each project**, not in a setting.

- `container <project> docker|podman|none` chooses the engine that runs the containers of the project, or with `none` forgets the choice. It is stored in the file of the project and, like the confirmation, bound to its source, location and branch: a project that is pointed elsewhere has no choice again. It asks nothing, because the engine alone allows nothing new. Without a choice no container run starts, and the run says so.
- `container-root <project>` releases a daemon that runs as root (the usual Docker Engine) for the containers of the project. It needs a terminal like `confirm`: it prints a warning, shows the name, location and branch, and starts only if the user types the name of the project. It needs a chosen engine and fails with `SEC-301` before the question without one. The release belongs to that engine and ends when another engine is chosen, when the choice is forgotten, when level 2 is taken back (`level2 revoke`, also from the browser) and when the source of the project changes. Rootless Docker, rootless Podman and Docker Desktop need no release.
- `container-root <project> --withdraw` takes the release back at once and asks nothing.

Only these commands write the choice (`tests/consent_origin.rs` checks the source). The level 2 section of the project page shows the engine and the release, greyed out, with the command as tooltip. The manual (de/en) describes the commands before the next release candidate.

## `codeskimr scope <project>`

Shows the scope of a project (ADR 0102): the languages and folders it leaves out of the scan, with the number of files per language and folder and the project files found in folders. `<project>` is the project id or the folder or Git URL, as for `export`. `--without-language`, `--with-language`, `--without-folder` and `--with-folder` (each may repeat) leave something out or take it back in; `--reset` takes everything back in first. Folders are paths relative to the project root. A change takes effect with the next scan. `--json` prints the answer of the command `scope.get` or `scope.set`. An invalid scope fails with `PRJ-103`. For an abapGit repository (`.abapgit.xml` in the project folder, ADR 0113) one more line gives the starting folder, the folder logic, the number of objects and packages and of source files; `--json` has the object types under `abapgit`.

## `codeskimr mcp-stats`

Shows what agents do with the MCP tools, added up from the MCP log (ADR 0239): the number of calls and sessions, the median number of calls per session, the share of failed calls, the size of all answers and a rough count of tokens (4 bytes make one token; it is a guide, never a bill), then one line per tool that was called (calls, failed, median and 95th percentile of the size of an answer, median duration), the tools of the server that nobody called, and the size of the tool list that every client reads once per session. A session is the run of calls of one client for one project with no pause longer than 5 minutes. `--client` and `--tool` narrow the calls down, `--since-days N` (N at least 1) keeps the calls of the last N days, `--errors-only` keeps the failed ones, under a tool with failed calls a line names their codes with the counts (`MCP-202 x 9`; `error_codes` in the JSON) and a line with the reason of the newest failed call (`last_reason` in the JSON, the words of the error without any quoted value), and `--json` prints the answer of the command `mcp_log.stats`. The command needs no project and shows no symbol, parameter or answer text, only counts and sizes. The log keeps 7 days and 10,000 calls by default (`[mcp_log]`, ADR 0131), and a call is missing if the log was off.

## `codeskimr mcp-functions get`

Shows which MCP tools agents may use (ADR 0295), one line per group with how many tools are on and the tools that are off. Without options it shows the switches of the app (the upper limit for every project); with `--project <folder>` the switches of that project, where a tool that the app switched off is marked. `--json` prints the answer of the commands `mcp_tools.app_get` and `mcp_tools.project_get`. The command only reads, and there is no `set` on purpose: a switch needs the proof of the UI (ADR 0295), so an agent or a script cannot change what agents may do. A person switches the tools in the app, in Settings > MCP > Functions and in the project settings. A folder that is no registered project is `PRJ-201`.

```
codeskimr mcp-functions get [--project <folder>] [--json]
```

## `codeskimr agent-setup`

```
codeskimr agent-setup [--project <folder>] [--tools core|all] [--json]
```

Prints the texts that set an agent up for a project (ADR 0248): the entry of the MCP server for the file `.mcp.json` (with the folder from `--project`, default the current folder, and `--tools core` if the agent should see only the short tool list of ADR 0241), a section of instructions for `CLAUDE.md` (first `get_context`, after the change `verify_change`, how to read `stale`, `verified` and `reliability`) and example hooks for `.claude/settings.json` (the hook runs on every machine that takes over that file, so adopt it as a team). The command writes no file and starts nothing; you copy the texts. `--json` prints the answer of the command `agent_setup.get`. It needs no scan.

## `codeskimr open`

```

```
codeskimr open [--no-browser [--print-url]]
```

Opens the UI of the running local server in the browser. It asks the server for a one-time launch code, writes it to a private launch file (mode 0600), prints `Launch file: …` and starts the system browser with it, then waits until the code is used or has expired and deletes the file. `--no-browser` does not start a browser. `--no-browser --print-url` (opt-in, ADR 0088) writes no launch file but prints one line, `http://127.0.0.1:<port>/#code=…`, for tools that cannot open `file://` pages (browser tests of an agent); it returns at once, and the code works once within `ui.launch_code_seconds`. The code is then in your terminal or log: use it only where nobody else reads the output. `--print-url` alone is refused with `CLI-101`. Without a running server it stops with `API-601`. Details: `docs/server.md`.

## `codeskimr serve`

```
codeskimr serve
```

Starts the local server (`docs/server.md`) on `127.0.0.1` and the port `server.port` (default 7421), prints `Listening on http://127.0.0.1:7421` and runs until Ctrl+C. There is no option for the address: the server never listens anywhere else (blueprint S-04, `API-102`). On the first start it creates the installation token in the keystore of the operating system; without a usable keystore it stops with `SEC-601`. A taken port is `API-301`.

## `codeskimr check`

```
codeskimr check [PATH ...] [--format text|json|markdown|sarif] [--json] [--markdown] [--include-known] [--strict]
codeskimr check --update-baseline
```

Runs the convention checks (`docs/conventions.md`) over the current folder, or over the files and folders named, relative to it. Nothing is stored and no scan is needed. The text output has two lines per finding (`path:line: CHK-104 message`, then the numbers), the files that were skipped, a summary and the rules that are not checked yet; `--format json` (or `--json`) prints one line with `files_checked`, `findings`, `unchecked`, `not_checked` and `not_checked_languages` (the languages and file counts behind the rules of `not_checked` that a pack does not count, #1852; lines are one-based). `--format markdown` (or `--markdown`) prints a head line and one bullet per new finding, for an issue or a comment; it is the text of the button "Copy as Markdown" of the screen "Conventions". `--format sarif` prints SARIF 2.1.0 (ADR 0159) for the code scanning of a code host: paths are relative to `%SRCROOT%`, the rules are sorted, and findings of the baseline come with `suppressions` of kind `external`. The options `--format`, `--json` and `--markdown` exclude each other. Every finding names its severity (ADR 0161): `severity` in the JSON (`error`, `warning` or `info`), a word before the code in the text (`warning CHK-106`, `note CHK-106`; an error has none), `error`, `warning` or `note` as `level` in SARIF, and a mark in front of a warning or note in the Markdown, which lists errors first. The severity of a rule is set in `conventions.warning_rules` and `conventions.info_rules`. The exit code is `1` if there is at least one finding of severity error or a named path matches no file, so CI can fail on it; warnings and notes are printed and do not fail the check, unless `--strict` counts warnings as errors for this run (it changes the exit code only, not the report).

Findings that the project has agreed to live with are listed in `.codeskimr-conventions-baseline.toml` in the project folder (ADR 0142). The check leaves them out and says how many it hid (`known` in the JSON); `--include-known` lists them after the new ones. `--update-baseline` checks the whole project, writes every finding it finds as the new baseline (the entries of fixed findings drop out) and exits with `0`; it cannot be combined with paths (`CLI-101`). A baseline that cannot be written gives `CFG-108`, one that is not valid `CFG-102`.

## `codeskimr codes`

```
codeskimr codes [<code>]
```

Without an argument it prints every active error code (retired ones, ADR 0078, are left out) with its message in the language of the user, one line each (`SRC-201  <message>`). With a code (any case, `src-201` works) it explains it: the message, the English developer description, the group, the severity, whether a retry can help and the version since which the code exists; a retired code says so. An id that is not registered fails with `CLI-101` and says so. The data come from the generated registry (`errors/error-codes.toml`), so the command knows no list of its own; nothing is read from disk and no scan is needed.

## `codeskimr export`

```
codeskimr export <project> --html <file>
```

Writes the explorer, the usages and the search of a scanned project into one self-contained HTML file, without source text (`docs/export.md`). `<project>` is a project id or the folder or Git URL it was scanned from. The export page is the built UI: it is part of the program, and a UI folder (`ui.dir`) that exists is read instead. If the program was built without the UI and there is no folder with the built export page (`npm run build` in `web/`), the command stops with `EXP-201`; a project with more references than `export.max_references` (default 600000) is refused with `EXP-502`, a second export of the same project at the same time with `EXP-501`; an unwritable file is `EXP-601`.

## `codeskimr symbols`, `usages`, `impact`, `context`, `unused`, `rules`, `modules`, `constants`, `similar` and `preview-rename`

```
codeskimr symbols <query> [--kind KIND] [--limit N] [--offset N] [--project ID|FOLDER] [--json]
codeskimr usages <symbol> [--direction incoming|outgoing] [--depth N] [--include-tests] [--limit N] [--offset N] [--project ID|FOLDER] [--json]
codeskimr path --from <symbol> --to <symbol> [--depth N] [--paths N] [--include-tests] [--project ID|FOLDER] [--json]
codeskimr impact <symbol> [--limit N] [--offset N] [--project ID|FOLDER] [--json]
codeskimr context <symbol> [--budget short|medium|long] [--project ID|FOLDER] [--json]
codeskimr unused [--kind all|types|functions] [--language ID] [--assessment likely|public|approximate] [--reason private|internal|public|approximate] [--include-tests] [--limit N] [--offset N] [--project ID|FOLDER] [--json]
codeskimr tests [--symbol SYMBOL] [--filter needs_test|not_reached|indirect|all] [--visibility VISIBILITY] [--language ID] [--only-checked] [--sort name|path|visibility|usages|state [--descending]] [--limit N] [--offset N] [--project ID|FOLDER] [--json]
codeskimr unused [--kind all|types|functions] [--language ID] [--assessment likely|public|approximate] [--reason private|internal|public|approximate|tested_only] [--include-tests] [--limit N] [--offset N] [--project ID|FOLDER] [--json]
codeskimr rules [--limit N] [--offset N] [--hold] [--explain] [--project ID|FOLDER] [--json]
codeskimr constants <query> [--limit N] [--offset N] [--project ID|FOLDER] [--json]
codeskimr similar <symbol> [--min-similarity PERCENT] [--limit N] [--offset N] [--project ID|FOLDER] [--json]
codeskimr similar --file <file> --language <id> [--min-similarity PERCENT] [--limit N] [--offset N] [--project ID|FOLDER] [--json]
codeskimr modules [--depth N] [--limit N] [--offset N] [--from MODULE --to MODULE] [--project ID|FOLDER] [--json]
codeskimr preview-rename <symbol> <new-name> [--limit N] [--offset N] [--project ID|FOLDER] [--json]
```

The questions of the MCP tools `search_symbols`, `find_usages`, `impact_of_change`, `get_context`, `find_unused`, `find_tests`, `check_rules`, `get_dependencies` with `level` `module` and `preview_rename` (`docs/mcp.md`), asked from the command line, for scripts, CI and agents without MCP (ADR 0099). The commands call the same tools with the same limits (`mcp.default_limit`, `mcp.max_limit`, `mcp.default_depth`, `mcp.max_depth`, `mcp.context_items_*`), so a script and an agent get the same answer. The commands with `--limit` also take `--offset N`, the rows to skip: the JSON answer names the `next_offset` of the following page, as the MCP tools do (ADR 0278). `<symbol>` is an id or a qualified name. The project is the one that was scanned from the current folder, or the one named with `--project` (an id, or the folder or Git URL it was scanned from).

- **`unused`.** Lists the symbols for which no usage was found, with the assessment and the reason (ADR 0101), without code in tests unless `--include-tests` is given. `--assessment` and `--reason` cut the list (both hold if both are given); the statistics screen offers the same choices in one list. The symbols that the `[[unused.ignore]]` list of the project file takes out are printed below the list with the reason of their entry; with `--json` they are `left_out`. A broken list fails with `CFG-101` or `CFG-102`. The counterpart in the UI is the tab "No usage found" of the statistics screen.
- **`tests`.** Says which tests reach a symbol and which code no test reaches (the tool `find_tests`, ADR 0218). With `--symbol` (an id or qualified name) it lists the tests that reach it, the nearest first, each with its distance in steps, whether the way is checked or assumed and the first call of the way. Without it it lists the code that no test reaches or reaches only indirectly (`--filter`, by default `needs_test`; `not_reached`, `indirect` and `all` are the other choices), with the totals above the list. `--visibility` and `--language` narrow the list, `--only-checked` counts only ways of certain references, `--sort` (with `--descending`) sorts the whole list before it is cut. A line says when the project was too large to count the reach. This is reachability in the call graph, not line coverage; the text and the JSON say so.
- **`rules`.** Judges the architecture rules of the project file (`docs/rules.md`, ADR 0104) against the newest snapshot: every rule with its violations, each with the referring symbol, the symbol it must not reach and the place of the reference (the first one in the text, all of them with `--json`). A violation that the baseline `.codeskimr-baseline.toml` has is known. For `rules`, `--limit` counts the violations per rule, so `--offset N` skips that many violations of every rule; the JSON answer names the `next_offset`, the text output only says that the list was cut. **The exit code is 1 only if there is a new violation**, so CI fails for new debt and stays green for known violations. A project file or baseline that cannot be read fails with `CFG-101` or `CFG-102` instead. Like `check`, the command reads the last snapshot, not the files as they are now. **`--hold`** holds the state instead of judging: it writes every current violation as known into `.codeskimr-baseline.toml` next to the project file, with today's date, and answers the day and the number of entries (`held_on`, `entries` with `--json`). It needs the right to manage and a folder project (`PRJ-101` otherwise), and it is the same as the button "Hold state" of the screen Rules. **`--explain`** lists every place of every violation under it, one per line (`path:line:column`), not only the first; `--json` has them all anyway. The layer rule (`CHK-103`) is the first rule of the answer if a layer limits what it may use.
- **`patterns`.** `codeskimr patterns [--pattern ID] [--certainty certain|probable] [--sort pattern|symbol|path|role|certainty [--descending]] [--limit N] [--offset N] [--project ID|FOLDER] [--json]` lists the design patterns the structure of the newest snapshot shows (the tool `find_patterns`, ADR 0152): per place the pattern, the symbol with its role, the file and the certainty. With `--sort` the places are sorted before the search is cut at 10,000 places (ADR 0205; text like in the browser (case and accents without weight, digits by their value), `pattern` by its id). It is an approximation and no quality mark; a closing line names the languages whose patterns are not judged and says if the list was cut.
- **`coupling`.** `codeskimr coupling [--min-shared N] [--hidden] [--limit N] [--offset N] [--project ID|FOLDER] [--json]` lists pairs of files that had other content in the same scans (the tool `find_change_coupling`, ADR 0220): per pair the two files, the shared scans, the coupling in percent and whether the code has a dependency between them; `--hidden` keeps only the pairs without one. A closing line names how many scans were read and skipped. Git is not read, and one scan can bundle several commits, so the answer is a hint and no proof.
- **`constants`.** Finds constants by name, so that a value is declared once (the tool `find_constants`): per constant the qualified name, the file and the declaration as written (the value usually shows), then the configuration and translation keys whose name contains the query. A closing line says if the key files were not looked at (that needs the right to read source and a project that is a folder); `--json` has `keys_searched`.
- **`similar`.** Answers "does this exist already?" (the tool `find_similar_code`): the functions of the newest snapshot that resemble a stored function (`<symbol>`, an id or qualified name) or a piece of code in a file (`--file`, with the id of its language pack in `--language`; ideally one complete function), the most similar first with the similarity in percent and the lines. `--min-similarity` (1 to 100) cuts the list. A symbol or file without enough code to compare, or a file that cannot be read, is `MCP-101`; `<symbol>` and `--file` exclude each other.
- **`modules`.** Shows the modules (namespaces) of the project as the tab "Modules" of the graph screen does (ADR 0108): per module the places in other modules that use it (`in`), the places in it that use other modules (`out`) and the stability `out / (in + out)` from 0 (many depend on it, it depends on little) to 1, then the cycles between modules with the dependencies that end them (the one with the fewest places first), the possible cycles (rings that only probable references close, with the dependencies that no certain reference shows; ADR 0250), the dependencies against the layering and the modules that stand out. `--depth N` merges the namespaces into their first N segments; `--limit N` cuts the list of modules (the most referenced first), never the cycles, violations and risks. `--from MODULE --to MODULE` (both or neither) list instead the places of that one dependency: file, line and the two symbols, at most `--limit` of them (the total is named); the modules are named as the table names them at the same `--depth`. The JSON is the answer of `get_dependencies` with `level` `module`; the counterpart in the UI is the tab "Modules". The command only reads: it does not fail a run because of a cycle (the rule `cycles = "deny"` of `docs/rules.md` does).
- **`preview-rename`.** Shows what a new name for a symbol would hit and changes nothing (ADR 0110): the places in the code that have to change (declarations and direct usages, verified by level 2 or not), the symbols that already have the new name in the same scope, and the lines of the project folder that hold the old name as text (documentation, configuration, strings) and that no place explains. It does not say whether the code compiles afterwards, and it does not see code outside the project. The text lines need the right to read source and a project that is a folder; otherwise the output says that they were not searched.
- **Newest scan, no hidden scan.** The commands read the last snapshot of the project; they never scan by themselves. If a project folder has files that changed, were added or went away since that scan, the answer says so: `"stale": true` in JSON, a closing line in the text. `stale` is `null` if that cannot be told: a Git source, which only a scan updates, or a folder that cannot be read. `null` never means "current"; only `false` does. To find out, the command hashes the files like a scan does, without parsing them.
- **`path`.** The shortest call path from one symbol to another (ADR 0217), the answer of the MCP tool `find_path` and of the command `symbols.path`: up to `--paths` paths (3 by default, at most 5), shortest first, each step with file, line, how the symbol is used (call, read, write or use of a type) and whether the resolver is sure about it. A path is as certain as its weakest step; presumed steps are followed and marked. `--depth` defaults to 8 and is held to 12. "No path found" only says that none is written in the code down to that depth; reflection, configuration and events form no edge. The counterpart in the UI is the tab "Path" of the dependencies screen.
- **Bridge uses.** `usages` and `impact` list the symbols that a bridge rule links to the symbol (`via_bridge` in `--json`) under the hits, with the rule and its contract, as "via bridge rules, declared by the project and not checked" (issue #998, ADR 0126). They have no line and no confidence, and "Nothing found." is not said if only they exist.
- **Text.** One line per hit; `context` shows the symbol, its callers, dependencies, files and notes under headings (a heading is left out when its list is empty). Texts that come from the project lose their control characters. A closing line says if the answer was cut or is preliminary (unchecked usages).
- **JSON.** The answer of the MCP tool with two more fields: `schema` (the version of the format, now `1`; it grows when a field changes its meaning or goes away) and `stale`. Nothing else is printed to standard output, no colours, no progress.
- **Failures.** With `--json` a failure is JSON on standard output, `{ "schema": 1, "error": { "code", "description", "params" } }` with the registered code (`MCP-202` for an unknown symbol, `PRJ-201` for a project that is not registered, `MCP-203` for one without a scan, `MCP-101` for an invalid argument), and the exit code is `1`. Without `--json` the failure is the usual `error[CODE]: text` on standard error. A usage error (an unknown option, a `--direction` or `--budget` outside the list) is exit code `2`.
- **UI.** The counterpart is the explorer, the search and the usages screen; `--json` is an exception of ADR 0092 whose counterpart is the REST interface.

## `codeskimr syntax-errors`

```
codeskimr syntax-errors [project] [--json]
```

Lists the files of the newest snapshot that the parser read with syntax errors (the ones the warning `PRS-103` counts, ADR 0122): path, language and lines, one per line, with the first problems of the file under it (`line:column`, and the token that is expected or the text that is unexpected); `--json` prints the answer of the REST command `scans.syntax_errors` (`files` with `path`, `language`, `loc`, `test`, `symbol`, the first symbol the file declares, and `problems`: up to 20 of `kind` `unexpected` or `missing`, one-based `line` and `column`, `detail` and `snippet`, the line of code; empty for a scan from before the places were stored) with `schema` and `stale`. `[project]` as for `scans`. The counterpart is the screen "Syntax errors". The command only reads the newest snapshot; it does not scan. A project without such a file prints "No file with syntax errors."

## `codeskimr db-sizes`

```
codeskimr db-sizes [project] [--json]
```

Shows how much room every table and index of the database file of a project takes (ADR 0125): the head says how much of the file the tables and indexes use, how much is free (the free list, pages that nothing uses) and the size of a page; then one line per table or index, the largest first (the kind is written as `table` or `index` in both languages, as in the JSON answer), with its size, how much of that is unused (free space inside its pages) and its cells (about its rows or entries). `--json` prints the answer of the REST command `projects.database_sizes` (`page_bytes`, `free_bytes`, `used_bytes` and `entries` with `name`, `kind`, `table`, `bytes`, `unused_bytes` and `cells`) with `schema` and `stale`. `[project]` as for `scans`. The command reads every page of the file (`SQLite` `dbstat`), so it takes minutes for a file of many gigabytes; it runs on a connection of its own and holds up neither a scan nor other queries. The read is one transaction: while it runs the write-ahead log cannot be checkpointed past its start, so a scan that writes meanwhile makes the log file grow; run the command when no scan is running. The counterpart in the UI is the button "Show storage usage" on the card "Database" of the project page, which opens a dialog with the same table (issue #923, gap 8 of ADR 0092); it is off while a scan runs.

## `codeskimr layers suggest`

```
codeskimr layers suggest [--max-layers N] [--write [--yes]] [--project ID|FOLDER] [--json]
```

Proposes layers from the dependencies the newest snapshot measured (ADR 0145), the same proposal as the window "Suggest layers" on the screen "Layers". The namespaces are the nodes of a graph; the dependencies that close a ring are set aside, every other namespace gets a level (0 if it uses nothing, else one more than the highest level it uses), and a level is a layer. If there are more levels than `--max-layers` (default `graph.suggest_max_layers`, 6), the two adjacent layers with the fewest references between them merge. The layers are named `layer-1` (the lowest, used by most) upwards; a namespace below another one follows the layer of the namespace above it, because a layer owns everything below its namespaces. The text lists the layers lowest first with what each may use, the dependencies against the layering (the set-aside ones and every one to a higher layer) with their number of references, and the namespaces that no dependency touches, which get no layer. `--json` prints `layers` (`name`, `namespaces`, `may_use`, `back_references`), `back_references`, `references`, `unplaced`, `followed_parent`, `toml` (the `[[layers]]` tables as text), `layers_exist` and `written`. Without `--write` nothing is written. `--write` replaces the `[[layers]]` tables of `.codeskimr.toml` with the proposal, including `may_use` (right `manage`, a folder project only: `PRJ-101` for a Git project); if the file has layers already, the command writes nothing and says so until it is run again with `--write --yes`. The layers apply from the next scan. A project that was never scanned is `MCP-203`. The counterpart in the UI is the button "Suggest from dependencies …" on the screen "Layers".

## `codeskimr retention`

```
codeskimr retention [project] [--recent N | --recent-default] [--json]
```

Shows or sets how many of the newest scans the log of a project keeps for the list "Last scans" (ADR 0155). No number limits the snapshots (ADR 0272): only a person deletes them, in the list of snapshots of the tab "Scan" (there is no console command for it). Without an option the command shows the number, where it comes from (the project's own or the default `scans.recent_count`) and the largest number that can be set. `--recent N` (1 or more) sets the number, `--recent-default` goes back to `scans.recent_count`; a number of 0 or above the limit (the larger of `scans.recent_max` and `scans.recent_count`) is `PRJ-105`. The number is stored in the file of the project, not in `.codeskimr.toml`. Saving deletes nothing; the next scan shortens the list. `--json` prints the answer of `retention.set_recent` (`recent`, `recent_own`, `recent_default`, `recent_max`, `warn_size_mb`) with `saved`. `[project]` as for `scans`. The counterpart in the UI is the button "Settings" on the tab "Scan" (section "Last scans and snapshots").

## `codeskimr compact`

```
codeskimr compact [project] [--json]
```

Shrinks the database file of a project (ADR 0133): the file is written anew without its free pages, the space that the deletion of old scans leaves behind. Before it touches the file the command checks that the disk has twice the used room of the file plus 1 GiB free; if not, it stops with `STO-502` and the file stays as it is. It prints the size before and after; `--json` prints the answer of the REST command `projects.compact` (`before_bytes`, `after_bytes`) with `schema` and `stale`. `[project]` as for `scans`. It needs the right to manage, takes minutes for a file of many gigabytes and stops with `PRJ-302` while a scan of the project runs (also one of another process), also when a scan of another program holds the scan lock of the project (issue #1610; the removal of a project takes the same lock) and with `STO-302` while something else holds the file. While it runs, the console writes a row into the job register (origin `terminal`, no snapshot) as the kind `compact` (the panel "Background processes" names it "Shrink file"), so a server or another console that starts a scan or a removal of the project is refused with `PRJ-302` instead of failing later with `STO-302`; the UI of a running server shows the project as being scanned in the console meanwhile. The row ends as finished, or as failed with the code (issue #963). The counterpart in the UI is the button "Shrink file" in the dialog of the room the tables take.

## `codeskimr bridges`

```
codeskimr bridges [project] [--json]
```

Lists the bridge rules of a project (ADR 0126, `[[bridges.rule]]` in `.codeskimr.toml`) and what each links in the newest snapshot: name, kind, contract and the number of links, then the first links of the rule (consumer, then provider, each with its file). A rule that matches too much links nothing and says so with `CFG-107`. `--json` prints the answer of the REST command `bridges.show` (`scanned`, `max_links` and `rules` with `name`, `kind`, `contract`, `reason`, `provider`, `consumer`, `links`, `code` and `sample`) with `schema` and `stale`; it is the same data as the MCP tool `get_bridges`. Before the first scan the rules are listed with no links (`scanned` is `false`). Before the first scan the text says so and lists the rules without a count. A project without rules prints a hint where they go. `[project]` as for `scans`. The command only reads; links are computed when asked and never stored.

## `codeskimr explain`

```
codeskimr explain <symbol> [--mode flow] [--project ID|FOLDER] [--json]
```

Shows how the code of a function, method or constructor runs, as an outline of its flow diagram (ADR 0158). `<symbol>` is the id or the qualified name of a symbol of the newest snapshot. Only the view `flow` exists so far; `pseudo` and `ai` follow with their own packages. The text prints the head (name, kind, language, lines), a warning if the file of the symbol changed since the scan (the check of the one file, as `stale` of `symbols.explain`) and then one line per node: its number, its kind (`start`, `step`, `decision`, `loop`, `try`, `return`, `throw`, `end`), its lines and the ways out of it (`true 3, false 7`; `back` leads to the head of a loop). The command needs the right to read source, which the console has. A symbol that is no function, method or constructor is `XPL-201`, a language without a flow description is `XPL-202`, a file that changed so that the lines no longer fit is `XPL-301`. `--json` prints the answer of the REST command `symbols.explain` (`docs/explain.md`) with `schema` and `stale`; the field `stale` is the one of the whole project in the console (ADR 0099) and replaces the one of the file, which only the text shows. The counterpart in the UI is the tab "Explanation" (package 4). There is no MCP tool for this command (ADR 0158).

## `codeskimr trace`

```
codeskimr trace --file <FILE|-> [--snapshot SCAN] [--language csharp|java] [--project ID|FOLDER] [--json]
```

Maps a pasted stack trace onto the symbols of a snapshot (ADR 0311): per frame the symbol, its file and lines and how sure the match is. Nothing is built or run. `--file` names the file that holds the trace; `-` reads the standard input (`dotnet run 2>&1 | codeskimr trace --file -`). At most 256 KiB are read; the rest is cut and the answer says so (`cut`). `--snapshot` is the number of a scan of `codeskimr scans` and defaults to the newest snapshot. `--language` is recognised from the text by default (`at ... in file:line N` is .NET, `at pkg.Type.method(File.java:N)` is Java); without a recognised frame the command fails with `TRC-101`, a text without any frame of the chosen language with `TRC-102`, a file that cannot be read with `TRC-103` and a request that takes more than five seconds with `TRC-501`.

Per frame the file and the line decide first: the end of the path of the trace is compared with the paths of the snapshot (the build machine has other folders; case is ignored only if exactly one file then fits; a tail that more than 50 files end with is ambiguous), and the innermost method, function, constructor or property that holds the line is the symbol. A frame without file and line is found by its qualified name, narrowed by the number and the types of its parameters. The status of a frame is `sure`, `probable` (the name fits but the line does not lie in the symbol because the file changed, or the line is the one of the class for a bridge method of the compiler), `choice` (several overloads fit, all are listed), `not_found` (code of the project that the snapshot does not hold) or `outside` (code of the framework or a library). The path of the trace is never opened and the text is neither stored nor logged. `--json` prints `snapshot`, `language`, `cut` and the `frames` with `index`, `name`, `status`, `basis` (`line`, `name` or `bridge`), `line`, `line_in_symbol`, `symbol` and `candidates`. The command works for C# and Java; other languages and an MCP tool follow later (ADR 0311).

## `codeskimr compare-symbols`

```
codeskimr compare-symbols <a> <b> [--ignore-whitespace] [--project ID|FOLDER] [--json]
```

Shows the code of two symbols, or of two places in files, side by side with the lines that differ (ADR 0154; `compare` is already the comparison of two snapshots). A side is the id of a symbol, a qualified name (the first symbol with that name if several have it; an unknown name is `MCP-202`) or `path:first-last` (`path:line` for one line): the lines of a file of the newest snapshot, which is what a finding of the convention check names. A place in a file the scan does not read (`.git`, an excluded folder, an ignored file) is refused like a missing file, `SRC-201`. The same side twice is `CMP-401`, lines a file does not have are `CMP-402`. The command needs the right to read source, which the console has.

The text prints the head with the number of lines only on the left, only on the right and changed, one line per side with its measured values, the similarity in percent (the measure of `CHK-102`, only for two symbols with stored fingerprints) and then the rows in two columns, marked with a space (equal), `-` (only left), `+` (only right) or `~` (changed). A side longer than `compare.max_lines` is shown without rows, and the text says so. `--ignore-whitespace` counts lines that differ only in white space as equal. `--json` prints the answer of the REST command `symbols.compare` with `schema` and `stale`. The counterpart in the UI is the button "Compare" at a symbol.

## `codeskimr drift`

```text
codeskimr drift [project] [--window DAYS] [--group scan|day|week] [--json]
```

Shows how the architecture develops from scan to scan (ADR 0219): the layer violations (new ones and known ones apart), the cycles between modules and the coupling (Ce, sum), as the numbers now, 30 days ago and 6 months ago with a verdict (better, worse, the same; lower is better), and the markers for a new program version and for changed layers, rules or baseline. Git is not read. A figure that could not be counted at a scan (no layers, the cycle rule is off) is a gap, never a zero, and the series starts with the first scan after the update that added the figures. `--window` limits the scans to the last days, `--group` puts the points together per scan (default), day or week (the last scan of each). `--json` prints the answer of the REST command `stats.drift` (the MCP tool is `get_drift`) with `series`, `markers` and `rows`. `[project]` as for `scans`.

## `codeskimr scans`, `snapshots`, `compare` and `change`

```
codeskimr scans [project] [--json]
codeskimr snapshots [project] [--json]
codeskimr compare [project] [--base BASE] [--target ID]... [FILTER] [--json]
codeskimr compare --metrics [--worse | --better] [--level LEVEL] [--metric NAME]... [--include-tests] [--json | --markdown]
codeskimr change [project] [--base BASE] [--target ID]... [FILTER] [--json | --markdown]

BASE: ID | tag:NAME | commit:HASH | branch:NAME

FILTER: [--match TEXT] [--cause added|changed|removed|moved] [--kind KIND] [--public] [--only-open] [--in-between]
```

The history of the scans and their comparison (ADR 0097, `docs/compare.md`). `[project]` is the first argument: an id, or the folder or Git URL the project was scanned from, or its display name from the project list (issue #1333; an existing folder that is registered wins over a name, and a folder that is not registered falls back to the name (issue #1366), a name is compared exactly first and then without regard to letter case, and one that fits several projects fails with `PRJ-106`; `main/sub` names the sub project `sub` of the main project `main`, ADR 0256); without it the project of the current folder. The same holds for `<project>` of the commands above and below that name a project.

The counterpart in the UI (ADR 0092) is the history of scans and the screen "Change" (#755, #758); `--json` has the REST commands `scans.list`, `scans.compare` and `scans.impact` as counterpart, `--markdown` the same answer rendered for a comment: the button "Copy as Markdown" of the screen "Change" asks the REST command `scans.impact_markdown`, which makes the text with the same function (`change_markdown`) and so copies exactly what `change --markdown` prints.

- **`scans`.** Lists the scans of the project that are kept, newest first, every scan as a row, also one that found nothing changed (0 files changed; it shows the id of the snapshot it confirmed, so rows can repeat an id), with the id of the snapshot (the number `--base` and `--target` take), the time (UTC), the kind, the number of files, the files that scan changed, the duration, the commit and the version of the program that made the scan. With `--json` the answer of the command `scans.list`.
- **`snapshots`** (ADR 0155). Lists the snapshots of the project that are kept, newest first, one line each: the id (the number `--base` and `--target` take), the time of the scan that wrote it (UTC), its kind, the number of files and symbols, the files that scan changed, how many scans confirmed it (found nothing changed), the commit, the branch and the tag (ADR 0263). Below each snapshot come its languages and the time of each step of saving. `--json` prints the answer of the REST command `snapshots.list` (the MCP tool is `list_snapshots`) with `schema` and `stale`. The number of snapshots that are kept is the one of `codeskimr retention`.
- **`compare`.** Compares two snapshots: the symbols that were added, removed, changed or moved, the new layer violations and cycles, and the critical symbols the difference touches. Without `--base` and `--target` the newest snapshot is the target and the scan before it the base; the base must not be newer than the target. `--target` can be given several times (ADR 0278): the snapshots form one target, every symbol that is in any of them counts, and the answer lists `in_between`, the symbols that only an older one of them has; `change` reads the usages as before, `--metrics` compares the combined target the same way. If the two newest snapshots found nothing changed in between, both name the same snapshot and the comparison is empty. With `--json` the answer of `scans.compare`; its `impact` is `null`.
- **Filter (`compare` and `change`, ADR 0117).** `--match TEXT` keeps the symbols whose qualified name contains the text (ignoring case), `--cause` the symbols to which that happened, `--kind` one kind of symbol (such as `method` or `class`), `--public` only those visible everywhere, and `--only-open` (with `change`) only the symbols with a place that no change touches, `--in-between` (with several `--target`, ADR 0278) only the symbols that an older one of the target snapshots alone has. The filter is applied before the lists are cut to `compare.max_symbols`, so it finds every hit and the totals are those of the hits. The layer changes and the critical symbols are not filtered. An unknown cause or kind is `API-101`. The UI counterpart is the filter row of the screen "Change", which sends the same filter to `scans.impact`.
- **`--base` (ADR 0263).** `--base` takes the id of a snapshot, or a state that a scan read: `tag:v1.0`, `commit:3fa9c21` (whole or the start of the hash, at least seven characters), `branch:main` or the name of a release, `release:v1.0.0` (ADR 0290). The newest scan that read that state gives the snapshot. A state no scan read is `CMP-403` (scan it first), a commit start that fits several commits is `CMP-404`. A tag or branch is matched whole. `--target` stays a snapshot id.
- **`change`.** The same comparison plus the impact: for every removed symbol and every symbol whose signature or visibility changed, its direct usages in the base scan, each _adapted_ (the symbol that holds it changed too) or _not touched_. The _not touched_ usages are the checklist; the text counts the sure and the probable ones apart (a probable one is often only a hit by name) and marks a probable usage in the list (issue #985, like the view "Change", issue #978); uses over a bridge rule are counted and listed apart ("via bridge, declared and not checked", with the rule and the contract; issue #998, ADR 0126). With `--json` the answer of `scans.impact` and of the MCP tool `impact_of_diff`. The name is `change`, not `impact`: `codeskimr impact <symbol>` is the question of the MCP tool `impact_of_change`.
- **`change --markdown`.** The same answer as `--json`, as Markdown for a comment on a pull request (for instance by a GitHub Action). The first line is exactly `<!-- codeskimr-change -->`, so a script finds and updates its own comment. Then come the numbers (changed symbols, of them public, usages sure and probable, not touched as sure and as probable), the checklist of the usages that were not touched (`- [ ] file:line kind of symbol (cause), in holder`, with the addition `(probable, often only the same name)` for a probable usage; a consumer over a bridge rule that was not touched is an item too: `- [ ] file of symbol (cause), in holder (via bridge rule name, declared, not checked)`), the new layer violations and cycles, the critical symbols the change touches, a line if the answer was cut, and the note on what the comparison does not see. The text follows the language of the command line. `--json` and `--markdown` exclude each other (usage error, exit code `2`).
- **`compare --metrics`** (ADR 0114). Lists the objects whose metrics got worse and those whose metrics got better between the two snapshots, the worst and the best first. `--level` is `module`, `type` or `member` (default). `--worse` or `--better` prints one list only; `--metric` (repeatable: `loc`, `cc`, `mi`, `ce`, `instability`) keeps only objects in which one of these moved; `--include-tests` looks at test code too. A move counts from the thresholds `compare.metric_*` of the configuration; moving across the bound of the rating is marked and ranks first. With `--json` the answer of `scans.metrics`, which always holds both lists. A metric that a level does not have is left out, without an error. `--markdown` (needs `--metrics`, not with `--json`) prints the lists as Markdown for a pull request comment, the same text as the button "Copy as Markdown" of the tab Metrics; with `--worse` or `--better` it holds one list only.
- **Limits.** The lists are cut to `compare.max_symbols` and the usages per symbol to `compare.max_usages`; the text and the Markdown say so, and `--json` gives `total` and `is_cut` for every list. Only direct usages are known: reflection, strings and other repositories are not seen, and every output says so.
- **Failures.** `CMP-201` (a named scan is not kept, or the project has fewer than two snapshots), `CMP-101` (the base snapshot is newer than the target snapshot), `CMP-301` (the scans used other naming rules: a full scan makes them comparable), `PRJ-201` (project not registered). The JSON is the same as the one of the other query commands (`schema`, `stale` which is `null` here, failure as `error`). The commands read the stored scans; they never scan by themselves.

## `codeskimr annotations` and `codeskimr alerts`

```
codeskimr annotations list <project> [--symbol NAME --symbol-kind KIND [--param TYPE]...] [--kind K] [--status S] [--limit N] [--offset N] [--json]
codeskimr annotations add <project> --symbol NAME --symbol-kind KIND --kind critical|note|task [--title T] [--text T] [--status S] [--due SECONDS] [--assignee NAME] [--json]
codeskimr annotations update <project> <id> [--symbol NAME --symbol-kind KIND] [--title T] [--text T] [--status S] [--due SECONDS] [--assignee NAME] [--clear-text] [--clear-due] [--clear-assignee] [--json]
codeskimr annotations remove <project> <id> [--json]
codeskimr alerts list <project> [--state open|dismissed] [--kind K]... [--limit N] [--offset N] [--json]
codeskimr alerts dismiss <project> <alert> [--json]
codeskimr alerts dismiss-all <project> [--kind K]... --yes [--json]
```

Notes, tasks and critical marks on symbols and the alerts of critical symbols that changed (ADR 0068). `<project>` is a project id or the folder or Git URL it was scanned from. The commands run the registered commands `annotations.*` and `alerts.*` as the local owner, so they answer the same as the REST routes (`docs/server.md`); `--json` prints that answer, otherwise one line per row in the language of the system. `--symbol` is a qualified name and `--symbol-kind` its kind label (`class`, `method`, ...); `--param` repeats for the parameter types of an overload. `dismiss-all` does nothing without `--yes` and ends with `API-101`. Lists are paged; the text says how to continue (`--offset`). Exit code 0, or 1 with the code on standard error. The parser is written by hand with the other commands; it is not generated from the registry.

## `codeskimr instructions list|get`

```
codeskimr instructions list <project> [--json]
codeskimr instructions get <project> <id> [--json]
```

The instructions for agents (ADR 0153). Importing files and exporting to `CLAUDE.md` or `AGENTS.md` (`instructions.import`, `instructions.export`, package 4) are not in the console either: they need the proof of the UI. They run the commands `instructions.list` and `instructions.get` as the local owner, so the owner sees every document and every proposal, including `own` text of agents. The console has **nothing that changes**: writing, approving, rejecting, deleting and the setting need the proof of the UI, which the console cannot give. This is the reverse of the principle of ADR 0092 (the UI can do what the console cannot) and an exception listed there and in `docs/ui.md`. Text of agents is printed without control characters.

## Global options

| Option                         | Environment               | Default                                                                                                                                                                                    |
| ------------------------------ | ------------------------- | ------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------ |
| `--data-dir <dir>`             | `CODESKIMR_DATA_DIR`      | `%LOCALAPPDATA%\codeskimr`, `~/Library/Application Support/codeskimr`, `$XDG_DATA_HOME/codeskimr` or `~/.local/share/codeskimr`                                                            |
| `--languages <dir>`            | `CODESKIMR_LANGUAGES_DIR` | `languages/` next to the executable, otherwise the packs built into the program (written to `languages/<id>/` in the data folder); a `languages/` folder in the current folder is not used |
| `--config <file>`              | `CODESKIMR_CONFIG`        | `config.toml` in `%APPDATA%\codeskimr`, `~/Library/Application Support/codeskimr` or `$XDG_CONFIG_HOME/codeskimr`                                                                          |
| `--set key=value` (repeatable) |                           |                                                                                                                                                                                            |

The data folder holds `codeskimr.db` and the Git cache `git/`. A config file named with the flag or the environment must exist (`CFG-102` otherwise); the default one is optional.

## Configuration chain

Blueprint section 14, in this order, later wins: the defaults of `config/default.toml`, the user config file, `.codeskimr.toml` in the scanned folder (a Git source reads the local project file of its project in the data folder `project-files/<project number>/`, never a file of the repository; ADR 0255), then `--set key=value` flags (`--set scan.excluded_folders=["a","b"]`; the value is TOML). Unknown keys and invalid values fail with `CFG-103` and `CFG-101`. The architecture layers of a project are set with `[[layers]]` tables (`name`, `namespaces` = qualified-name prefixes, `.` or `::` as separator; the first layer that owns a name wins; optional `may_use` = names of the layers it may depend on, missing means no limit, an empty list means none, an unknown name is `CFG-101`; optional `level` = the row of the layer in the pictures, a number from 1 up or `"side"` for the side lane, ADR 0280) in the project's `.codeskimr.toml`; they apply at the next scan (ADR 0031, this repository's own file is an example).

The package added two keys: `scan.parse_timeout_ms` (default 5000, `PRS-501` on expiry) and `scan.max_source_mb` (default 2048, `SRC-501` above it).

## Language of the texts

`CODESKIMR_LANG`, then `LC_ALL`, `LC_MESSAGES`, `LANG`: the first one that is set decides; a value starting with `de` selects German, everything else English. On Windows, where `LANG` is usually missing, set `CODESKIMR_LANG=de`.

## Exit codes

`0` success, `1` a command failed (`error[CODE]: text` on standard error) or `check` found violations, `2` invalid arguments (`CLI-101`, with the parser's explanation).

## Known limits

- References come from the level-1 resolver (`docs/references.md`).
- The language packs are read from a folder (see `--languages`); the packs built into the binary are used (and written to the data folder) only if no folder was named and no `languages/` folder with at least one `<language>/language.toml` lies next to the executable. A `languages/` folder in the current folder (for example in a scanned repository) is ignored.
- `Ctrl+C` ends the process; the server cancels a scan cleanly through `CancelToken` (`projects.cancel`, `docs/server.md`); the CLI does not, so the process just ends.
- A user config error that is not TOML syntax (unreadable file) is reported as `CFG-102`.

## Caller identity

Both commands run as the local owner of the installation (`crates/app/src/principal.rs`), who holds every permission, so nothing changes for the user. The scanner and the MCP tools check the permission they need (`scan`, `read`) before they do anything; a caller without it gets `AUTH-401`. See blueprint 10.1 and ADR 0019.
