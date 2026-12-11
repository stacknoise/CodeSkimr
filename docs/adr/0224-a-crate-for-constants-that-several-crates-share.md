# 0224 – A leaf crate for technical constants that several crates share

Status: accepted (Anton, 11 December 2026, decision card). Label `blueprint-change` (new crate in blueprint 4.2, new rule in 3.2). Source: code review of 10 December 2026, finding D-1, and Anton's choice on the card of 11 December 2026 for issue #1616 ("own constants crate").

## Context

Blueprint 3.2 puts a technical constant into the `consts.rs` of the crate that owns it. A value that two crates need has no owner. The review found 73 values longer than eight characters in more than one crate. #1611 gave three of them one source by letting `app` re-export a constant from a crate that already had it (`LAUNCH_CODE_PATH` from `server`, `MANIFEST_FILE` from `parsing`, `LOOPBACK_HOST` from `secrets`). That works where an upper crate takes the value from a lower one, but it chooses the owner by accident: `LOOPBACK_HOST` is the address of the local server, yet it lives in the secrets crate because that crate sits low enough for both users. Between two adapters, or between an adapter and `cli` or `mcp`, there is no crate that both may depend on and that fits.

## Decision

1. **New crate `codeskimr_shared`** (folder `crates/shared/`), a leaf: it depends on no workspace crate and on no external crate, and every crate may depend on it. The crates that have no workspace dependency today stay without one: `fsguard`, `grammar_abap`, `egress` and `codegen` (as `tools/ci/architecture.toml` lists them) (the egress proxy is built into its own image from its own crate, ADR 0138). A value that `egress` shares with another crate is owned by `egress`, and the other crate imports it from there where it may depend on `egress` (`container`). It holds only `pub const` items of technical values that two or more crates use: protocol and file names, routes, host names, header names. Each item has a doc comment (blueprint 3.1).
2. **No logic, no types, no limits.** Functions, structs, enums and traits are not allowed. Limits and times stay with their owner under ADR 0221, because they carry a reason that belongs to the code that enforces them. User-visible text, error codes and keys stay where blueprint 3.2 puts them (`locales/`, `errors/`, generated `codeskimr_codes`).
3. **Rule for a new shared value.** A constant that a second crate needs moves into `codeskimr_shared`; it is not copied and not re-exported from an unrelated crate. The owning crates import it with `use codeskimr_shared::…` and keep no second definition.
4. **First move.** `LOOPBACK_HOST`, `LAUNCH_CODE_PATH` and `MANIFEST_FILE` move into the new crate; the re-exports in `app/src/consts.rs` go away. The other cross-crate duplicates of the review move one by one when their area is next touched, not in one change.
5. **Layer.** `tools/ci/check_architecture.py` and the layer file learn the new crate as the lowest layer (allowed target of every crate except the four above, no outgoing edges). In the table "Allowed dependencies" of blueprint 4.2 every row that lists `codes` also lists `shared`, the crates above keep "no workspace crate", and the crate is listed in the layout; 3.2 gets the sentence of rule 3. These edits come with the pull request that builds the crate.

## Consequences

- A shared value has one obvious home, and changing a route or a file name changes one line.
- One more crate in the workspace; it holds a few `const` items and has no dependencies, so compile time and binary size do not change.
- `codeskimr_shared` can become a dumping ground. The limits of rule 2 (constants only, used by two crates or more, with a doc comment) are the guard; the reviewer checks them on every change to the crate.
- The three re-exports from #1611 were an interim step and are removed with the first move.
- The other cross-crate duplicates of the review are listed in #1663 and move after the first step.
