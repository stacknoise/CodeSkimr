# 0155 – The tab "Scan" separates scans from snapshots

Amends: ADR 0093 (addendum 2026-11-27, the bound of the rows of `scan_log`, replaced by item 3), ADR 0133 (the words "state" and "Stand" and the card "Kept scans", changed by items 1 and 3; its decisions on the retention itself stand).

Status: accepted (approved by the product owner on 2026-12-01 in the thread "Scans-Ansicht neu gestalten": "Passt für mich"; layout mock 70, board 70a3, term "snapshot")

## Context

The tab "Scan" of the project page grew: status card, pipeline, performance targets, languages, files left out, syntax errors, scans of other programs, the retention card and one list of scans with a folded row of step times. It is hard to read, and it mixes two things under the word "scan":

- A **scan** is a run: it starts, takes time, is started by the UI, the console, the watch mode or an agent, and ends. A scan that finds nothing changed writes nothing (ADR 0093).
- What a scan leaves is a **stored result** of the whole project at one moment, which the code and the ADRs call a snapshot. Snapshots are what is kept (ADR 0133) and what is compared (ADR 0097). The screen said "state" for it (`scan-history-keep`: "3 states are kept"), the English texts "snapshot" in some places and "scan" in others, and the German "Abbild" was proposed and rejected.

The product owner wants two lists, "Last scans" and the stored snapshots, with a number for each that the user sets, details that fold open, and a comparison of snapshots, not of scans. The mocks are in `docs/mocks/ScansView.html` (mock 70).

## Decision

1. **Term.** The result of a scan is called **snapshot** (German and English texts, the product owner's choice on 2026-12-01). "State", "Stand", "Abbild" and "Momentaufnahme" are not used for it. A scan *creates* a snapshot when something changed and *confirms* the newest one when nothing did. Only snapshots are compared (the comparison already names snapshots, ADR 0097 addendum 2026-11-27; this ADR adds no addendum to ADR 0097). The Fluent keys keep their ids where they are in use; the texts change. Command ids, REST paths and error codes are not renamed.
2. **Two lists on the tab "Scan"** (mock 70a3, variant A; B and C were not chosen), under the status card with one split button:
   - "Last scans": the newest N runs, as `scan_log` rows (ADR 0093 addendum), with time, kind, duration, files changed, result ("confirmed snapshot 14" or "new snapshot 14") and who started it.
   - "Stored snapshots": every kept snapshot with time, commit, files changed, symbols, size, the number of scans that confirmed it. A row folds open to origin and languages, the time per step of saving (ADR 0133 steps, the folded row of the history today) and the scans that created or confirmed it. Two ticks select two snapshots for the comparison in the view "Change"; each row also has "Compare with current", off for the current snapshot with the reason as tooltip. Both lists sort and widen (`shared/table`), the tables are left aligned, and while a scan runs the compare buttons are off with the reason.
3. **The number of last scans is a parameter.** New setting `[scans] recent_count` (default 5, limit `scans.recent_max`, default 50), overridable per project in `project_settings` like the retention (ADR 0133, same card "Kept scans" with two numbers; the first for scans, the second for snapshots). The scan log keeps the newest `recent_count` rows plus the row of the scan that created each kept snapshot (that row is never dropped, so the detail of a snapshot stays complete); this replaces the bound "retention times retention plus one" of the ADR 0093 addendum. An invalid value (0 or above `scans.recent_max`) is the new error PRJ-105 (`project_recent_scans_invalid`, family PRJ next to PRJ-104, not retryable), registered in `errors/error-codes.toml` with its de and en texts and in the error catalogue of BLUEPRINT 17. The number of kept snapshots stays `snapshots.retention_count`.
4. **The kind of scan is one menu.** The three buttons "Scan again", "Stage 1 only" and "Full scan" (in the tab "Exact check" today) become the menu of the button "New scan": incremental (default), stage 1 only, full, each with one sentence. The three requests stay as they are; only the place changes. A scan of another program running, or a scan running here, switches the button off with the reason as tooltip.
5. **Scans of other programs** (ADR 0120) become a list of the tab between the status card and the lists, drawn like "Last scans" (same head with count, table and note box; not folded). Amended on 2026-12-02 at the request of the product owner; the first version folded it.
6. **Less on the first screen.** Pipeline, performance targets, languages and parse times move into a folded section "Performance" at the end of the tab. Files left out and syntax errors stay as notices when there are any.
7. **API.** `scans.list` keeps its answer for the list "Last scans" and takes the new limit. A new read command `snapshots.list` returns the kept snapshots with the fields of item 2 (including the step times that `scans.list` carries today for the written scan, so the UI no longer joins them). CLI `codeskimr snapshots`, MCP `list_snapshots` follow the registry (ADR 0092).

## Consequences

- One word per thing in the UI and the documentation; the manual, the screenshots of the manual and the e2e specs with manual pictures change (generate the images again).
- A small migration is not needed: `scan_log` and the snapshot rows hold everything; the bound on the log changes in code. A project that had more rows keeps them until the next scan prunes.
- **Blueprint places** (rule 9, label `blueprint-change`), changed by the packages named: 6.2 Storage, the retention paragraph and the list of settings (new `scans.recent_count`, `scans.recent_max`, per-project key `recent_count`; package 2); the error catalogue (PRJ-105; package 2); 10.2 CLI (`codeskimr snapshots`) and 10.4 MCP (tool `list_snapshots`, right `read`; package 3); the wording "snapshot" wherever the blueprint says "state" for this (package 1).
- `snapshots.list` gives the number of files and symbols instead of a size in bytes and no origin of the scan per snapshot (a size in bytes needs a costly measurement per snapshot, and the origin is stored only for the newest scan). The tab therefore shows the column "Size" as files and symbols or leaves it out, and the folded row shows no origin, until issue #1106 is decided.
- Work packages after approval: (1) texts and term in `locales/` de and en, manual; (2) `recent_count`, its bound on the log and its card; (3) `snapshots.list` with CLI and MCP; (4) the new tab with the two lists and the menu (frontend, mock 70a3); (5) the section "Scans of other programs" and the folded "Performance" section.
- Not part of this decision: deleting a single snapshot, comparing more than two, renaming the commands.

## Addendum 2026-12-02 (the list never shows more scans than set)

Decision of Anton of 2026-12-02: "Last scans" shows never more scans than the set number, whether or not a scan changed something. This replaces the exception of item 3 ("plus the row of the scan that created each kept snapshot") for the *list*; the snapshots stay as they are, with their own number (`snapshots.retention_count`).

- `scans.list` (UI, `codeskimr scans`, MCP) returns the newest `recent` scans only.
- The store still keeps the row of the scan that wrote each kept snapshot, because `snapshots.list` reads its duration, changed files, program version and step times from it; the row is not shown in the list of scans when it is older than the newest `recent`. No migration.
- Since the writer can be outside the list, `ScanOut` gets `wrote` (the scan wrote its snapshot, not confirmed it); the column "Result" no longer guesses it from the rows it sees.
- Changed texts: `scan-recent-hint`, `parameter-scans-recent-count`, the description of `retention.set_recent`, the manual (de, en), `docs/ui.md`, `docs/cli.md`, `docs/server.md`, `docs/storage.md`.
