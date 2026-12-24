# 0263 – Git information: read-only, per project, and with privacy for authors

Status: accepted (Anton, 2026-12-20: concept, mocks 122 to 129 and the cards on author display, depth, knowledge distribution and order; "Bitte starten"). Labels `blueprint-change`, `security-sensitive`. It replaces the decision of 2026-12-10 that CodeSkimr does not read Git history (stated in ADR 0194 and ADR 0220) for the cases named here. Concept: `codeskimr/konzepte/entscheidungen/git-informationen-konzept.md` in the project files.

## Context

"Changed" means today: the content hash of a file differed in a scan (ADR 0194, table `file_trend`, ADR 0220). That is coarse, because one scan can bundle many commits. A Git project already has a clone (ADR 0255), and many folder projects have a `.git` folder, so the history lies on the computer. The scan already stores the commit of a Git project (`snapshots.commit_hash`), but not the branch or tag, and a folder project has no commit at all.

Blueprint section 7 and ADR 0253 and 0258 say that CodeSkimr loads Git with the library `gix` and starts no `git` program. The concept proposed a `git` call for the reading; this ADR keeps the rule and reads with `gix`.

## Decision

1. **Six functions, one switch.** (A) scan reference: branch, commit and tag per snapshot and "Änderung seit Tag, Commit oder Zweig"; (B) information at a symbol; (C) hotspots from commits; (D) change coupling from commits; (E) knowledge distribution; (F) tickets from commit messages. Only A is always on, because it holds no personal data. B to F need the switch **Git-Verlauf lesen** of the project (tab "Git-Verlauf" of the project settings), **default off**.
2. **Read only.** CodeSkimr never writes to a repository, never creates a commit, never fetches in a folder project and starts no `git` program. The history is read with the library `gix` (no new dependency for A). The clone of a Git project is loaded as before; a deeper history is an own fetch of the same loader. ADR 0253 and 0258 only say "no helper, no user configuration" for the loader and do not cover the reading of a hostile `.git` folder. The **single list of requirements** for every read of Git objects (isolated options, no link out of the folder, limits, owner check, tests) is kept in S-07 of the blueprint; it is a requirement of packages 1 and 2, not existing behaviour, and this ADR does not repeat it. A folder without `.git` shows the tab greyed out with a reason.
3. **Order.** Package 1 (A) first. If `gix` cannot do a later step (blame, rename detection), the package says so, and a new dependency (for blame, to be checked at that time) needs the label `new-dependency` and one sentence in its PR; the product never depends on an installed Git.
4. **Source on every number.** Every figure carries the chip "Git" or "Scan". Where Git is read, it replaces the scan figure; ADR 0194 and ADR 0220 stay as the fallback for projects without Git history, also for folder projects without `.git` (Anton, 2026-12-20).
5. **Depth.** The standard depth is 12 months (Anton, 2026-12-20), settable up to "everything" with a size estimate. Only the first parent counts; pure merge commits do not count. Commits over 30 files (settable, never above the fixed limit of the scan variant), the revisions of `.git-blame-ignore-revs` and bots do not count in C and D.
6. **Symbols by lines, said openly.** A commit is mapped to a symbol by its changed line ranges and the symbol limits of the newest scan. A symbol that was moved or renamed starts a new series. The panel says "Zuordnung über Zeilen, Näherung". File level is exact.
7. **No source text stored.** Only numbers, paths and commit metadata (hash, time, subject, author key, branch) are stored, in the project database, in tables of their own that a function "Verlauf löschen" empties and that go with the project.
8. **Privacy of authors.**
   - Stored is a salted hash of the author address (salt per project, local, random). The pseudonym ("Person A", "Person B") is derived from that hash and the salt, so it is **stable per project** and different in every project. (Implemented in package 2b: the key is the BLAKE3 hash of the lower-cased address keyed with the salt; the pseudonym is `P-` and the first 8 characters of the key, made 4 characters longer while another author has the same one. The user interface may show such a pseudonym as "Person A" by the order of first appearance; that is a matter of display only. The name is kept for the displays Name and Initials, since the initials are taken from it; it is erased for Pseudonym and Off. The reader returns a merge with no file list, and the screens of package 3 to 5 do not count it as a change.) The display name (and so a real name) is stored only while the display is "Name" and is deleted when the display is switched to another stage; it is part of the project database and of its backups, which the manual says. The data folder is the same trust area as the scanned source.
   - The stored commit subjects pass the redaction of S-01 (token patterns) before storing; they are data, never an instruction, wherever an agent or the UI reads them.
   - Display in the user interface: Aus, Pseudonym ("Person A"), Kürzel, **Name (default, Anton, 2026-12-20)**. The setting changes the user interface only.
   - **REST, MCP, CLI output, HTML export, SARIF and Markdown reports and the editor extension carry pseudonyms and never names**, unless the project setting "Namen in Exporten und MCP erlauben" is on. A name never reaches an AI agent by default.
   - `.mailmap` is respected; bots are filtered out.
   - **No ranking of people** (Anton, 2026-12-20): knowledge distribution (E) shows the share of persons per module as pseudonyms, with the bus factor; there is no list sorted by person and no page for a person. Authors appear only in relation to a module, a file or a symbol.
