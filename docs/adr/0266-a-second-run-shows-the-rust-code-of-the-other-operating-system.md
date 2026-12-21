# 0266 – A second run shows the Rust code of the other operating system

Status: accepted (decision of Anton of 2026-12-21, card "Soll ich den Zweitlauf für das andere Betriebssystem bauen?"). Follow-up of ADR 0033 and ADR 0182.

## Context

On the own code of CodeSkimr, level 2 left places of Rust ambiguous that no error explains: all of them lie in code under `#[cfg(unix)]` (for example `crates/adapters/container/src/staging.rs`), and Anton runs CodeSkimr on Windows. rust-analyzer reads one target per run and treats the code of the other system as switched off, so the index holds no occurrence for it and level 1 keeps its guesses.

`rust-analyzer scip` takes `--config-path`, a JSON file whose `cargo.target` names the target. Measured on the own code (Linux, target Windows): `windows_owner.rs`, absent from the index of the first run, gets 313 occurrences. The target needs no installed standard library.

## Decision

1. **A pack can name further runs.** `[[indexer.second_run]]` in `language.toml` has `args`, `script` and `skip_on` (ADR 0266, `docs/language-packs.md`). The Rust pack names two: target Linux, left out on Linux and macOS, and target Windows, left out on Windows. So Windows runs the Linux target, Linux and macOS the Windows target. The config files are embedded scripts (`tools/rust-target`), written by the runner like every script (ADR 0180).
2. **The further run follows the first in the same workspace** and has the same consent, limits and tool check; it is a second run of the same indexer.
3. **Its import only adds.** `SnapshotStore::extend_level2` clears nothing: the verified references and the symbols of origin `index` of the files stay, a new reference whose range holds a verified one is dropped, and the level 1 references that a new reference answers or the index contradicts go as before. The pass drops every symbol the import would create and every reference from or to one, so the symbols of the first run are the only ones.
4. **It never changes an outcome.** A further run that fails or finds nothing is logged (`level2_second_run_failed`); the report of the language stays that of the first run.
5. The warning `RES-301` is counted again after every replacement and extension (PR 2023), so that the notice shows the places that remain.

## Consequences

- The Rust check takes about twice as long where a further run applies. Measured on the own code: 90 s for one run.
- On Linux, the second run (target Windows) resolves 69 of 679 places of the own code, because little code is Windows-only; on Windows the share of `#[cfg(unix)]` code decides.
- The second run has the trust level of the first: rust-analyzer runs build scripts and procedural macros again for the other target and may load dependencies, because the Rust pack does not cut the network. It uses the same run permit, which is checked again before each process starts, so a confirmation withdrawn after the first run stops it.
- No new setting and no new error code. A pack without `second_run` runs as before.
- Code that depends on a feature or another cfg than the system stays ambiguous.
