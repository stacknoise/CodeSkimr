# 0176 – See and edit the baseline entries

Status: accepted (Anton chose variant C of mock 75 and accepted the ADR on 2026-12-04)

## Context

The baseline of known convention findings (ADR 0142, `.codeskimr-conventions-baseline.toml`) is shown in the browser only as a count and a switch. Its entries can be neither read nor changed one by one; "Update baseline" rewrites the whole file. The held state of the architecture rules (ADR 0104, `.codeskimr-baseline.toml`) has the same gap. Anton asked on 2026-12-04 for a view to see the entries and to remove single ones. Mock 75 (images in `codeskimr/baseline-ansicht/`) offered three variants; he chose C, a dialog.

## Decision

1. **Dialog "View entries …"** (mock 75 C) on the screen "Conventions", next to "Update baseline …". Tabs *Conventions* and *Rules*, filters (rule, state, text), a table with the shared table component (sortable, resizable columns, left aligned; the symbol name is the only link into the explorer, the place is a separate grey column). Width and height follow the content (`docs/design.md` 9).
2. **State of an entry** is *finding still there* or *done* (no finding matches it any more). The dialog takes it from the last check of the screen; no new check runs.
3. **Removing is staged.** The ✕ marks a row "will be removed" (with "Undo"); nothing is written until "Save". Cancel and Esc discard. The dialog says that a removed entry's finding is reported as new again. "Mark done ones" stages every *done* entry at once.
4. **A note per entry.** Entries of the conventions baseline get an optional `note` (the reason, for example an issue number). It is a new optional key of `[[known]]`; files without it stay valid, and `--update-baseline` keeps the notes of entries that stay. The note is edited by double click in its cell and saved with the rest.
5. **Commands.** `conventions.baseline_entries` (read, right to read source) lists the entries of a folder project. `conventions.baseline_edit` (right to manage) removes entries and sets notes in one write and answers the number of entries left. Both refuse a Git project (`PRJ-101`) and a file that is not valid (`CFG-102`); a write failure is `CFG-108`. The command only removes entries and sets notes; it never adds one, so it cannot hide a new finding. The control is greyed out with the reason for a Git project and while a check runs.
6. **Rules tab** (second package). The held state of the rules is listed in the same dialog: `rules.baseline_entries` (right to read) lists rule, from, to and whether the newest scan still has the violation; `rules.baseline_edit` (right to manage) removes entries and never adds one. No notes: the format of `.codeskimr-baseline.toml` stays as it is.
7. The console already reaches the same result by editing the TOML file, which is plain text (ADR 0142); no console command is added.

## Consequences

- The file format grows by one optional key; older versions refuse a file with `note` (`deny_unknown_fields`), which is acceptable for a file that is edited by this version.
- A new write command on a file of the repository needs a review for `security-sensitive` (path comes from the project, never from the input; the content of an entry is not used as a path).
- Manual (de, en) and its screen images change with the dialog.