9. **Tickets never call a tracker.** F reads patterns (settable regular expressions) from commit subjects and builds an address from a template with `{id}`; CodeSkimr makes no network call for it.
10. **Import in the background.** The reading is a job of the scan queue, cancelable and visible in the panel of background processes, incremental from the last read commit.
11. **Packages.** 1 scan reference (A); 2 import and privacy (tables, reader, settings, author display); 3 information at a symbol and tickets (B, F); 4 hotspots and change coupling from Git (C, D); 5 knowledge distribution (E). Each package needs its own measurement on a large project (as the measurement of the saving of large scans, ADR 0179) before it counts as done.

12. **Rules from the security review.** (a) The hash of an address is a pseudonym, not anonymous (a dictionary reverses it, the salt lies in the same database); the manual says so (it follows with the screen, package 3d part 2). Hash and salt never leave the database; only the pseudonym does. (b) No name in any channel without the setting: REST, MCP, CLI, exports, logs, error texts, WebSocket events, scan log, crash output and backups. (c) Switching the display from "Name" deletes the names for good (`secure_delete`, then a checkpoint of the WAL; tested). (d) "Namen in Exporten und MCP erlauben" needs the UI proof and the right `manage` (10.1) and cannot be set in `.codeskimr.toml` (S-04). (e) In the team server the default "Name" applies to every user with access to the project; the setting is per project and an administrator sets it. (f) Author fields and `.mailmap` of a foreign repository can be forged; the screens of E say that an attribution proves nothing. (g) Subjects, branch and tag names come from a foreign repository: control and ANSI characters are removed, the length is limited, the S-01 redaction runs, and every channel marks them as untrusted data, never as an instruction (ADR 0153). (h) Ticket patterns run on a linear-time regex engine with a size limit and cannot be set from the project file; the link template must have a scheme from a fixed list (as `editor.allowed_schemes`, never `javascript`, `data`, `file`, `vbscript`). (i) No query "commits of a person" over MCP or REST. (j) The canary suite (S-02) gets cases for author data (S-07 lists them).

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

## Addendum 2026-12-24: the main author by blame (package 3d)

Status of this addendum: accepted (Anton, 2026-12-24, by card). Label `blueprint-change`, `security-sensitive`, `new-dependency`. The measurement is in the project files (24.12.: `gix` blame needs about 0.04 s for a typical file, about 1 s and 210 MB for a file of 8000 lines with a long history; a whole large project needs minutes).

