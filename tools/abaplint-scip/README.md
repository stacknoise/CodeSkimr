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
- Defined in the index, where level 1 has a symbol (the importer maps definitions by place and name): classes and interfaces at their definition, methods of interfaces at their declaration, methods of classes at their implementation, constants, forms, instance and static attributes (`DATA`, `CLASS-DATA`, fields at level 1) and `TYPES` of classes and interfaces (type aliases, ADR 0204). Uses are written for everything that is defined, an implementation of an interface method (`zif_x~m`) is a use of that method. Not covered: function modules (no resolved reference of them in abap2xlsx), events, `TYPES` outside classes and interfaces and local variables (level 1 has no symbol for them), components of a `CONSTANTS BEGIN OF` structure (a use is a use of the structure).
- The symbols have the four header fields of SCIP (`scip-abap abapgit abapgit v1`) and the folders of the file as namespaces.

Tests: `node --test tools/abaplint-scip/abaplint-scip.test.cjs` (writer, safe file reading, no network or process in the source). The fixture index `tests/expected.scip` is read
by the decoder in `crates/adapters/scip/tests/scip/abaplint.rs`. To regenerate it after a change
of the script (needs `@abaplint/core` in `NODE_PATH`):

```
cd tools/abaplint-scip/tests && node ../abaplint-scip.cjs --project fixture --files files.txt --output expected.scip
```

## Updating the pinned abaplint version

`package.json` and `package-lock.json` in this folder pin the abaplint version that the CI installs
(`npm ci --ignore-scripts`). Dependabot does not watch this folder, so a new version is updated by hand:
set the version in `languages/abap/language.toml` (`min_version` and `install_hint`), in the install hints shown to users (`locales/de/tools.ftl`, `locales/en/tools.ftl`, `docs/manual/de/indexer.md`, `docs/manual/en/indexers.md`), in `package.json`, and refresh the lock file
with `npm install --ignore-scripts --install-strategy=nested --package-lock-only`. Look at the `resolved`
lines of the lock file diff. The CI fails if `package.json` and `min_version` differ.
