# 0097 – Scan history, scan comparison and the view "Change"

Status: accepted (version 1.1 "Change and agent package" decided by the product owner on 2026-11-23, history variant A of mock 28 on 2026-11-26, mocks of 1.1 approved on 2026-11-26; carries out the snapshot comparison that ADR 0068 ("WP-103") and the roadmap row "later" of the blueprint left for after 1.0)

## Context

A snapshot is the scan state of a project; the last N are kept (`[snapshots] retention_count`, default 5, blueprint 6.2). Three things build on two of them: a list of the last scans with their duration (issues #711 and #725), the comparison of two scans (concept G1) and the view "Change" that shows what a difference hits (concept E1). ADR 0093 made a scan without changes write no snapshot, so the retained snapshots are exactly the scans that changed something. ADR 0068 already stores a content hash per type and member (token stream without whitespace and comments) and finds a symbol again by kind, qualified name and parameter types; the comparison reuses both and needs no new field per symbol. The concept is in the project folder (`entscheidungen/erweiterungen-nach-1-0.md`), the mocks are 28 a (history), 29 (comparison) and `erw-auswirkung` (impact).

## Options

1. Compare line by line with a text diff. Fast, but it finds neither removed nor renamed symbols, and those are the ones whose usages break.
2. Compare the symbols of two retained snapshots by the stable key of ADR 0068 and the stored content hash. No new field per symbol; limited to the retained snapshots.
3. Store a change record per scan. Answers any pair of scans without reading two snapshots, but doubles the writes of every scan and breaks with retention.

For the base of a comparison: (a) only retained snapshots, (b) also a Git branch or commit scanned into a temporary snapshot.

## Decision

Options 2 and (a). Details:

1. **History.** Two nullable columns on `snapshots` (migration 0025): `duration_ms` (wall time of the scan that wrote the snapshot, from the start of the discover stage to the commit) and `files_changed` (files of the scan that were new, changed or gone against the previous snapshot; none for the first scan). A snapshot written before the migration has neither; the screen shows a dash. A scan without changes (ADR 0093) writes no snapshot and leaves both values as they are, so the row shows the duration of the scan that wrote the snapshot next to the time of the last scan that confirmed it; the tab says so in its note. The list is the retained snapshots, newest first, with time, mode, duration, files and changed files, and no other limit than the retention (the tab says how many are kept). `ScanSummary` of the REST interface carries both fields.
2. **Identity.** Two symbols are the same symbol when kind, qualified name and parameter types are equal (the key of ADR 0068). Only types, callables, properties, fields, constants, events and enum members take part; namespaces, modules and parameters do not.
3. **Result of a comparison** (base = older, target = newer, both snapshots of one project):
   - *added*: key only in the target;
   - *removed*: key only in the base;
   - *changed*, with one or more reasons: `signature` (the signature text differs), `visibility` (differs; narrowing is marked), `content` (the content hash differs, nothing else);
   - *moved*: same key in another file. A moved symbol is not also listed as removed and added. A renamed symbol has another key and is removed and added.
   A symbol without a content hash (level 2 symbols, for instance) can be *changed* by `signature` or `visibility` only. Both snapshots must come from the same scan naming rules; otherwise the comparison fails with a retryable error that asks for a full scan (the naming rules are stored per snapshot already).
4. **Impact.** For every removed symbol and every symbol changed in `signature` or `visibility`, the direct usages in the **base** snapshot (the references that point at it) are listed with their confidence (sure, probable). A usage is *adapted* when the symbol it sits in is itself changed, moved or removed in the comparison, and *not touched* otherwise; the second group is the checklist. Changes in `content` only and added symbols are shown without a checklist (their usages cannot break by this change). Only direct usages are known: calls by reflection, in strings or from other repositories are not seen, and the view and every output say so. New layer violations and new cycles are those present in the target and not in the base (the layer graph is stored per snapshot); symbols marked critical (ADR 0068) are named when a change touches them.
5. **Choice of the two states.** The user picks two snapshots of the list or "previous" and "newest". A Git branch or commit as base (`--base main`) would need a scan of that state into a temporary snapshot; it is **not** part of this decision and becomes its own issue with its own ADR (it touches the retention, the clone and credentials).
6. **Surfaces** (one use case in `codeskimr_application`, four ways in, same JSON with `"schema": 1`):
   - registry commands `scans.list`, `scans.compare` and `scans.impact` (permission `read`);
   - CLI `codeskimr scans <project>`, `codeskimr compare <project> [--base <id>] [--target <id>]` and `codeskimr change <project> [--base <id>] [--target <id>]` (not `impact`: that name is `codeskimr impact <symbol>` of ADR 0099, the question of the MCP tool `impact_of_change`), each with `--json`; default base is the snapshot before the newest, default target the newest;
   - MCP `impact_of_diff` (the only new tool in this decision; the list grows by one, `get_context` of ADR 0099 adds another);
   - UI: the tab "Scan" gets the table of mock 28 a with the button "Compare with current"; a new screen "Change" (rail entry, mock 29 and `erw-auswirkung`) with the tabs "Impact" and "Comparison". Binding mocks: 28 a, 29 and `erw-auswirkung`; they are copied to `docs/mocks/` with the first UI package.
   Limits for the output (number of symbols, usages per symbol) come from `config/default.toml` (`compare.*`); the answers say when they are cut.
7. **Retention.** A comparison reads two retained snapshots; a snapshot that retention removed is not offered. A running comparison holds a read transaction like any other read and does not block a scan.
8. **Texts and codes.** Texts in German and English (Fluent). A new error group `CMP` (snapshot not found, different naming rules, base not older than the target) is registered with the package that uses it.
9. **No new dependency.**

## Consequences

- One change of the schema (migration 0025) and one use case serve the screen, the CLI and the agent. Trends and the live view (later) can reuse the comparison.
- "Changed" is exactly as good as the content hash: a change of a comment or of whitespace is none, a change of an unrelated line inside a method is one.
- The checklist "not touched" is exact to the symbol that holds the usage, not to the line. A usage in a method that changed for another reason counts as adapted; the view shows the line either way.
- A rename shows as removed and added, with or without a move; its usages reach the impact through *removed*.
- Work packages, in this order, each its own PR: (1) this ADR with the blueprint changes; (2) migration 0025, duration and changed files stored and shown in the tab "Scan" (#755, covers #711 and #725); (3) domain and application: comparison and impact, with storage reads (#756); (4) registry commands, REST, CLI and MCP (#757); (5) the screen "Change" with the mocks (#758); (6) documentation, manual and the acceptance on a real project (#759).

## Addendum 2026-11-26 (package 3)

Decisions made while building work package 3 (#756); they correct decisions 3, 4 and 8 above where they differ.

- **No rename detection.** The content hash contains the name of the symbol (`crates/adapters/parsing/src/content_hash.rs`), so a renamed symbol never has the same hash. A rename is *removed* and *added*; its usages reach the impact through *removed*. A second key without the name would be a decision of its own.
- **"Comparison cut" is a field, not a code.** The lists of the answer carry `total` and `is_cut()` (limits `compare.max_symbols`, `compare.max_usages`). A cut is no failure, so no code exists for it.
- **Codes of the group `CMP`.** `CMP-101` the base is not an older scan than the target (also the same scan twice); `CMP-201` a named snapshot is not retained, the project has fewer than two scans, or retention removed a scan while the comparison read it; `CMP-301` the two scans used different naming rules (retryable: a full scan makes them comparable; a scan without a record only matches another one without).
- **Type aliases do not take part**, as `SymbolKind::is_type()` does not count them.
- **`content` stands alone.** It is a reason only if signature and visibility are equal and both hashes exist and differ; a signature change alters the hash too and would only repeat itself.
- **Only symbols of origin syntax (level 1) are compared.** What only level 2 delivers is left out, so a scan with level 2 against one without reports no false signature change.

## Addendum 2026-11-27 (package 4)

- **Decision 1 corrected.** The REST interface has no type `ScanSummary`. Duration and changed files reach the surfaces through the registry command `scans.list` (one row per kept scan) and through the scan header of `scans.compare` and `scans.impact` (`duration_ms`, `files_changed`); the command line and the screen "Scan" read the same fields.

## Addendum 2026-11-27 (every scan is a row)

- **The history lists scans, not snapshots** (ADR 0093, addendum of the same day). `scans.list` and the scan header of the comparison carry `scan` besides `snapshot`; a scan without changes is a row with `files_changed` 0 that names the snapshot it confirmed. `CMP-101` no longer fires for the same snapshot twice: the answer is empty and the screen says nothing changed. This corrects the "also the same scan twice" in the addendum of package 3 for scans of the same snapshot.

## Addendum 2026-11-27 (button "Copy as Markdown")

- **Registry command `scans.impact_markdown`** (permission `read`) belongs to decision 6. It builds the answer like `scans.impact` and renders it with the same function as `codeskimr change --markdown`; its answer is `{ "markdown" }`. It is the counterpart of `--markdown` in the UI (ADR 0092), so `--markdown` is no longer an exception there.


## Addendum 2026-11-27 (long lists and filter in the view "Change")

- **The two lists scroll on their own.** In both tabs the list of the symbols and (tab "Impact") the panel of the usages use the height down to the window bottom with a scrollbar each; the page keeps its size, the head of the table stays at the top. Long names and signatures in the tab "Comparison" are cut with an ellipsis and have the full text as tooltip.
- **Both lists sort by a press on a column head and have width handles** (`shared/table`); the sort works after the filter and the selection stays. Default: the order of the answer.
- **One filter row for both tabs** (search in the qualified name, kind of change, kind of symbol, only public, only with open places; the last is greyed out with a tooltip in "Comparison", which has no checklist). It works on the client on the listed symbols; the count says "N of M", and "N of M listed (T in all)" if `compare.max_symbols` cut a list. If the selected row is filtered out, the first row that is left is selected. Console counterpart: `--json` with `jq` (`docs/cli.md`); filters on the server before the cut are a follow-up, not part of this decision. Mocks `ChangeImpact.html` and `ChangeCompare.html` show the row and the scroll boxes.

## Addendum 2026-11-27 (time per step of saving)

- **The scan keeps how long each step of writing the snapshot took.** On a large project one step of the write takes minutes (vscode-main: dropping old snapshots, building the reference indexes), and until now only the log (`persist_step`) said which. The new table `scan_steps` (schema version 27, `docs/storage.md`) holds one row per step of `PersistStep` for the scan that wrote the snapshot; a scan without a change has none. `scans.list` and `codeskimr scans --json` carry them as `steps` (`step`, `duration_ms`); `codeskimr scans` prints one line per scan; the UI folds a list under the stage "Save" of the Pipeline card and under the list of the last scans (decision 6: what the console shows, the UI shows).

## Addendum 2026-12-11 (the state of the configuration files does not block a comparison)

- **`CMP-301` ignores `module_configs=`.** The naming record of a scan holds the state of the `tsconfig.json` files so that a scan analyses the imports again after one changed (ADR 0146). It does not change the qualified name of any symbol, so a comparison no longer refuses two snapshots because it differs (two full snapshots of one program version, 18 minutes apart, were refused). All other parts still must be equal. When the comparison refuses, the log line `naming_rules_differ` names the parts that are only in the base and only in the target.
