# 0122 – Warn about files that the parser reads with syntax errors

Status: accepted (the warning was chosen by the product owner on 2026-11-24 as part of option A of issue #705; he left the time open and the project is past 1.0 now)

## Context

Tree-sitter reads a file with a syntax error anyway and marks the broken place with an error node. Symbols and usages after that place can be missing or wrong. ADR 0094 prepared one known case (C# null-conditional assignment); the scan still said nothing about any other file the parser could not read completely, so a missing usage looked like an accurate "no usages" (issue #713, "make recall visible").

## Decision

1. **Detect.** The analyzer marks a file when the root node of its syntax tree has an error (`has_error`). The file stays in the result with everything the parser found; nothing is left out.
2. **Warn.** A scan reports one warning `PRS-103` (`file_syntax_errors`, class 1, severity `warning`) with the number of such files in the snapshot, changed and kept ones, like `RES-301`. It is stored in `snapshot_warnings`, shown in the summary of `codeskimr scan` and in `--json` under `warnings`, and carried by `projects.list` and the MCP project answer like every other warning. Texts exist in German and English.
3. **Keep for unchanged files.** The flag is a column of `files` (`syntax_errors`, schema version 29, `0` for older rows). An incremental scan copies it with the row of a file it does not analyse again, so the count stays right without reading the file. A scan that finds nothing changed confirms the stored warnings.
4. **No file list yet.** This decision covers the count. Listing the files in the scan summary and on the tab "Scan" follows in a separate change; the list comes from the flag, so no further schema change is needed.

## Consequences

- No new setting, no new dependency, no change of what is analysed.
- A language pack whose grammar is incomplete can make the count high for valid code. That is the information the warning is for; it is no failure of the scan and does not stop it.
- Snapshots written before show no warning until their files are analysed again; a full scan is enough.

## Addendum: the file list on the tab "Scan"

The list that decision 4 left open is made. The command `scans.syntax_errors` (read-only, REST) returns the flagged files of the newest scan with path, language, lines and their first symbol that is not a namespace or module. The tab "Scan" shows them in a table that sorts by every column and has a handle for every column width, and the symbol is a button that opens it in the explorer (`explorer.locate`); a file in which the parser found no symbol has a greyed-out button with the reason as its tooltip. No schema change was needed. The summary of `codeskimr scan` stays a count; the console lists the files with `codeskimr syntax-errors` (same answer as the REST command, text or `--json`), so console and UI can do the same. The MCP tool `find_syntax_errors` (read-only, `project?`, `limit?`) answers the same list for agents.