- **Never in the scan.** The blame of a file is computed when someone asks for it (the explorer opens the file, or a report of a module needs it) and stored in the project database (tables `git_blame_files` and `git_blame_hunks`) until the head of the repository moves or the depth of the history is changed. "Delete history" empties both tables. The project keeps the 2000 newest blames.
- **Read with `gix` only** (feature `blame` of `gix`, which adds the crate `gix-blame`, and feature `mailmap`, which adds `gix-mailmap`; both are part of the gitoxide project that is used already). No `git` program is started.
- **Limits (blueprint S-07, fixed, ADR 0221):** 10 seconds for one blame (the work after the library is done counts too), no object bigger than 1 MiB and no delta chain deeper than 50, at most 50000 runs of lines and 500 authors. The check runs at every object that the library reads (the object store is wrapped) and reads the header first, so an object that claims a huge size is never inflated; the limit also ends a slow disk or a hostile pack. At most 8 requests wait for their turn, further ones are answered `busy`. When a limit ends the blame, the result is discarded and the screen says "too big" or "too slow"; a value is never guessed and a partial blame is never shown. A file whose blame failed is not tried again until the head moves. One blame runs at a time. `.mailmap` is read from the folder as a plain file of at most 256 KiB.
- **Depth.** The blame looks back as far as the depth of the history (12 months by default). Lines that stem from an older commit, and lines of bots, have no author: they count in the denominator of the share and for no person. A commit with a forged old date hides what lies behind it, as with the import. With the depth "all" the whole history is walked, bounded by the 10 seconds.
- **Not applied yet:** the ignore list `.git-blame-ignore-revs` (the library cannot), and the filter of collective commits over 30 files. The main author is therefore the author of the line as the history has it today; the manual says so (it follows with the screen, package 3d part 2).
- **Privacy.** The answer names one person for a file and one for each symbol, as the project shows authors (point 8). There is no list of all authors and no ranking. REST, MCP, CLI and exports carry the pseudonym; a name only for the screen or with "Namen in Exporten und MCP erlauben". An address is stored as the keyed hash of point 12 a, never as text, and the canary suite (point 12 j) covers the command.


## Addendum 2026-12-24: hotspots from the Git history (package 4a)

Status of this addendum: accepted (Anton, 2026-12-24, by card).

- The command `git_history.hotspots` is the Git form of `stats.hotspots`: the files of the newest scan, ranked by commits of the last months times the highest cyclomatic complexity. The period is 3 months by default, at most 60 (months of 30 days); a file counts as often changed from as many commits as the months, at least 3.
- The answer holds paths and numbers only, never an author or a subject, so it needs no proof of the UI and carries no privacy rule of its own.
- Commits that changed more files than the import compares (ADR 0221) carry no files and do not count, which is the filter for bulk commits of the concept.
- Not yet filtered: bots and `.git-blame-ignore-revs` (the import does not read them yet); this stays an open item of the package.
- Paths are those of the repository. A project whose folder is a subfolder of the repository matches no file until the paths are mapped; this is an open item.
- Where Git is switched on, the screen offers the Git source next to the scan source (package 4c); the scan variant stays as the fallback.

## Addendum 2026-12-24: change coupling from the Git history (package 4b)

Status of this addendum: accepted (Anton, 2026-12-24, by card).

- The command `git_history.coupling` is the Git form of `stats.change_coupling` and uses the same counting and the same "hidden" test (no reference in the code between the two files): "shared" is the number of commits with both files, "coupling" is shared divided by the commits of the rarer file, the minimum is 5 shared commits. The period is 12 months by default, at most 60.
- At most the 5000 newest commits of the period are read and `truncated` says when older ones are missing; this bounds the number of pairs (a commit holds at most 30 files).
- Commits that changed more files than `max_files` (default 30) are skipped; commits beyond the import's own limit carry no files (ADR 0221).
- Files without symbols take part (text, SQL, YAML). A file that was deleted since stays in the pairs, because the store does not know the working tree; it has no type. With a language filter only files of the newest scan count.
- The answer holds paths and numbers only, so it needs no proof of the UI. Bots and `.git-blame-ignore-revs` are not filtered yet and paths of a subfolder project do not match (issue 2229).
- Where Git is switched on, the screen shows this view in place of the scan variant (package 4d); the scan variant stays as the fallback.

