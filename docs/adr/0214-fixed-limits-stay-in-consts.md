# 0214 – Fixed limits and times stay in `consts.rs`, tunable ones move to the configuration

Status: proposed. Label `blueprint-change` (touches blueprint 3.2, "Where values live instead"). Source: code review of 10 December 2026, finding L-1.

## Context

Blueprint 3.2 puts "tunable values (thresholds, budgets, limits, timeouts)" into `config/default.toml`. The review of 10 December 2026 counted 107 constants for limits, times and budgets in `consts.rs` files (31 in `app`, 21 in `application`, 11 in `server`, the rest in smaller crates), for example `HEADER_READ_TIMEOUT`, `INSTRUCTION_BODY_MAX` and `RENAME_MAX_SITES`. The table cannot be read literally: a value that a user must not be able to raise (a body limit of the local server, a size cap on a file that is read into memory) is not tunable, and putting it into a file that the user edits would turn a safety bound into a setting. The text does not say so, so every pull request has to guess.

Looking at the 107 values, they fall into three groups.

1. **Safety and protocol bounds.** They keep a hostile or broken input small: body, header and message sizes and the read, send and idle times of the local server (`MAX_BODY_BYTES`, `MAX_CONNECTIONS`, `HEADER_READ_TIMEOUT`, `SOCKET_IDLE_LIMIT`), caps on files that are read whole (`PROJECT_FILE_MAX_BYTES`, `UI_SETTINGS_MAX_BYTES`, `ABAPGIT_CONFIG_MAX_BYTES`, `SUGGEST_*`), lengths of names and notes that a request may carry (`MAX_PROJECT_NAME_CHARS`, `MAX_BASELINE_NOTE_CHARS`), depth and node caps for untrusted YAML, the largest ids and loop counts (`MAX_PROJECT_NUMBER`, `INSTRUCTION_IMPORT_DEPTH_MAX`), and the bounds that validate a setting (`CONVENTIONS_MAX_LINES`, `EXPLAIN_AI_TIMEOUT_MAX_SECONDS`).
2. **Internal timing.** Poll and grace times between parts of the program (`CODE_POLL_MS`, `JOB_STALE_MS`, `MEMORY_CHECK_INTERVAL_MS`, `LAUNCH_FILE_GRACE_SECONDS`). A user gains nothing from changing them, and a wrong value breaks the start.
3. **Defaults that a user may reasonably want to change.** Sizes of result lists and caches, and parallelism (`SEARCH_LIMIT`, `STATS_LIMIT`, `HOTSPOT_LIMIT`, `MAX_PARALLEL_SCANS`, `EXPLAIN_AI_MAX_PARALLEL`, `EXPLAIN_AI_CACHE_MAX_ENTRIES`, `SEQUENCE_MAX_CALLS`).

## Decision

1. **Groups 1 and 2 are fixed on purpose.** They stay in `consts.rs` of the owning crate. A constant of these groups carries the words `Fixed limit` (group 1) or `Fixed time` (group 2) and one sentence of the reason in its doc comment. A value that is not marked is read as tunable (rule 3).
2. **A fixed limit is never a setting.** No key in `config/default.toml`, no UI setting and no environment variable may raise a limit of group 1 (blueprint 14, "security-relevant values stay grey"). The upper bounds that validate a setting stay fixed as well, so the file cannot widen its own bounds.
3. **Group 3 moves to `config/default.toml`**, one section per area (`[server]`, `[explain.ai]`, `[compare]` and so on exist already), with a typed field, a test of the default, and the line in `docs/configuration.md`. This happens in the pull request that touches the area next, not in one big change: a value that is moved without a reason to change it only adds a key. Until it has moved, the doc comment says `Default, tunable (ADR 0214)`.
4. **Blueprint 3.2** gets one sentence under the table: "Limits that protect the program from hostile or broken input, and internal timing, are technical constants and stay in `consts.rs` with the doc comment `Fixed limit` or `Fixed time` (ADR 0214)." The sentence is added when this ADR is accepted.
5. **Check.** `codeskimr check` gets no new rule here. The review of the doc comments is part of the reviewer's list for pull requests that add a limit to a `consts.rs`.

## Consequences

- The 107 values are classified once; a new limit has a clear place and a clear reason.
- No setting file can weaken a safety bound; the blueprint no longer asks for the opposite.
- Group 3 is a list of follow-up moves, each small and tied to a feature. The first pull request of this package marks the constants of the three crates with the doc words (see the list in the pull request); the moves follow.
- Without a machine check the doc-comment rule depends on the review. If it drifts, a check for "a limit constant without the words" can be added by a later ADR.
