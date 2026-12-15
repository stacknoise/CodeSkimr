# HTML export (WP-75)

`codeskimr export <project> --html <file>` writes one self-contained HTML file with the explorer, the usages and the quick search of a scanned project. The file needs no server and no network: it can be opened from disk, mailed or put into a wiki. Its purpose is documentation and the planning of changes.

## Use

In the browser UI the button "Export HTML" in the top bar (`web/src/features/export/`) and the quick-search entry "Export project as HTML" run `export.html` through the session of the UI (with its token) and hand the page to the browser as a download named after the project. Both need a scan.

```
codeskimr export <project> --html <file>
```

`<project>` is the id of the project (`projects.list`) or the folder or Git URL it was scanned from. The project must have been scanned. The newest snapshot is exported. The command prints where the file went and how many symbols it holds. A file that exists is replaced.

| Code | Meaning |
|---|---|
| `PRJ-201` | the project is not registered |
| `MCP-203` | the project has not been scanned |
| `EXP-201` | the built export page is missing, see below |
| `EXP-501` | an export of the project is already running |
| `EXP-502` | the project has more references than `export.max_references` (default 600000) |
| `EXP-601` | the file cannot be written |

## Structure

- The action is the registered command `export.html` (`crates/app/src/ui_commands/export.rs`, permission `read_source`, so the route needs the installation token). The CLI runs it through `Registry::execute`; the local server exposes it as `POST /api/v1/commands/export.html` and answers `{ "html": …, "symbols": … }`. It reads through the commands `explorer.outline`, `explorer.symbol`, and `usages.query`, so the page shows exactly what the browser UI shows and nothing is computed twice.
- The page is the built UI. `npm run build` in `web/` makes a second build (`vite build --mode export`, `web/vite.export.ts`) with the script, the styles and all assets inlined into `dist/export/export.html`. That file has one place for the data (`__CODESKIMR_EXPORT_DATA__`); the command finds it below `ui.dir`, in `export/export.html`, if that folder exists, and else in the files embedded in the program, and fills it. Without either the command stops with `EXP-201`.
- In that build two modules of the UI are swapped: `shared/api/commands.ts` (the call of the server) for `export/commands.ts`, which answers from the embedded data, and `app/router.ts` for a router that keeps the screen in the address fragment (`#/usages`), because a file cannot take another path. The screens do not know the difference.
- The data is JSON in a `<script type="application/json">` element. `<` is written as `<`, so no text of the project can end the element. The bundle is made safe for the same reason (`</script`, `<!--`).

## What the page holds

The tree of layers, namespaces and types; for every type and member the breadcrumb, metrics, signature, documentation comment, file and line range; for every one of them its usages (callers and callees, direct usages only, tests included, with the filters of the toolbar applied in the page); the impact of a change; the kept AI explanation texts (output `explanation` only, never the pseudocode) of the symbols whose text still matches the code now (digest check through `SymbolFreshness`; needs the right `explain_ai`, without it the page has none, ADR 0212 addendum 2026-12-15); the name, commit and date of the scan.

**Not in it:** source text (the declaration bodies, `explorer.source`; the pane says so), the folder or address of the project, the installation token or anything from the keystore. Source text would need `read_source` (ADR 0035); a later option would have to ask for that on purpose.

**Note:** signatures, documentation comments and explanation texts are text from or about the source (an explanation may quote code). If a project keeps secrets or internal remarks in them, they are in the page too. Check a page before it leaves the team.

## Unchecked usages

Every usage keeps its `verified` and `confidence` fields. The usages screen of the page shows the same pills as the app (`unchecked`, `presumed`) and the same notice while no hit of the answer is verified (ADR 0033). The export carries the real `verified` flag and `level2` state of the stored references, so a project whose files an indexer checked shows verified pills. The strip under the top bar of every screen counts the verified and unchecked direct usages of the whole export, so a page that is read months later still says how far it can be trusted.

## Limits

- The page is a snapshot. Scanning, adding projects and the settings are not part of it.
- Only types and the members of types are listed, like in the explorer; free functions outside a type are not.
- The quick search is a plain match on names (start, part, letters in order), not the ranking of the server.
- The size grows about linearly with the number of references: only the direct usages of every symbol are embedded, so the depth select of the usages screen is not offered. Walks through other symbols grow far faster than the project and stay with the app.
- A project with more references than `export.max_references` (default 600000, about 150 MB of page) is refused with `EXP-502`; only one export per project runs at a time (`EXP-501`).
- The commands read the newest snapshot one after another; a scan that finishes during an export can mix two snapshots. Export while no scan runs.
