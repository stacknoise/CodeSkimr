# Benchmarks

Benchmarks implement blueprint 16.1 and 17.1. The harness is `tools/bench` (crate `codeskimr_bench`), the CI check runs every night on `main` (`bench-nightly.yml`, ADR 0165); the job `bench` of `ci.yml` is skipped in pull requests and runs on request (budgets only).

## How the check works

1. The `bench` job measures the **base commit** (at night: the last commit that is a day old; a start on request of `ci.yml` has no base and checks only the budgets, start `bench-nightly` for the comparison) and the **change** with `criterion` on the same runner (`tools/bench/ci.sh`). The two sides alternate benchmark target by benchmark target, so a slow phase of the runner hits both sides alike.
2. `bench-check` compares the medians per benchmark. A benchmark that is slower than `regression_tolerance_percent` (`config/default.toml`, 10 %) fails the job.
3. Benchmarks listed in `tools/bench/budgets.toml` are also checked against their absolute budget from `[budgets]` in `config/default.toml`.
4. A benchmark without a base measurement (new benchmark, or the base has no harness yet) is reported and does not fail.

No absolute numbers are stored in the repository: shared CI runners differ too much from machine to machine, so a stored baseline would raise false alarms. Comparing two runs on the same runner removes that difference.

## Reference machine (O-06)

Decided on 2026-11-13 (ADR 0014): the reference is the CI runner itself, compared against the base commit (A/B). `tools/bench/machine.toml` records this and the class of the developer laptop the budgets are meant for.
Absolute budgets on the shared runner are a coarse upper bound. Precise absolute numbers (for example for the acceptance of a milestone) are measured by hand on a mid-range laptop.
If runs turn out too noisy, the options are a longer measurement time or instruction counting (`iai-callgrind`); both need a new decision.

## Running locally

```sh
# run and compare against the current commit as base (no base harness: budgets only)
tools/bench/ci.sh HEAD

# only run the benchmarks
cargo bench -p codeskimr_bench
```

