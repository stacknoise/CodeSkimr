# 0167 – Change the parameters of level 2 and the performance budgets in the UI

Status: accepted (request of the product owner on 2026-12-03: many parameters cannot be changed in the tab "Parameters", for example `level2.min_mapped`, which he needs to diagnose RES-302; none of the performance budgets can; follow-up of ADR 0092 and ADR 0118)

## Context

ADR 0118 decision 1 closed the tables `level2` and `budgets` completely: level 2 runs project build tools, so the whole table was treated as security relevant. That is too coarse. Most numbers of `level2` only bound time, memory and output of an indexer or decide when an index is good enough to be accepted; they open no door. The budgets of blueprint 16.1 only set the targets that the performance screen and the benchmarks compare against; changing them on one computer changes no behaviour of the program.

## Decision

1. **Editable, counting from the next scan** (every run of level 2 reads them again): `level2.timeout_seconds`, `level2.max_memory_mb`, `level2.max_output_bytes`, `level2.max_index_bytes`, `level2.min_mapped`, `level2.max_created_symbols`. `LimitSource` gets `import_limits()` next to `limits_of()`, so the three import values are read again like the three run limits (before, only the run limits were).
2. **Editable, counting from the next start:** `level2.max_parallel_runs` and the whole table `budgets`. The gate of parallel runs is built at the start and only limits load (1 to 8); it is now also read from the values saved in the app, where ADR 0072 named the file and the flags only. Follow-up for the memory limits: #1212.
3. **Stay closed (security relevant):** `level2.enabled` (runs project code), `level2.confirm_window_cooldown_seconds` and `level2.ui_cooldown_seconds` (protect against windows and runs that a page opens one after the other, ADR 0071, ADR 0072), and the memory per indexer, which has its own panel (ADR 0103). The tooltip keeps the reason.
4. **Protective limits and ceilings.** Raising `timeout_seconds`, `max_memory_mb`, `max_output_bytes` and `max_index_bytes` costs time or memory, not safety of the data, as for the `scan.max_*` limits (ADR 0118). Because a slip of a zero in the UI must not exhaust the memory or the disk, the configuration (`validate.rs`, so the file and the flags too) caps them: `max_index_bytes` 4 GiB (the index is read into the memory of the program), `max_output_bytes` 16 GiB, `max_memory_mb` 1 TiB (as per indexer), `max_created_symbols` 10,000,000, `timeout_seconds` 12 hours; a higher value is `CFG-101`. The dialog text names each ceiling. The project file still cannot set any `level2` value (ADR 0033, decision 9); the command stays `ui_settings.set_value` with permission `manage`, the whole configuration must still resolve, and a flag still wins.
5. **Texts.** Every editable key has an explanation in `locales/{de,en}/parameters.ftl`. Every table of `config/default.toml` gets a group heading in both languages (`scans`, `unused`, `rules`, `bridges`, `explain` and `compare` were missing and showed their raw name, in lower case).
6. **Not part of this decision:** the table `explain` (its editability belongs to ADR 0158, package #1158).

## Consequences

- The owner can find out what an index maps (`level2.min_mapped`) from the UI without a console flag.
- A budget saved in the app changes the target of the local performance screen only. CI and the benchmarks read `config/default.toml`, so the blueprint budgets stay as they are (CLAUDE.md rule 5 is about the repository, not about one computer).
- Whoever has the permission `manage` can lower `min_mapped`, so a weak index is accepted. That is a quality choice of the owner and shows in the table as "Saved in the app".
