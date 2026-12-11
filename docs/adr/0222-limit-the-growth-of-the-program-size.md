# 0222 – Limit the growth of the program size, not its size

Status: accepted (the product owner chose "only limit the growth" on a decision card on 2026-12-11, after saying that the manual keeps growing and the 60 MB limit has to go). Label `blueprint-change`. It changes blueprint 16.1 (row "Binary size") and removes the setting `budgets.binary_size_mb`. Source: code review of 10 December 2026, finding P-3; issue #1603.

## Context

Blueprint 16.1 asks for a program smaller than 60 MB. The review measured 56 MiB, but on a build without the UI. The program that is released has the UI inside, and 20 MiB of that are the screens of the manual (`web/dist/manual/img`). Measured on 2026-12-10 on Linux: 91 MiB without a release profile, 79 MiB stripped (the release assets of rc.23 are 95.8 MB on Linux, 88.6 MB on macOS, 84.6 MB on Windows). The limit was never met by the released program, and it cannot be met while the manual grows with every release and every language.

## Decision

1. **No absolute limit.** The row "Binary size < 60 MB" of blueprint 16.1 is replaced by: the program with the UI inside may grow by at most 5 % over a reference size that is kept in the repository.
2. **The reference** is `tools/ci/binary-size-reference.toml` (`bytes`, `growth_percent`). It is the size of `cargo build --release -p codeskimr` on Linux x86_64 with `npm run build` done first. The script `tools/ci/check_binary_size.sh` compares the program against it. The CI job `build (ubuntu-latest)` builds the program again after the UI exists and runs the script; it fails when the limit is exceeded.
3. **Growing on purpose is allowed.** A pull request that adds a language pack, more screens or a dependency sets `bytes` to the new size and says why in its text. A reviewer sees the number change in the diff. Shrinking is welcome and also sets the reference (a lower reference keeps later growth visible).
4. **The release profile strips the symbols** (`strip = "symbols"` in `Cargo.toml`, about 12 MiB less on Linux and macOS).
5. **The setting `budgets.binary_size_mb` is removed** (`config/default.toml`, the model, the validation, the parameter texts, the manual). It was only a target for CI and nothing in the program read it. Windows and macOS are not measured by the job; their files are about 5 and 12 MiB smaller than Linux.

## Consequences

- The measured number lives in one small file instead of a budget that is already broken. A jump of more than 5 % in one change (a new grammar, a vendored asset) is seen in CI; slow growth shows in every reference update.
- A reference that is set too generously hides growth: reviewers look at the `bytes` line of a PR that changes it.
- `cargo-bloat` (blueprint 16.2) still does not run in CI; it can be added later when a jump has to be explained.
- A user file or flag that still sets `budgets.binary_size_mb` is ignored, not refused: the loader has a list of retired keys (`RETIRED_KEYS` in `crates/application/src/config/consts.rs`) that it drops before the check for unknown keys, so an old file does not stop the program from starting. Nothing in the program read the value.
