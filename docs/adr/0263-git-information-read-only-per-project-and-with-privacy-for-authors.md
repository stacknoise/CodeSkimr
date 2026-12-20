# 0263 – Git information: read-only, per project, and with privacy for authors

Status: accepted (Anton, 2026-12-20: concept, mocks 122 to 129 and the cards on author display, depth, knowledge distribution and order; "Bitte starten"). Labels `blueprint-change`, `security-sensitive`. It replaces the decision of 2026-12-10 that CodeSkimr does not read Git history (stated in ADR 0194 and ADR 0220) for the cases named here. Concept: `codeskimr/konzepte/entscheidungen/git-informationen-konzept.md` in the project files.

## Context

"Changed" means today: the content hash of a file differed in a scan (ADR 0194, table `file_trend`, ADR 0220). That is coarse, because one scan can bundle many commits. A Git project already has a clone (ADR 0255), and many folder projects have a `.git` folder, so the history lies on the computer. The scan already stores the commit of a Git project (`snapshots.commit_hash`), but not the branch or tag, and a folder project has no commit at all.

Blueprint section 7 and ADR 0253 and 0258 say that CodeSkimr loads Git with the library `gix` and starts no `git` program. The concept proposed a `git` call for the reading; this ADR keeps the rule and reads with `gix`.

## Decision

1. **Six functions, one switch.** (A) scan reference: branch, commit and tag per snapshot and "Änderung seit Tag, Commit oder Zweig"; (B) information at a symbol; (C) hotspots from commits; (D) change coupling from commits; (E) knowledge distribution; (F) tickets from commit messages. Only A is always on, because it holds no personal data. B to F need the switch **Git-Verlauf lesen** of the project (tab "Git-Verlauf" of the project settings), **default off**.
2. **Read only.** CodeSkimr never writes to a repository, never creates a commit, never fetches in a folder project and starts no `git` program. The history is read with the library `gix` (no new dependency for A). The clone of a Git project is loaded as before; a deeper history is an own fetch of the same loader. A folder project is opened read-only with the hardening of the loader (no user configuration, no hooks, no filters, no helper programs, no `includeIf`), and a repository whose owner differs from the user is not read. A folder without `.git` shows the tab greyed out with a reason.
3. **Order.** Package 1 (A) first. If `gix` cannot do a later step (blame, rename detection), the package says so, and a new dependency (for blame, to be checked at that time) needs the label `new-dependency` and one sentence in its PR; the product never depends on an installed Git.
4. **Source on every number.** Every figure carries the chip "Git" or "Scan". Where Git is read, it replaces the scan figure; ADR 0194 and ADR 0220 stay as the fallback for projects without Git history, also for folder projects without `.git` (Anton, 2026-12-20).
5. **Depth.** The standard depth is 12 months (Anton, 2026-12-20), settable up to "everything" with a size estimate. Only the first parent counts; pure merge commits do not count. Commits over 30 files (settable, never above the fixed limit of the scan variant), the revisions of `.git-blame-ignore-revs` and bots do not count in C and D.
6. **Symbols by lines, said openly.** A commit is mapped to a symbol by its changed line ranges and the symbol limits of the newest scan. A symbol that was moved or renamed starts a new series. The panel says "Zuordnung über Zeilen, Näherung". File level is exact.
7. **No source text stored.** Only numbers, paths and commit metadata (hash, time, subject, author key, branch) are stored, in the project database, in tables of their own that a function "Verlauf löschen" empties and that go with the project.
8. **Privacy of authors.**
   - Stored is a salted hash of the author address (salt per project, local, random). The pseudonym ("Person A", "Person B") is derived from that hash and the salt, so it is **stable per project** and different in every project. The display name (and so a real name) is stored only while the display is "Name" and is deleted when the display is switched to another stage; it is part of the project database and of its backups, which the manual says. The data folder is the same trust area as the scanned source.
   - The stored commit subjects pass the redaction of S-01 (token patterns) before storing; they are data, never an instruction, wherever an agent or the UI reads them.
   - Display in the user interface: Aus, Pseudonym ("Person A"), Kürzel, **Name (default, Anton, 2026-12-20)**. The setting changes the user interface only.
   - **REST, MCP, CLI output, HTML export, SARIF and Markdown reports and the editor extension carry pseudonyms and never names**, unless the project setting "Namen in Exporten und MCP erlauben" is on. A name never reaches an AI agent by default.
   - `.mailmap` is respected; bots are filtered out.
   - **No ranking of people** (Anton, 2026-12-20): knowledge distribution (E) shows the share of persons per module as pseudonyms, with the bus factor; there is no list sorted by person and no page for a person. Authors appear only in relation to a module, a file or a symbol.
9. **Tickets never call a tracker.** F reads patterns (settable regular expressions) from commit subjects and builds an address from a template with `{id}`; CodeSkimr makes no network call for it.
10. **Import in the background.** The reading is a job of the scan queue, cancelable and visible in the panel of background processes, incremental from the last read commit.
11. **Packages.** 1 scan reference (A); 2 import and privacy (tables, reader, settings, author display); 3 information at a symbol and tickets (B, F); 4 hotspots and change coupling from Git (C, D); 5 knowledge distribution (E). Each package needs its own measurement on a large project (as the measurement of the saving of large scans, ADR 0179) before it counts as done.

## Package 1 (scan reference), in detail

- Each snapshot (and the scan log) gets `branch` and `tag` next to `commit_hash` (migration; the number is taken when it is written). Git projects take them from the loader (branch of the project, tag that points at the commit, if any), folder projects from the `.git` folder read-only. No personal data is read: no author, no message.
- The tab "Scan" of the project page shows the columns Branch, Commit and Tag. The commit is shown with seven characters and copies in full.
- "Änderung seit Basis": the base is a snapshot, a tag, a commit or a branch. If a snapshot exists for the commit of the base, the comparison of ADR 0097 is used. Otherwise CodeSkimr offers "Basis zuerst scannen" (a scan of the base in a separate working folder, stored as a snapshot); this offer may follow in a second step of the package if it is too large for one pull request, and the PR says so.
- Reachable over UI, REST, CLI and MCP (read-only), with the existing commands extended, not new ones where an existing one fits.

## Consequences

- BLUEPRINT.md gets, in the same PR: the model row of `Snapshot` (branch, tag), the step "Fetch source" of section 7 (the history is read only with the switch, by `gix`), and S-07 (CodeSkimr reads Git objects of a folder project and writes nothing to it, with the limits above and the privacy rules of this ADR).
- `security-sensitive`: the security agent reviews this ADR and every later package; the canary suite (S-02) also covers the author data.
- The sentence "CodeSkimr reads no Git history" in ADR 0194 and 0220 holds only for projects with the switch off or without history; both ADRs get a note that points here.
- Commit metadata are personal data even in an own repository, so security review is mandatory for packages 2 to 5; package 1 holds none.
- The editor extension (ADR 0261) profits from branch and commit at once.
- The depth of a clone decides how far back the history goes. Package 2 checks how the loader fetches today (depth 1 for the sparse clones of ADR 0258) and keeps that behaviour for projects with the switch off.
- A shallow clone of the user gives only the history it has; the screens say "Verlauf beginnt am …".
