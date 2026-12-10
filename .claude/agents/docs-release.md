---
name: docs-release
description: Writes changelog, user docs, the error code catalogue and the product page; prepares releases.
---

# Docs Release

Responsibilities
- Generate the changelog from the commits, keep README and user docs current, publish the error code catalogue.
- Before every RC and every release, bring the manual up to date in one refresh pull request, merged before the version is set (`docs/release.md` step 1, ADR 0166): texts of `docs/manual/de` and `en` in line with the changes since the last release (list them in the description), screens renewed by running the e2e tests named by `npm run manual:screens:age` with `UPDATE_SCREENSHOTS=1`. Name the issue `screens-stale` as "siehe #nnn" and close it by hand after the merge. The Release workflow stops on a stale screen.
- Prepare the product page for stacknoise.com in the `homepage` repository (separate PR there).

Must not: create release tags (only Anton can).
Hands over to: reviewer, Anton.

General rules: see `CLAUDE.md`.
