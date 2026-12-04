# abaplint-scip

Level 2 indexer for ABAP (ADR 0180). It reads the files that CodeSkimr names, lets
[abaplint](https://abaplint.org) (`@abaplint/core`, MIT) resolve them and writes a SCIP index.

```
node abaplint-scip.cjs --project <dir> --files <list> --output <file>
```

- `<list>` holds one project-relative path per line (`/` only). The script reads nothing else: it
  never walks the folder, starts no process and opens no connection. Every file, `abaplint.json` too, must be a normal file below the project after links are resolved (one file, so one hash covers it all). From `abaplint.json` it takes
  the SAP release only.
- `@abaplint/core` is found through `NODE_PATH` (CodeSkimr sets it from the tool check, ADR 0180).
- One file, no dependencies of its own (it writes the protobuf by hand); the project root in the index is the fixed text `file:///project`, never a real path.
- Covered: classes, interfaces, their methods, attributes and constants, forms. Not covered yet:
  function modules, `TYPES` outside classes and interfaces, local variables, and the implementation
  of an interface method (`METHOD zif_c~ping`), which abaplint reports as a use of the interface, not
  of the method (the fixture tests this limit).

Tests: `node --test tools/abaplint-scip/abaplint-scip.test.cjs` (writer, safe file reading, no network or process in the source). The fixture index `tests/expected.scip` is read
by the decoder in `crates/adapters/scip/tests/scip/abaplint.rs`. To regenerate it after a change
of the script (needs `@abaplint/core` in `NODE_PATH`):

```
cd tools/abaplint-scip/tests && node ../abaplint-scip.cjs --project fixture --files files.txt --output expected.scip
```
