# 0265 – The licence BSL-1.0 is allowed for dependencies

Status: accepted (decision card of Anton, 2026-12-21: "A: BSL-1.0 erlauben"). Label `blueprint-change`.

## Context

`notify` 9 (file watching for the live view and the detection of changed files) depends on `xxhash-rust` 0.8, which is licensed BSL-1.0 (Boost Software Licence). The dependency is not optional in `notify` 9, so `cargo deny` rejects it ("license is not explicitly allowed") and the required check `deps` (S-03) fails. `deny.toml` allows only MIT, Apache-2.0, BSD, ISC, Unicode-3.0, Zlib and CC0-1.0, in line with the MIT licence of the project (blueprint O-04). Loosening `deny.toml` needs an ADR (see ADR 0018 and ADR 0165).

## Decision

1. Option A: **`BSL-1.0` is added to the licence list of `deny.toml`.** It is a permissive licence in the same family as MIT and Zlib (no copyleft, no obligation for the product's own source, only the licence text must stay with source copies). It is approved by the OSI.
2. Option B (keep `notify` at 8) was rejected by the product owner.
3. Nothing else is loosened: the other licences, advisories and bans stay as they are. The third-party page lists the licence of every library, so the new entry is visible to users.

## Consequences

- `notify` 9 and `xxhash-rust` enter the build (also see `docs/third-party.md`, which is regenerated).
- Every further library under BSL-1.0 passes the check without a new decision. A different licence still needs its own ADR.