A failed comparison is measured again before the job fails, because one run on a shared runner can be an outlier. If the second comparison fails too, a third run follows (base first again), because noise on a shared runner is not always independent between two runs (issue #456); the job fails only if the best medians of all three runs still break a limit. The second run is a full run of both sides with the order reversed (change first, then base), so an effect of the order does not stay in both runs; `bench-check` then takes the best (lowest) median of each benchmark and side over all runs so far (`--criterion-dir` may be given more than once). Noise only ever makes a run slower, so the best median is the closest to the true value; the tolerance and the budgets stay as they are, and a real regression is slower in every run and still fails. Results of earlier runs (for example from the build cache) are deleted first, and an error while reading results always fails the check; only `--no-base` (the base commit has no harness yet) skips the comparison.

`ci.sh` needs Linux or macOS with bash. On Windows use Git Bash or WSL, or run `cargo bench -p codeskimr_bench` directly.

## Adding a benchmark

1. Add a function to `tools/bench/benches/domain.rs` or a new file in `benches/` (register it in `tools/bench/Cargo.toml` with `harness = false`; `ci.sh` runs every benchmark of the crate).
2. Name it `group/name` through `benchmark_group`; the id is the directory below `target/criterion`.
3. When it measures a budgeted interaction of blueprint 16.1, add `"group/name" = "<budget key>"` to `tools/bench/budgets.toml`.

## Scan benchmark

`scan/full_100k_loc` (`benches/scan.rs`) builds the release binary, generates a corpus of 400 Rust files (about 100k lines, no duplicate names) and takes the scan time that `codeskimr scan --json` reports for it with a fresh database (starting the process has the cold start budget; the reported time leaves out the loading of the language packs, ADR 0059, which `pack_load/rust_and_csharp` measures), against `full_scan_100k_loc_ms`. The corpus is generated so that it is the same everywhere and does not multiply references through equal names. Find the slow stage of a scan with `CODESKIMR_LOG=info`: every pipeline stage logs its duration (`stage` and `elapsed_ms`). Level 2 logs the number of workspaces of an indexer (`level2_workspaces`) and, per workspace, the time of the indexer run, of the import and of the storing (`level2_workspace_done` with `run_ms`, `import_ms` and `store_ms`).

`scan/full_100k_loc_c` and `scan/full_100k_loc_cpp` (same file) do the same for generated corpora of 400 C and 400 C++ files (about 100k lines; the functions call shared names in other files, the C++ files hold classes in namespaces). They are not tied to a budget in `budgets.toml` yet, like the C# corpus; measured on 2026-12-04 in a 16 GB cloud container: Rust 558 ms, C 812 ms, C++ 929 ms against the 1 s of `full_scan_100k_loc_ms`, the first two numbers before and after the new source preparation of the C family being within noise (832 and 950 ms before).

`rescan/one_file_100k_loc` (`benches/rescan.rs`) starts `codeskimr scan --watch` on the same corpus, appends a line to one file and takes the time that watch mode reports for the rescan ("scanned again in N ms"), against `incremental_rescan_ms`. The first rescans fill the retention of snapshots, so the measured ones also prune the oldest snapshot. A rescan writes only what changed (ADR 0032); what is left is discovery, the rebuild of the read models and the prune, each visible with `CODESKIMR_LOG=info`.

`pack_load/rust_and_csharp` (`benches/pack_load.rs`, issue #426) scans a folder with one Rust and one C# file with a fresh database and takes `pack_load_seconds` from `codeskimr scan --json`: the time the process spent loading language packs, which `seconds` leaves out (ADR 0059; with several packs loading at the same time it counts once). C# has the longest pack. It is checked against `pack_load_ms` (1,500 ms, ADR 0063; measured 0.8 to 0.9 s on a 4 core container on 2026-11-15, `main` at 2312740), because the cold start budget (blueprint 16.1) ends before the first scan and the pack load is no part of "Scanned in"; a regression against the base commit fails like for every benchmark. The budget covers these two packs in isolation (C# is the longest pack). A project with many languages loads more packs while it parses, and that takes longer (CodeSkimr itself: eight packs, 2.1 s of load time in a scan of 1.5 s, issue #465); that case is reported, not budgeted.

`git_scan/first_100k_loc` and `git_scan/update_100k_loc` (`benches/git_scan.rs`) scan the same corpus as a Git source (issue #36). The benchmark commits the corpus to a local repository, serves it with `git daemon` on the loopback interface (`file://` addresses are accepted as Git sources as well, issue #388; the benchmark uses the daemon so that clone and update go through the network transport, and it needs the `git` command line tool) and runs `codeskimr scan git://127.0.0.1:<port>/... --branch main`. `first` scans with an empty cache and database (clone and scan). `update` first commits a line to one file and then scans again with the cache and database of the earlier scan (update of the clone and scan). Both have no absolute budget; the A/B comparison against the base commit tells whether a change to the Git source made them slower or faster. The fetch stage shows in `CODESKIMR_LOG=info` (`stage="fetch"`). The benchmark is meant for Linux (the CI runner): stopping the daemon on Windows would stop only the `git` wrapper process. The scan of the CLI is always a full scan, so the update does not benefit from unchanged files, only from what the fetch itself saves. Since the update (#36) takes over the Git data of the old copy and fetches only the new commits, the saving shows most with a slow connection; against the local daemon it is small (about 1.0 s to 0.9 s on the development machine), because the data never crosses a network.

## Output of the tools

Format strings and error messages of `tools/` are exempt from the no-literals rule (ADR 0014); values still live in `consts.rs`.

## Quick search and duplicate check

`search/typed_1` (`crates/adapters/storage/benches/search.rs`) runs the query behind `search.query` on a snapshot with 20,000 symbols, for the first character of a query: it matches the most symbols and is the slowest keystroke. It is checked against `search_keystroke_ms`. The store benchmarks share their snapshot builder (`benches/common`).

`type_switch/explorer_symbol` (`crates/adapters/storage/benches/type_switch.rs`) reads one type as `explorer.symbol` does, on a snapshot with 20,000 symbols in types of 20: the symbol card (`CodeIndex::symbol_card`: symbol, file, language and metrics, without the member list and the same-name count) and the rows of the member table. It is checked against `explorer_switch_ms`. Before issue #492 the command used the full lookup, whose same-name count scans every symbol of the snapshot (no index on the qualified name), once for the type and once for each enclosing symbol of the breadcrumb: 4.5 ms against 0.18 ms for the store part on this snapshot, and the cost grows with the size of the project.

`alerts/step_100_critical` (`crates/adapters/storage/benches/alerts.rs`, ADR 0068) runs the alert step on a snapshot with 20,000 symbols and their content hashes and 100 critical annotations that did not change: what every save of a watched project pays after the snapshot is written. It is checked against `incremental_rescan_ms` (300 ms per saved file, and the 10 % of a scan the ADR asks for stay far below that); it takes about 1 ms. The targets are found through the index `symbols_by_name`; before it, the same step took about 80 ms because every lookup passed over all symbols. `alerts/step_50_vanished` adds 50 more critical annotations whose symbols the newest snapshot lacks, with 50,000 names written in its files: for each of them the step looks for symbols of the same simple name and counts the names that still point at it, on every scan while the alert is open. Without indexes on `symbol_rows.name` and `pending_references.target` that took about 450 ms (over the budget); with them about 2 ms. The indexes are made by the step itself the first time a project has a critical annotation (`ENSURE_STATE_INDEXES`), not by the migration: made with the schema they made `scan/full_100k_loc` and `git_scan/update_100k_loc` about 10 to 15 % slower on the CI runner (the persist stage of the 100k lines corpus took about 330 ms against 280 ms without them, and the token hashes added about 4 % to the analyze stage, within the noise; the two sides were measured alternately on one machine). Without the indexes the persist stage is as fast as before, and the hashes are collected in one buffer per symbol (one call to BLAKE3 per symbol, not per token) and the kinds of nodes are looked up once per kind. Making the three indexes on a snapshot with 20,000 symbols and 50,000 names is a one-off of some 30 ms, paid by the first scan after the first critical annotation. `rescan/one_file_100k_loc` runs the step too (without annotations it is two cheap statements).

`similar/pairs_boilerplate_5k` (`benches/similar.rs`) runs `similar_pairs` over 5,000 bodies that all start with the same boilerplate, so some hashes have 5,000 owners. Without `conventions.duplicate_max_owners` this takes minutes (it grows with the square of the owners); with the default of 50 it takes about 20 ms. It has no absolute budget, a regression against the base fails like for every benchmark.

## Energy proxy

Blueprint 16.2 asks for CPU time per scan next to wall time. criterion measures wall time only, so `scan --json` reports `cpu_seconds` (the CPU time of all threads of the scan, from the operating system) next to `seconds`. `scan/full_100k_loc` writes the median of its CPU times to `cpu.json` beside its criterion results, and `bench-check` prints it under "CPU time per benchmark". It is a report; there is no budget for it. `scan --json` also carries `stages`, how long fetch, discover, analyze, resolve, measure and persist took in seconds (the console prints them as one line, "Steps: …"), so that a slow scan can be traced to its stage. The parse time of a language in the scan screen is the sum over all analysis threads, not the time of the clock; `cpu_seconds` next to `seconds` tells how parallel a scan was. The rescan benchmark has no CPU figure, because watch mode does not report one.

The number of analysis threads is `scan.max_workers` (0 means one per core). Language packs are loaded on at most one thread per core. Reducing the threads on battery power or with a hidden window needs the power state of the device, which std does not offer; it stays open in issue #141.

## Statistics benchmark

`statistics/overview` (`crates/adapters/storage/benches/statistics.rs`, issue #638, ADR 0121) asks the store the questions of one `stats.overview` (four cards, the counts of the unused symbols, the sums) on a graph of 20,000 symbols and 100,000 references, from the numbers the scan counted (ADR 0091), against `statistics_overview_ms` (20 ms). Measured on 2026-11-28 (release build, 4 cores, noisy): 2.9 ms per question set; counting the numbers once, which the thread after a scan does, took 163 ms. `STATISTICS_BENCH_SCALE=30` gives the size of `microsoft/vscode` (600,000 symbols, 3 million references): 35 ms per question set and about 10 s to count once (ADR 0091, measured on 2026-11-23; not repeated for this change, the numbers of the rankings with tests included are read by one more index of the same size). The count once is reported, not budgeted. A measurement on the C# project of the acceptance on the laptop is still to be done by hand.

`layer_breakers` (reason `layer_break` of the level of attention, ADR 0291) on the same size (600,000 symbols, 3 million references, two layers with 200 namespaces each, 5,000 listed symbols), measured on 2026-12-25 with a throw-away benchmark of the store (release build, 4 cores; a graph like that of `statistics`, two layers over the modules, the symbols picked evenly): 0.7 s. The first version read all certain references of the snapshot and the layer of every symbol: 16 s. It is asked once per newest target, pairs and listed symbols, not per page.

Cost of the other reasons of the level of attention (ADR 0291, issue #2260), measured on 2026-12-27 in a container (4 cores, 15 GB, release build, throw-away benchmark of the store on the graph of `statistics` at `STATISTICS_BENCH_SCALE=30`: 600,000 symbols, 3 million references, no test code, so every production symbol is unreached, the worst case for `untested`; the data of the findings and of the hot files were not generated, they are small stored tables):

| Signal | Read | Time |
| --- | --- | --- |
| `untested`, symbols no test reaches | `unreached_ids`, one pass | 0.33 s at 60,000 symbols; at 600,000: 12.4 s the first time (counts the reach once), 3.9 s after, 540,000 ids (one symbol in ten is a class, which is no callable) |
| `untested`, the paged read of the first version | 5,000 rows a page, every page runs the list, the sums and the count over the snapshot again | quadratic: 0.5 s at 20,000 symbols, 4.4 s at 60,000, not finished after 22 minutes at 600,000 |
| `complexity` | `metric_facts` of base and target, once per pair | 2.7 s per snapshot, 5.4 s for a pair |
| `hotspot`, `new_finding` | stored per snapshot, read once per newest snapshot and pair | not measured, small tables |

The paged read was replaced by `unreached_ids`, one pass without the sums, which is 13 times faster at 60,000 symbols (0.33 s against 4.4 s).

## Scan comparison benchmark

`scan_compare/plain_20k` and `scan_compare/impact_20k` (`crates/adapters/storage/benches/scan_compare.rs`, issue #954, ADR 0097) run the use case of `scans.compare` and `scans.impact` on two retained scans of a project of 20,000 symbols and 100,000 references: one symbol in ten changed its content, one in a hundred was removed and as many were added, and the low ids are hubs that most references point at. The plain run reads the symbols of both scans and compares them; the impact run also reads the usages in the older scan of the symbols it lists (at most `compare.max_symbols`) and the number of usages of each symbol whose content alone changed (issue #953). Measured on 2026-12-01 (release build, noisy): about 75 ms and 130 ms. By 2026-12-29 the impact run had crept up to about 220 ms (280 ms on the nightly runner): the holder of each usage was read with the full card of the symbol, one query set per holder, and the view `symbols` made each of them scan the files of the snapshot. The holders are now read in one lookup that starts from the ids (`CodeIndex::symbol_start_lines`, `symbol_rows` before `files`), which brings the impact run back to about 105 ms. `scan_compare/impact_20k`, the more expensive of the two, has the budget `scan_compare_ms` (250 ms, ADR 0144); the plain run is a part of the same call and is covered by it. The value is about twice the measurement, so that noise on a shared runner does not fail the check; both are also compared with the base commit like every benchmark.

`patterns/find_100k_loc` (`crates/adapters/storage/benches/patterns.rs`, ADR 0152) runs the use case of `patterns.find`, `codeskimr patterns` and `find_patterns` (`find_in_project`) on a stored snapshot of 20,000 symbols and 100,000 references: one symbol in ten is a class, one in 200 is an interface with an observer name that twenty classes inherit from and that a holder takes in a method `subscribe`, so the rules judge about 4,400 places. Measured on 2026-12-02 (release build, noisy): about 65 ms. It has the budget `patterns_find_ms` (1,000 ms, `config/default.toml`); the large gap leaves room for the rules of the further patterns. It is also compared with the base commit like every benchmark.

## Convention check benchmark

`conventions/check_100k_loc` (`tools/bench/benches/conventions.rs`, issue #1311, ADR 0183) runs `codeskimr check` on the generated Rust corpus of 100,000 lines of the scan benchmark and measures the time of the process (budget `conventions_check_ms`, 3 s). It is the console counterpart of `check_conventions`; the check reads the files as they are, so no scan comes first. On this repository (about 300,000 lines, 4 cores) the check took 6.0 to 6.3 s, about 2 s per 100,000 lines; on the generated corpus it takes about 1.2 s (4 cores), so the budget leaves room for slower runners.

`conventions/check_duplicates_100k_loc` (issue #1374) runs the same check on a second generated corpus of about 110,000 lines in which the methods of ten files each are near copies (one number differs) and every file has one long function with many branches. The statements of the methods are drawn from about 1,900 variants, so a hash is shared by few functions and the limit `conventions.duplicate_max_owners` does not hide the copies: the check reports about 2,600 groups of copies besides the long and complex functions, so the duplicate check and the report have real work. It takes about 1.8 s (4 cores) against 1.2 s for the first corpus, and answers to the same budget.

`conventions/mcp_check_100k_loc` (issue #1373) measures the MCP tool itself: the benchmark scans the first corpus, starts `codeskimr mcp` for it, and times `check_conventions` over the whole project (one call before the measurement warms it up; the server stays up between the calls). The tool reads the files as they are and compares the findings with the stored state, which the console check does not. It takes about 1.05 s (4 cores) against 1.2 s for the console on the same corpus, and answers to the same budget.

## MCP log benchmark

`mcp_log/insert_batch_64` and `mcp_log/list_page_200` (`crates/adapters/storage/benches/mcp_log.rs`, ADR 0131) measure what the MCP call log costs the catalog on a full log of 10,000 rows: the batch of 64 rows the writer thread inserts, and the page of 200 rows the UI reads. A call itself only reads the switch from memory and hands its row to a queue, so these two numbers are what the log can cost a scan that shares the catalog. They have no absolute budget; the comparison against the base commit tells whether a change made the log slower.

## Agent A/B test

`tools/agent-bench` (ADR 0239, `tools/agent-bench/README.md`) measures whether an agent does better with the MCP server than without it. It gives the `claude` CLI four tasks on `google/gson` (rename, reach of a change, finding existing code, checking an unfinished change), once with `Read`, `Grep` and `Glob` only and once with the server added, and scores the answer against a model solution (F1 of the file list). It records tokens (cache included), tool calls, turns, seconds and cost per run. It is no CI job and no budget: it needs a model and costs money, so it runs by hand and the result is written here.

**Size of `tools/list`.** Every client reads the answer to `tools/list` once per session before it asks anything. Measured on 2026-12-15 (build of `main` at 5440f53): 34 tools, 74,069 characters, roughly 18,500 tokens at 4 characters per token. The concept of the work package assumed about 23,000 characters; the list has grown with the tools since. This is the figure that decides whether the tool profiles of C3 are worth building.

**Results of the runs:** not yet measured. The script was checked end to end against a stand-in for `claude` (scan, patch, MCP start, reading the stream, scoring), but the cloud session that wrote it has no sign-in for the CLI. The table is added here when a run has been made.

## Binary size

There is no absolute limit (ADR 0222, blueprint 16.1). The release program, with the UI inside, may grow by at most `growth_percent` (5) over `bytes` in `tools/ci/binary-size-reference.toml`; the job `build (ubuntu-latest)` builds it after the UI exists and runs `tools/ci/check_binary_size.sh`. A pull request that grows the program on purpose sets `bytes` to the new size and says why. The release profile in `Cargo.toml` strips the symbols (12 MiB less on Linux). Reference of 2026-12-11: 88,182,696 bytes as the CI runner builds it (about 4 MB more than a local build with a different toolchain, so take the value from the CI log, `bytes, reference` line of the step "Binary size against the reference"); 20 MiB of it are the manual images. Locally: `npm run build` in `web/`, `cargo build --release -p codeskimr`, `tools/ci/check_binary_size.sh`. A build without `web/dist` is about 24 MiB smaller and says nothing about the real size.

`search/explanations_500` (same file) runs the search over the kept AI explanations of ADR 0212 on a project with the most answers it keeps, 500 answers of 5,000 characters, where a quarter of them hold the words of the query. It is checked against `search_keystroke_ms` too, because the filter "Explanations" asks on the same keystroke. If every answer holds the words the ranking reads them all and takes about 8 ms, which is why the benchmark uses a query of whole words that match a part of them.