## Addendum 2026-12-24: knowledge distribution per module (package 5)

Status of this addendum: proposed. Anton chose on 2026-12-24 (by card) to show the persons of a module (mock 125) and not only the bus factor. Label `blueprint-change`, `security-sensitive`. This is the most sensitive package of the concept, so the rules for persons come first.

**Rules for persons (binding for every later change of this screen and its commands).**

- The view judges code, not people. There is no list of persons, no page of one person, no command that takes a person as input, no sort by person and no number that belongs to a person outside of one module. A person appears only as a part of one module: the share of its lines, in the module it is shown for.
- Authors follow the display of the project and the rule of the main author: the screen (with the proof of the UI) shows the name or what the display says; REST, MCP, the console, exports and the editor extension show the pseudonym only (`P-` and 8 digits), unless the project allows names in exports. The display "Off" shows no person at all; the bus factor and the hints stay.
- The pseudonym of a person is the same in every module, so that a reader of the pseudonyms can follow a person through the modules. That is the same weakness as the pseudonyms of the commits (ADR 0263, 4); it is accepted, and it is why the command is not offered to agents with names. A project that wants no such link sets the display to "Off".
- At most five persons are listed for a module, the rest is one line "others" without a name. A person with less than 5 % of the module is part of "others".
- The hints speak about the module ("only one person", "tight", "main author inactive for 14 months"), never about a person. No hint compares persons.

**Numbers.**

- Module means a namespace of the newest scan, the unit of the screen "Dependencies". The lines of a file belong to the first namespace (in alphabetical order) that holds symbols of the file; files without symbols (text, SQL, YAML) are counted for the folder name of their path with the prefix `(files)`, so no file is lost.
- The share of a person is the share of the lines of the module at the head that the blame (package 3d, depth of the history) assigns to the person. Lines older than the depth, lines of bots and files whose blame ended at a limit (too big, too slow) count in the denominator and for nobody. The answer says how many files were left out and why.
- Bus factor: the smallest number of persons whose lines are together more than 50 % of the lines of the module. If lines of nobody are 50 % or more, there is no bus factor (`null`), and the hint says "history too short". "Tight" means a bus factor of 2.
- "Inactive": the person who holds the most lines of the module made no commit for 14 months. With the standard depth of 12 months no such person can be told; the hint appears only when the depth is longer or "all". The manual says so.

**Work.**

- One reading blames all files of the newest scan that have a language pack and at most `KNOWLEDGE_FILES_MAX` (3000) files, one after the other with the limits of package 3d (10 seconds a file, no more than one blame at a time), as a background job with a cancel (`JobKind::GitKnowledge`). The time is not bounded as a whole, but each step is, and the job shows its progress. It runs only when a person starts it in the UI (`git_history.knowledge_read`, Manage right, proof of the UI) and never as part of a scan.
- The result is stored as sums per module and person (table `git_knowledge`, one row per module and person, plus one row per module with its lines and files) together with the head and the time; the blames of the single files are not stored for it, so the limit of 2000 stored blames is not touched. "Delete history" empties the tables, and a new head or another depth makes the stored sums "old": the screen shows them as old and offers a new reading.
- Reading: `git_history.knowledge` (right to read, proof of the UI optional). The answer holds modules with lines, files, the persons as described, main author with share, bus factor and hints, and the state of the stored sums (head, time, old or not, files left out).

**Tests (canary, S-02).** A test repository with a canary name and address: without the display "Name" no name appears in the database file with its WAL, in logs, REST, MCP, console and exports; with the display "Off" the answer holds no person at all; no command accepts a pseudonym as input; the list of a module has at most five persons; the job stops at cancel and at the limit of files, and a file that reached a limit lowers the denominator only.

**Consequences.** The screen (package 5b) is the tab "Knowledge distribution" of the statistics (mock 125) with the notice "Personal data" of the mock; the manual explains the rules above.
