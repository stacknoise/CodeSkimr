# 0164 – Name the folders the build tool of level 2 writes into

Status: accepted (decision of Anton of 2026-12-02: "Ja, Hinweis im Bericht"). Feedback on 1.1.0-rc.8.

## Context

The indexer of C# (`scip-dotnet`) restores and builds the project. The build writes `obj` and `bin` next to every project file. A user who runs level 2 for the first time does not expect that a scan changes folders of the project; the consent text says that build tools run, but not where they write.

## Options

1. Nothing (as before).
2. A note in the report of the scan, naming the folders.
3. A confirmation before the run. Rejected: level 2 is already confirmed per project (ADR 0033), a second question for the same fact is noise.

## Decision

Option 2. The language pack names the folders in `[indexer] writes_folders` (C#: `obj`, `bin`; the other packs: none). The summary of a scan adds a line to each language that level 2 checked: "the build tool of C# writes into these folders of the project: obj, bin". `scan --json` carries the list as `build_folders` in the entry of the language (empty for a skipped language and for a pack that names no folder). The names are those of the pack, the scan does not look at the disk, and a folder that does not exist (yet) is named too: the note says where the tool writes, not what it wrote.

## Consequences

- `IndexerSpec` gets `writes_folders`; the pack manifest accepts the key (optional).
- Texts in German and English (`cli-scan-level2-build-folders`).
- The UI list is not changed; the project list already shows the level 2 state.
