# 0166 – Decouple the screens of the manual from the code pull requests

Status: accepted (Anton, 2026-12-03, decision card: option A, with the duty that the manual is brought up to date before every release or RC). Label `blueprint-change`.

## Context

The screens of the manual (`docs/screenshots/**`, ADR 0127) are written by e2e tests (`UPDATE_SCREENSHOTS=1`). The check `Screens of the manual` (job `duplicates`, `tools/manual/check-screens.mjs`) requires that every screen exists in three themes, that an e2e test writes it, and that **no screen is older than the last commit of the test that writes it** (it compares commit times).

Consequences seen on 2026-12-02 (rc.12 report): every pull request that changes a UI test or a screen must carry new PNG files. Binary files cannot be merged: when one pull request is merged, the others that touch the same screens (a new rail button changes every screen) have to be regenerated, pushed and checked again, a new 45 minute CI run each. #1122, #1128 and #1137 held each other up this way. The CI job `duplicates` also needs the full history (`fetch-depth: 0`) for it.

## Options

- **A. Check moves, regeneration moves to one refresh pull request (recommended).** The check in a pull request keeps what a pull request can judge alone: every screen named in a chapter exists in all themes and an e2e test writes it. The **age comparison** leaves the pull request. It runs (1) every night on `main` and opens an issue `screens-stale` listing the stale screens, and (2) in the release workflow, which fails on a stale screen. A UI pull request does not regenerate screens any more; one refresh pull request (docs-release agent, or whoever picks up the issue) regenerates all screens at once, before an RC at the latest. Needs no secret and no setting. Price: between a UI change and the refresh the manual may show an old screen; a release never does.
- **B. Bot pull request after every merge.** A job on `main` regenerates the PNGs and opens a pull request. A pull request opened with the default `GITHUB_TOKEN` does not start CI, so its required checks would never run; this needs a GitHub App or a token stored as a secret, and the repository setting "Actions may create pull requests". Both are settings that only Anton can change. More automatic than A, more to maintain.
- **C. Do not commit the screens.** The release job runs the e2e tests, writes the screens into `web/dist/manual` and embeds them. No PNG in the repository, no conflict at all. Price: the manual build needs Chromium and a full e2e run, the repository (and the Markdown view on GitHub) shows no pictures, and ADR 0127's "the build copies the screens from `docs/screenshots`" is replaced.
- **D. Leave it as it is and rely on the merge queue.** The queue still needs the PNGs to be right at the moment of the merge; it removes the manual "merge main in" step, not the regeneration. Helps, does not decouple.

## Decision

Option A now, with this duty (Anton, 2026-12-03: "Vor einem Release oder RC soll das Handbuch auf den neusten Stand gebracht werden"): **before every RC and every release the manual is brought up to date, texts and screens.** The refresh pull request is part of the release procedure and merged before the draft is built. The release workflow checks the age of the screens and fails on a stale one, so the duty cannot be forgotten; the texts are checked by the reviewer against the changes since the last release (list in the refresh pull request).

 B or C can follow later as their own ADR when the refresh pull request turns out to be too much manual work. The merge queue (ADR 0165) stays useful in both cases.

## Consequences (if accepted)

- `tools/manual/check-screens.mjs`: split into the existence/writer part (pull request, no history needed, `fetch-depth: 0` can go from `duplicates`) and the age part (`--age`, nightly workflow and release workflow).
- The release procedure (docs-release agent, `docs/release.md`) gets the step "refresh the manual, texts and screens" before the version is set.
- New workflow `screens-nightly.yml` and label `screens-stale`; the release workflow gets the age check as a gate.
- `docs/ci.md`, `docs/manual/README.md` and the rule "who changes e2e with manual pictures must regenerate them" (memory note of 29.11.) change: a UI pull request may change the screens, but must not.
- Blueprint 15 / 18.4 ("UI matches the mock", "docs updated"): screens are updated by the refresh pull request, not by each UI pull request.
- Work package after acceptance: one PR (`area:tooling`), about half a day.
