# 0303 – The convention step after a scan keeps small check data per file, so a scan neither parses the files twice nor checks unchanged files again

Status: accepted by the product owner on 2026-12-28 (issue #1842; follow-up of ADR 0189 point 5)

## Context

ADR 0189 point 5 lets the convention check run after every scan that changed something, to store four counts and the places of the new findings. The step reads and analyses every file of the folder a second time. Measured on 2026-12-27 on the generated 100k line corpus of the benchmark `scan/full_100k_loc` (release build, 4 cores, the same speed as the CI runner within 7 %):

- A full scan takes 2.55 s. The step takes 1.65 s of it; without the step the scan takes about 0.9 s, inside the budget of 1 s (`full_100k_loc_ms`).
- The step analysed the files one after the other. On all cores it takes 0.40 s (the analysis is nearly all of it, the rules take 10 ms), and the scan 1.3 s.
- A rescan with one changed file (`rescan/one_file_100k_loc`, budget 300 ms) took 1.78 s on the runner, because the step checks the whole project whatever changed. On all cores it would take about 0.55 s.

The nightly benchmark therefore fails on three budgets (`scan/full_100k_loc`, `rescan/one_file_100k_loc`, `scan_compare/impact_20k`); base and change are equally slow, so it is no regression of a commit but a cost that the budgets never saw. Budgets and tolerance stay as they are (ADR 0165). Running the files on all cores (no ADR needed) is built first and removes 1.25 s of the 1.65 s. The rest needs a different design, which this ADR proposes.

## Options

1. **Leave the step as it is on all cores.** First scan 1.3 s, rescan about 0.55 s: both stay over the budget.
2. **Run the step after the scan, in the background.** The measurement would look better, but the work stays and a command line scan still waits for it. It moves the cost out of the measurement and does not remove it. Rejected.
3. **Keep small check data per file** (this ADR): the analyze stage derives from the facts it holds anyway what the rules need, the scan stores it with the file, and the step evaluates the rules over the stored data of all files.

## Decision

Option 3.

1. **What is kept.** For every analysed file, the callables the check sees (the data of `Callable`: place, lines, cognitive complexity, parameters, literals and their lines, the marks of a constructor and of a plain mapping) and the marker of a reasoned exemption that the check reads from the source today (ADR 0070, ADR 0150). The fingerprints are not copied: the similarity index of the snapshot holds them already.
2. **Where it is computed.** In the analyze stage, from the facts of the file that the worker holds, with the names the check uses now (no package prefix and no starting folder, so every place and every baseline entry keeps its name). Nothing but these small results lives on until the step; the facts are not held.
3. **Where it is stored.** A table `file_check_data` (one row per project, path and content hash, a block of the callables; snapshots share the rows), with a key made of the version of the program and the settings the analysis depends on (exempt calls, allowed literals, the similarity parameters). A row whose key does not match is not used.
4. **What the step does.** It reads the rows of the files of the snapshot, takes the data of the files it analysed in this scan from memory, and evaluates only the rules: length, complexity, parameters, literals, duplicates across all files, the filters for test files and folders, the baseline. A file without a row of the right key is analysed as today, so the result is always the one a full check gives.
5. **Settings changes.** The rules and limits are not part of the stored data, so a change of `.codeskimr.toml` or of the baseline takes effect at once in the step, also for files that did not change. (Today a scan that found nothing changed copies the counts and shows a change of the settings only from the next scan that changes a file; that stays, because the copy is cheaper than any check.)
6. **A test** compares, on a corpus with all kinds of findings, the figures of the step with those of a full `ConventionChecker` run: after a full scan, after a rescan of one changed file, after a changed setting, after a changed program version (key mismatch), and with a missing row.

## Consequences

Measured on 2026-12-27 on the benchmark corpus (100k lines, 400 files; 11,600 callables, 89,600 fingerprint entries) with throwaway code that is not part of any pull request. What was measured is the pieces; the whole design was not built, so the totals below are sums of measured pieces and an estimate for the rest.

- **Pieces measured.** Deriving the data of all callables from the facts: 4 ms for the whole corpus. Writing 400 blocks of about 2.3 KB (0.9 MB) into SQLite: 2 ms; reading them back: 1 ms. Reading the 89,600 stored fingerprint rows of the snapshot (needed for the duplicate rule over unchanged files): 58 ms in a Python reader that creates an object per row, so an estimate of 15 to 25 ms in the program. The rules over all callables: 10 ms (seen in the check today).
- **First scan (estimated from those pieces).** 1.3 s falls to about 0.93 to 0.96 s here (0.9 s without the step plus deriving, writing and evaluating). The CI runner is about 7 % slower, so it would sit at 0.99 to 1.03 s: at the edge of the budget of 1 s, possibly a little over. If a prototype shows that, the figures go to the product owner before anything else changes.
- **Rescan with one changed file (estimated).** 0.55 s (parallel only) falls to about 0.2 s (0.13 s without the step, plus reading the blocks and the fingerprints and evaluating); budget 300 ms.
- **Size of the project database.** One block holds about 80 bytes per callable: 0.9 MB for the corpus, which is dense in small functions (116 callables per 1,000 lines) and whose database is 15 MB, so 6 % if every snapshot keeps its own copy. To keep that down, a block is **not** stored per snapshot but per project, file path and content hash together with the key of point 3: an unchanged file shares its block with every snapshot, and only a changed file adds one. The blocks that no stored snapshot uses any more are removed by the sweep of ADR 0179. The database then grows by about one copy for the project plus the blocks of changed files (a real project has 40 to 70 callables per 1,000 lines, so about 3 to 6 bytes per line of code).
- **Memory.** A few hundred bytes per callable until the step, and the fingerprints of the functions of the files analysed in this scan (about 16 bytes per entry); the facts are not held.
- **First scan after the update.** It is no full scan and nothing is asked of the user: files without a row are analysed as today in that one step, and every following scan uses the rows. The scan after the update costs what it costs today.
- **Baselines stay valid.** The check names its places exactly as before (point 2), so no entry of an existing baseline and no stored place of a finding changes. The test of point 6 compares the places, not only the counts.
- A migration is needed (next free number at the time of building; the schema version counts the entries, new migrations go last). Older builds stop with `SchemaTooNew` on such a file, as with every migration.
- `scan_compare/impact_20k` (279 ms against 250 ms) has a different cause and is not touched here.
- The costs are written to ADR 0189 point 5 as a note that points here.

## Addendum 2026-12-28: the names of the check

Point 2 says the data carries the names the check uses now. The check does not name symbols like the scan: it asks for no package and no starting folder, so a Rust file in a workspace package and an ABAP file in a package have other names there (`crates::domain::access::Item` against `demo_domain::access::Item`). The names cannot be turned back from the names of the scan, and a second extraction of the symbols would cost about 15 % of the analysis time (measured: 0.55 s of 3.6 s of CPU time on the 100k line corpus, so about 0.14 s of wall time on four cores), which would take the first scan over the budget.

The analyzer therefore makes both names in one pass. The code that composes a name (the module, the file symbol, the members, the blocks that name a type) composes the name of the check in step with the name of the scan, from the same parts and with the package and the starting folder that the check uses. `FileFacts.check_names` holds them beside `symbols`, parallel to it; it is empty when the two are the same (every language but Rust in a package and ABAP with a starting folder, files directly in it included); otherwise it is as long as `symbols`. The step that reads the data checks the length and falls back to the names of `symbols` if it does not fit. A test compares them with the names of an analysis made as the check makes it, for Rust with packages (several kinds of file and symbol) and for ABAP with starting folders; this change alters no name of the scan and no behaviour.
