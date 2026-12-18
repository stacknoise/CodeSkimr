# 0254 – A failed import of a tiny language is a hint, too

Status: accepted (decision of Anton of 2026-12-18, card "Mindestmenge zusätzlich als Anteil"). Follow-up of ADR 0170. Cause found on the own code of CodeSkimr: Python holds about 1 % of it (helper scripts in `tools/`, tests and corpus files) and level 2 reported "failed" with `RES-302`.

## Context

ADR 0170 turns an index with fewer than `level2.min_project_uses` uses of project symbols into the hint `RES-305`. Two cases still end in the red error `RES-302` for a language that is only a handful of scripts:

1. No document of the index matches a file of the snapshot (the check for "no file covered" came first on purpose, because wrong paths are a real fault).
2. The index holds enough uses, but the share that mapped is below `level2.min_mapped`, or none mapped. Scripts have much code at file level, which has no origin and counts as unmapped, and a small sample makes the share jump.

For a language with a tiny part of the project neither tells the owner anything he can use: there is no material for an exact check, and leaving the language out of the scope is the only cure.

## Decision

1. **New setting `level2.min_language_share`**, from 0 to 1, default 0.05 (5 % of the lines of code of the project), 0 turns it off. It can be changed in the dialog "Parameter" and counts from the next run of level 2.
2. **The minimum of ADR 0170 comes first in this case, too.** An index that covers no file is measured by all its uses (mapped, library and outside the scan); with fewer than `level2.min_project_uses` it is the hint `RES-305`. A bigger index with no matching path stays `RES-302`.
3. **A failed import that ends in `RES-302` counts as the hint `RES-305`** (reason `too_little_material`, level 1 stays) when the languages of the run hold less than this share of the lines of code of all files of the scan. A language at or above the share keeps `RES-302`, so real path faults of a big language stay visible.
4. The log line `level2_import_failed` is written as before, with the code `RES-302` and the counts, so that the cause stays traceable.
5. All other failures (`RES-501`, `RES-601`, and so on) are not touched.

## Consequences

- `ImportLimits` gets `min_language_share`; the decision is taken in `Level2Pass`, which knows all files of the scan; the importer is unchanged.
- No new error code; the description of `RES-305` stays valid in spirit (too little material for a verdict).
- A tiny language with a real fault is not reported red any more; the owner lowers the setting or sets 0 to get the old behaviour.
