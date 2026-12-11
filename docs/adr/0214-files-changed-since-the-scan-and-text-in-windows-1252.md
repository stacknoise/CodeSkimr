# 0214 – Files changed since the scan, and text in Windows-1252

Status: accepted (Anton, 10 December 2026, card in the thread; stage-2 columns are converted, chosen on an earlier card). Label `blueprint-change`. Findings B-2, B-3 and E-1 of the code review of 10 December 2026. Follow-up of ADR 0093 (unchanged snapshot, files left out for good) and ADR 0102 (scope).

## Context

1. **B-2.** `explorer.source` reads the lines of a declaration from the file as it is today, with the line numbers of the scan. `symbols.compare` does the same. Neither says that the file changed since the scan; marks that no longer fit are dropped without a word. Only `symbols.explain` checks the content hash (`stale`, notice `explain-stale`).
2. **B-3.** After a scan has left a file out for good (`PRS-101`), every query command says "Files changed since the last scan", also when nothing changed: the check compares the files found with the files of the snapshot, and the left-out file is not in the snapshot, so it counts as new.
3. **E-1.** A file that is neither valid UTF-8 nor UTF-16 with a byte order mark (`decode`, `FolderText`) is left out with `PRS-101`. Older ABAP, Java and C# trees are often in Windows-1252; for CodeSkimr every such file is invisible (no symbols, no usages). The explorer reads lines with `from_utf8_lossy`, the parser with `decode`; the two agree only for valid UTF-8, so columns (bytes of the text that was parsed) already differ for UTF-16 files.

## Decision

1. **One check for "changed since the scan".** A function `changed_since_scan(root, path, stored hash)` (today in `symbol_explain.rs`) moves to its own module and is used by `symbols.explain`, `explorer.source` and `symbols.compare` (per side). The answers get `stale: Option<bool>`: `true` if the hash of the file now differs from the hash in the snapshot, `None` if one of the two is unknown. The screen shows the notice of the explain screen (one text, key `source-stale`, de and en) above the code, also in the compare view; the console prints the line `cli-explain-stale` for `compare` as well. Marks and colours that no longer fit are still dropped.
2. **A file left out for good is not a change (B-3).** The freshness check of the query commands reads the files together with the files left out for good (`latest_state`) and takes a left-out file as unchanged if hash and language are as stored, as the scan does (`unchanged_snapshot`). A left-out file that did change still makes the answer stale.
3. **Windows-1252 as fallback (E-1).**
   - The reading order: UTF-8 (with or without BOM), UTF-16 with BOM, then **Windows-1252** if the bytes hold no NUL byte. Bytes that Windows-1252 leaves undefined (0x81, 0x8D, 0x8F, 0x90, 0x9D) map to the control characters of the same value, as browsers do. A file with a NUL byte and no BOM stays `PRS-101` (probably binary).
   - One decoder (`codeskimr_domain::text`, no new dependency; the 32 characters of 0x80–0x9F are a constant table in `text.rs`) is used by the parser, the line reader of the explorer (`FolderText`) and the code reading of the other screens. So columns mean the same everywhere: **bytes of the decoded UTF-8 text**. The explorer reads the file whole (up to the existing byte limit) and decodes it before it splits lines; this also fixes the lines of UTF-16 files.
   - The scan does not leave such a file out. It records "read as Windows-1252" per file (migration `0050`, column `files.legacy_text`, taken over with the file by incremental scans) and counts the files in one warning, new code `PRS-105 file_read_as_windows_1252` (severity warning). The scan summary, the console and the list of scan warnings show it like `PRS-103`; naming the files in the explorer is not part of this decision.
   - The content hash stays the hash of the bytes of the file.
4. **Stage 2 results are converted.** The SCIP import, which every stage-2 indexer uses (also abaplint through its SCIP output), takes indexer columns that count bytes of the raw file. For a file read as Windows-1252 every raw byte is one character, so a raw column maps to the decoded column by adding the UTF-8 length of each character before it (one byte below 0x80, two bytes above). The import treats such a document as counting characters and converts it with the conversion it already has for other encodings; a place that lies outside its line is dropped and counted as other unmatched places are.
5. **No switch.** There is no setting to turn the fallback off; a file that would be misread is rare, and the warning counts the files.

## Alternatives

- Only a warning, no reading (status quo plus a hint): rejected, the file stays invisible.
- Detect other legacy encodings (Windows-1250, Shift-JIS, …): rejected for now, wrong guesses are silent; the code `PRS-101` stays for files that fail the rules above.
- Convert the file to UTF-8 on disk: rejected, CodeSkimr never changes the project (blueprint S-05).

## Consequences

- Legacy files appear with symbols and usages and a visible warning.
- Files that earlier scans left out with `PRS-101` are read again by the first scan after the update: a snapshot written by another program version is not confirmed as unchanged (ADR 0093, addendum of 2 December 2026).
- New error code `PRS-105` in `errors/error-codes.toml`, text in `locales/*/errors.ftl`; `docs/error-codes.md` regenerated.
- Manual: the page about scans names the warning and the note in the explorer and the comparison (no internals); `docs/server.md` and `docs/storage.md` describe the one reader and the new column.
