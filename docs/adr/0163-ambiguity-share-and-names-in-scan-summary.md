# 0163 – Share and names of the ambiguous places in the scan summary

Status: accepted (decision of Anton of 2026-12-02: "Anteil und Top-5-Namen"). Feedback on 1.1.0-rc.8.

## Context

The warning `RES-301` says how many places match several symbols and are stored as probable. A count alone does not say whether this is a problem: 12 places in a project of 300 are noise, 12 in a project of 14 are not. Nor does it say which names cause it, so a user cannot judge whether the cause is a name used everywhere (`Get`, `Name`) or a real gap.

## Options

1. Count only (as before).
2. Count and share of all places that refer to a symbol.
3. Count, share and the names that are ambiguous most often.

## Decision

Option 3. The summary of a scan (console and `--json`) adds a second line to `RES-301`: the share of the ambiguous places among all places that refer to a symbol (one decimal, in percent) and the five names that are ambiguous most often (most places first, then by name). In JSON, the warning gets `share_per_mille` (integer) and `names` (list of strings).

- The share is computed over the references of this scan plus the kept ones, and the names are resolved against the symbols of this scan and the kept ones. An incremental scan that keeps the stored count of untouched files (ADR 0086) does not read their places, so it can neither name them nor give their share: it shows the count only, and the second line appears only if the scan read every ambiguous place. Reading them all for the sake of a note would undo ADR 0086.
- The names are not stored with the snapshot, so a warning read back from the database has the count only (the UI list is not changed).
- The count of the warning, its code and its storage do not change.

## Consequences

- `ScanWarning` carries an optional `WarningDetail` that the snapshot does not persist.
- Texts in German and English (`cli-scan-warning-ambiguous-detail`).
- Tests: the profile of a set of references, and the two lines in both languages and in JSON.
