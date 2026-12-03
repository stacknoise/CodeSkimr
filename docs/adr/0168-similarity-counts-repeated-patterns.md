# 0168 – The similarity counts repeated patterns

Status: accepted (product owner, 2026-12-03, decision card "Wie soll CHK-102 mit Konstruktoren aus Zuweisungen mit `?? throw` umgehen?", option B: "Wiederholungen mitzählen"). Labelled `blueprint-change`: it changes the measure of `CHK-102` and `find_similar_code` (blueprint 10.4).

## Context

The similarity of two functions was the Jaccard similarity of the *set of distinct* fingerprint hashes. A function that repeats one pattern, such as a constructor that stores one parameter after the other (`_x = x ?? throw new ArgumentNullException(...)`), selects the same hashes again for every repetition, and the set does not grow. A constructor with 3 such lines and one with 9 had the same set, so `CHK-102` reported them as 100 % similar, while the comparison of ADR 0154 showed six extra lines. The percentage was misleading for exactly the code that repeats itself by nature: parameter lists, `match` arms and registrations.

## Decision

1. **Repeats count.** The similarity is the Jaccard similarity of the *multisets* of the selected hashes: for every hash the smaller of the two counts is shared, the larger counts for the union. Two identical bodies stay at 100 %; a body against a copy that repeats the pattern three times as often is no longer 100 %.
2. **One measure.** `Fingerprints::similarity`, `similar_pairs` and `similarity_percent` (the value of `CHK-102`, `find_similar_code` and the screen "Compare") use the same function, so all of them change together (blueprint 10.4: one implementation). The candidates still come from the inverted index of the distinct hashes; only the value of a pair is computed with the counts.
3. **No storage change.** The stored fingerprints already hold one entry per selected position, so the counts are read from them. No migration; the stored data of an old snapshot gives the new values.
4. **Thresholds unchanged.** `conventions.duplicate_similarity_percent` stays 85 and `mcp.default_similarity_percent` 50. Code that is repetitive by nature falls below the limit sooner; real copies of the same length are unaffected.
5. **`containment` is not changed.** "Is this snippet part of that function" keeps counting distinct hashes; a repeated pattern inside a bigger function is still contained.
6. **Not done.** `CHK-102` still reports a C# constructor with `?? throw` guards as a normal function (ADR 0159 names only `ThrowIfNull`); the option to excuse them was not chosen.

## Consequences

- `Fingerprints::counts` and `overlap` (domain), tests in `crates/domain/tests/similar.rs`.
- Measured on a copy of `crates/application` and `crates/domain` of this repository: `CHK-102` findings drop from 6 to 3; the three that went away repeat match arms or fields (100 % before); the ones that stay are 90 to 95 %. To repeat it: `mkdir work && cp -r crates/application crates/domain work/ && cd work && codeskimr check . --json`, once with a build of `main` before this change and once with a build after it, and count the findings with `code` `CHK-102`. On a copy of all of `crates/` (599 files) the findings drop from 57 to 27 and `codeskimr check .` takes the same time (about 14 to 16 s with debug builds, 3 runs each).
- The counts of a body are made once for all pairs (`similar_pairs`), not per pair; the storage drops functions that share fewer fingerprints than the bound before it asks for their sizes.
- Projects with a baseline (ADR 0142) see entries drop out of it; nothing new appears, because the measure can only go down for the same pair.
- Documented in `docs/conventions.md`, `docs/mcp.md` and `docs/storage.md`.
