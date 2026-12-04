# Error codes

Every failure CodeSkimr reports has a code of the form `PREFIX-CNN`, for example `SRC-401`. The prefix says where it happened, the first digit of the number says what kind it is:

| Digit | Class |
|---|---|
| `1` | invalid input |
| `2` | not found |
| `3` | conflict |
| `4` | not allowed (login, permission, token) |
| `5` | a limit was exceeded |
| `6` | an outside system failed (network, keystore, file system) |
| `9` | a bug; please report it |

## Where you see a code

![Details of an error with the button to copy them](../../screenshots/errors/details-kopieren-petrol.png)

- **Command line:** `error[SRC-401]: text` on standard error, in your language. Exit code 1 (2 for invalid arguments).
- **Browser:** the message of the screen, with the code in small type and a button "Copy details" that puts the code and the message on the clipboard, ready to paste into a report.
- **REST:** `{ "code": "API-401", "description": "…" }` with the matching HTTP status.
- **MCP:** a tool result with `isError: true` and `code`, `description` (English) and `params`.

The code never changes; the text can improve. Quote the code when you report a problem.

## The published catalogue

On the command line, `codeskimr codes` lists all codes with their messages, and `codeskimr codes SRC-401` explains one: message, developer description, group, severity, whether a retry can help and since which version it exists. The app has the same: under "Settings", "Show error codes" opens the list to look up, with a search, filters by severity and group and the explanation of each code.

The complete list of codes with name, severity, whether retrying helps, the version since which it exists and a description is generated from the registry `errors/error-codes.toml` and published in [`docs/error-codes.md`](../../error-codes.md). Do not edit it by hand.

## Codes you are likely to meet

