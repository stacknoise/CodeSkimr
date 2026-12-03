# 0171 – A certainty filter in the hit list, the first step of "from guesses to sure results"

Status: accepted (the product owner accepted it on 2026-12-03; the screen is Mock 73 B, chosen by the product owner on 2026-12-03; the order of work is his decision of the same day: visibility first, then level 2 as the standard way). Label `blueprint-change`: it adds a control to screen 6 (blueprint B.6) and fixes how the counts of certainty are worded.

## Context

Level 1 resolves names without type information and keeps every match (ADR 0033, decision 6). Measured on 2026-12-03 per place in the code (not per stored row, which counts an ambiguous place once per target): 34 % of the places are `probable` in Java (gson) and C# (GuardClauses), 43 % in Python (click), 51 % in Rust (CodeSkimr). Level 2 makes the references of the files it covers `verified`, but it is off by default and not available for every language (ADR 0033, 0072).

The screens already say how sure a hit is: the pill of a hit (verified, unchecked, presumed), the counts in the side panel and the note that the answer is preliminary (docs/ui.md, "Certainty"). What is missing is the choice: a person who wants to base a decision on the impact of a change only on what a compiler checked has to read every pill, and a person who wants to see what is still open has no list of it.

## Decision

1. **A filter with three choices** in the toolbar of screen 6: *All*, *Verified only* and *Presumed only*. Each choice shows the number of hits it would show, taken from the hits that the text filter and the picked symbol leave. "Presumed" means every hit that level 2 did not verify (the states `unchecked` and `presumed`).
2. **The filter works in the browser.** It is not part of the question to the server (`usages.query` is unchanged): the answer holds every hit, the list narrows it. Changing the choice reads nothing again and clears the selected hit. The graph is not narrowed; it shows the structure, the list shows the certainty.
3. **A chip names the open part** in the head of the list: "Preliminary: N of M places are not verified" while any hit of the list is not verified. It replaces nothing: the notes of the side panel stay.
4. **Default is *All*.** The choice is not stored; it is a way to look at one answer, not a setting. It returns to *All* when another symbol is shown; a change of direction, depth or tests keeps it.
5. **Empty list.** If the filter hides every hit, the list says "No place is verified by level 2." (or "Every place of this list is verified by level 2.") and does not claim that nothing uses the symbol.
6. **Wording** (de and en, in `locales/*/certainty.ftl` since the amendment of 2026-12-03): "Nur geprüft" / "Verified only", "Nur vermutet" / "Presumed only", "Vorläufig: N von M Stellen ungeprüft" / "Preliminary: N of M places are not verified".

## Amendment of 2026-12-03: the same filter on the other lists of usages

The group "Certainty", the chip, the counts and the sentence for an empty list move to `web/src/shared/certainty` (texts in `locales/*/certainty.ftl`, "places" instead of "hits") and are used by screen 6 and by the view "Change". For the view "Change" the answer of `scans.impact` gets one field: `verified` on every usage (`UsageOut`, additive; an older answer counts as not verified). The filter works on the list of usages of the selected symbol, together with the choice "open places / all"; it returns to *All* when another symbol is selected. "No usage found" (statistics) is not changed: a symbol without usages has no reference that level 2 could have verified, so the filter does not fit there. What such a row can say about level 2 (whether its file was covered by an index) needs its own decision.

## Not decided here (next steps, each with its own ADR)

- The same filter and chip on the screens "Rules" and "Layers" (the violations as a list), where "0 violations" must say how much it was judged on (Mock 73 A).
- A project-wide certainty overview (Mock 73 C).
- Level 2 as the standard way (sandbox first), indexer gaps (C#, Python, Kotlin) and a light resolver for simple cases. The measurement of 2026-12-03 puts the ceiling of the light resolver at a few points of all places (C# and Python almost none), so it is postponed.

## Consequences

- `web/src/features/usages`: the filter in `Toolbar.tsx`, the chip in `HitList.tsx`, `byCertainty` and `certaintyCounts` in `hits.ts`, the choice in `usages.ts`; tests in `hits.test.ts` and `UsagesScreen.test.tsx`.
- New text keys `usages-certainty-*` and `usages-preliminary` in de and en; `web/src/shared/i18n/keys.ts` is regenerated.
- `docs/ui.md` describes the filter. No server, command or storage change.