| Code | Meaning | What to do |
|---|---|---|
| `APP-201` | the data folder cannot be created or opened | check the path and rights (`--data-dir`) |
| `APP-202` | the private file for starting the browser could not be created; also refused when its folder is a link or a junction, or when a folder above it belongs to another account (Windows; this can hit company profiles on network drives and folders on a second drive) | check the rights of the data folder; on Windows the log (`codeskimr.log`, event `launch_parent_refused`) names the refused folder: put the data folder with `--data-dir` in a place whose folders all belong to your own account; `codeskimr serve` and open the address by hand |
| `APP-601` | the system did not start a browser | open the address printed by `codeskimr serve` by hand |
| `APP-603` | the program could not start itself in the background or show its tray icon | start it with `--console` to stay in the window and look at the log in the data folder (`codeskimr.log`) |
| `APP-604` | the console window for the level 2 confirmation could not be started | copy the command the screen shows and run it in a terminal |
| `APP-602` | the language packs built into the program could not be written to the data folder | free space and check the rights of the data folder; a `languages/` folder next to the program (with at least one `<language>/language.toml`) is used instead ([Installation](installation.md#build)) |
| `PRJ-102` | the display name of a project is empty, has control or invisible characters or is longer than 80 characters | type a shorter name without line breaks |
| `PRJ-103` | the scope of a project names a folder that is not inside the project (empty, absolute, with a drive or with `..`), a language with an invalid name, or more entries than `scan.max_scope_entries` | give folders relative to the project folder, for example `docs` or `web/old` |
| `PRJ-104` | the number of scans a project keeps is 0 or above the limit (the larger of `snapshots.retention_max` and `snapshots.retention_count`) | choose a number from 1 up to the limit |
| `PRJ-105` | the number of last scans shown is 0 or above the limit (the larger of `scans.recent_max` and `scans.recent_count`) | choose a number from 1 up to the limit |
| `PRJ-106` | the display name given to a command belongs to several projects | give the id of one (the project list shows it) |
| `PRJ-101` | the source is no existing folder and no valid Git address, or the address contains secrets, blanks or starts with a dash, or the branch name is not valid, or the folder is relative | give an absolute path; take secrets out of the address ([Sources and credentials](sources-and-credentials.md)) |
| `PRJ-201` | no such project | add and scan it first |
| `JOB-101` | the scan of another program that you wanted to stop does not run any more, or an agent runs it | nothing to do, or end it in that program |
| `PRJ-302` | a scan of this project is already running (also when removing the project) | wait for it or cancel it |
| `PRJ-303` | the scan was cancelled, no new snapshot exists | start it again if needed |
| `PRJ-304` | a convention check of this project is already running (screen Conventions) | wait until it has ended |
| `PRJ-501` | as many scans run at the same time as allowed (4) | wait until one has ended |
| `PRJ-502` | the report of a scan (its level) could not be stored; the scan itself is stored | scan again; check the free space of the data folder |
| `SRC-201` | a source folder, a source file or a language pack folder does not exist or cannot be read | check the path and rights |
| `SRC-401`, `SEC-*` | login to a Git remote or the keystore failed | see [Sources and credentials](sources-and-credentials.md#problems) |
| `NET-601` | the browser sign-in of `credential login` did not finish | run it again |
| `CLI-103` | no secret could be read, or it was empty | pipe it in or type it at the prompt |
| `SRC-501` | the source or a file is too large | raise `scan.max_source_mb` or exclude folders (`scan.excluded_folders`) |
| `PRS-201` | no language pack for a file type | the files of that type are not analysed; install the pack |
| `PRS-103` | the parser read a file with syntax errors; symbols and usages after the error may be missing (warning only; the file stays in the result) | fix the syntax error and scan again |
| `PRS-104` | a `tsconfig.json` that decides which file an import in TypeScript names could not be read or is invalid; its aliases are ignored and those imports stay plain names; the scan goes on | repair the file (valid JSON, at most 1 MiB) and scan again |
| `PRS-501` | a file took too long to parse and was left out; the scan goes on | raise `scan.parse_timeout_ms` if the file is legitimate |
| `PRS-101` | a file is not valid UTF-8 or UTF-16 and is missing in the result; the scan goes on. If that holds for every file, the scan fails with this code | save the named file as UTF-8 |
| `PRS-102` | a file was gone or locked during the scan and was left out; the scan goes on | scan again once the file can be read |
| `PRJ-503` | the scan held more memory than `scan.max_memory_mb` (at most 70 % of the installed memory) and was stopped; no snapshot was written | exclude folders (`scan.excluded_folders`), lower `scan.max_candidates` or raise the limit in your own config file |
| `PRJ-504` | none of the languages of the project has a stage 2 | nothing to do: references stay stage 1 approximations; stage 2 can be switched on once a language is added that supports it |
| `RES-304` | a name reaches more symbols than `scan.max_candidates` and nothing narrows it down; the place was not assigned (warning only) | enable level 2 or raise `scan.max_candidates` (own config file) |
| `CFG-101`, `CFG-102`, `CFG-103` | invalid value, unreadable file, unknown key in the configuration | correct the setting named in the message |
| `CFG-104` | the file `.codeskimr.toml` could not be written when layers were saved in the UI | make the project folder writable, or write the `[[layers]]` tables by hand |
| `CFG-105` | level 2 is not enabled in the user configuration | put `[level2]` / `enabled = true` into your `config.toml`; CodeSkimr never does it for you |
| `CFG-106` | the file `.codeskimr.toml` was changed (by hand, by `git pull`) while a dialog of the UI was open, so saving was refused | reload the page and make the change again |
| `CFG-108` | the baseline file `.codeskimr-conventions-baseline.toml` could not be written by `codeskimr check --update-baseline` | make the project folder writable |
| `CFG-109` | the layers in `.codeskimr.toml` are an inline array (`layers = [ ... ]`), which the layer editor cannot replace | write them as `[[layers]]` tables or remove the array |
| `RES-*` | level 2 (indexers): tool missing or too old (`RES-201`), index too large, timeout, output or memory limit (`RES-501` to `RES-504`), indexer failed (`RES-601`), index corrupt (`RES-101`), too few occurrences map (`RES-302`); level 1 stays in every case | see [Language indexers](indexers.md#errors) |
| `SEC-301`, `SEC-403` | level 2 is not enabled and confirmed, or the caller may not confirm it | enable it and run `codeskimr level2 confirm <project>` in a terminal |
| `PRJ-303` | not an error: you cancelled the scan | start it again |
| `CMP-101` | the base of a comparison is not an older snapshot than its target | swap the two, or leave the choice out to compare the previous snapshot with the newest |
| `CMP-201` | a snapshot of the comparison does not exist or retention has removed it, or the project has only one snapshot | list the snapshots with `codeskimr scans` and pick two that are still kept |
| `CMP-301` | the two snapshots used different naming rules, so their symbols cannot be matched | run a full scan of the project and repeat the comparison |
| `API-301` | the port is taken | `--set server.port=…` |
| `API-401` | the installation token is missing or wrong | use `codeskimr open` for the browser |
| `API-402` | `Host` or `Origin` is not this server | open the UI at `http://127.0.0.1:<port>` or `localhost` |
| `API-601` | the command needs a running server | start `codeskimr serve` |
| `AUTH-401` | the caller lacks the permission | in single-user mode this should not happen; report it |
| `MCP-101` | invalid tool arguments; `params.detail` names the one | correct the call |
| `MCP-202` | symbol not found | take the id from `search_symbols` |
| `MCP-203` | the project has no snapshot | scan it |
| `MCP-501` | not an error: the result was cut to the limit | ask for less, or raise `limit` |
| `EXP-501` | an HTML export of this project is already running | wait until it has ended |
| `EXP-502` | the project has more references than `export.max_references` (default 600000) | raise the limit in your own config file (about 250 bytes per reference) or export a smaller project |
| `EXP-201`, `EXP-601` | the export page is missing, or the export file cannot be written | see [HTML export](export.md#errors) |
| `STO-501` | disk full | free space |
| `STO-502` | not enough free disk space to shrink the project file (the file stays as it is) | free space of about twice the used bytes of the file, then try again |
| `CLI-101` | invalid command-line arguments | see `codeskimr --help` |
| `*-901` | an unexpected internal error | report it with the code |

Convention findings (`CHK-101` to `CHK-105`) are results of `codeskimr check`, not failures of the program: a literal, a duplicate, a layer violation, a too long or too complex function ([`docs/conventions.md`](../../conventions.md)).
