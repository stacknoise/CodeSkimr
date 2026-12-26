# 0301 – A bare member name does not mean TypeScript from a Node script, and does not mean a test or an example from code

Status: accepted by the product owner on 2026-12-26 (decision card; follow-up of ADR 0033 and ADR 0298; the work package for the 567 places in real code that the product owner reported after a full scan with rc.9)

## Context

A member of a receiver whose type level 1 does not know (`row.status`, `file.path`, `data.length`) is resolved by its name alone and stays `probable` with every candidate (ADR 0033). That is the right last resort inside one program. It is wrong across borders that no call can cross.

Measured on the CodeSkimr repository by the product owner (rc.9, full scan with level 2): 862 places stay open, 567 of them in code that is no test. Of these 567, 265 (47 %) are places whose file has no candidate of its own language family, 255 of them in 22 Node scripts (`.mjs`, `.cjs`) under `tools/` whose candidates are fields of TypeScript types of the web interface; 60 more are in code and all their candidates are in tests or examples (`corpus/`, `tests/`, `e2e/`). Level 2 checks these scripts (35 of the 44 JavaScript files hold verified references) but cannot give a type to a value that comes from JSON or from a library, so the places stay open.

A Node script cannot use a TypeScript source file: Node loads `.mjs` and `.cjs` files only, and no build joins them. The web interface is built by a bundler and never loads a script of `tools/`. Production code does not call the helpers of a test or of an example through the bare name of a member either.

## Options

1. Leave it: the places stay open and the dialog explains why. The number does not fall, and the product owner asked for it to fall.
2. Narrow by import closure for every language: a candidate counts only if the file reaches its file through imports. This is the more general rule, but it needs the import graph of every language at level 1 and loses types that come in through a function result (recall), and it cannot be measured in one package.
3. Two narrow rules, each of which names a border that cannot be crossed.

## Decision

Option 3.

- **Node scripts.** A pack may name `extension_families` in `language.toml`: the family of a file with that extension, in place of the family of the pack. The JavaScript pack sets `mjs` and `cjs` to the family `node`. A name written in a file of one family reaches only symbols of files of that family (the existing rule, ADR 0136), so a Node script reaches no TypeScript or TSX symbol and no `.js` or `.jsx` symbol. Files of the family `node` still reach each other.
- **Code and examples.** A file is an example when `is_example_path` says so (the rule that already separates the places in the dialog, ADR 0301 uses it for the resolver too). A member of a receiver of unknown type, written in a file that is no example, never means a symbol of an example file. If this leaves no candidate, the occurrence has no target and no other kind of symbol of that name is tried. A name that a scope, an import or a typed receiver reaches is not affected, and neither is a use from an example or from a test into code.

No `certain` reference changes, because both rules apply only where level 1 has no other evidence than the name.

## Consequences

- Measured in a container on the CodeSkimr repository (full scan with level 2 where `scip-typescript` and `rust-analyzer` run): 809 open places become 591; in real code 501 become 286. The 3,348 `probable` rows that fall away are candidates of the borders above; the `certain` references (25,950 and 284,752 verified) are the same before and after. TypeScript, TSX and Rust stay as they are (123, 114, 122).
- A `.mjs` file that uses a symbol of a `.js` file by a bare member name no longer finds it. A project that mixes both and relies on that sees its places open again, not wrong. Files of one extension stay one family; the key `extension_families` is the lever for other packs.
- A name in code that means a helper in a test folder (a fixture shared by production code) is no longer a candidate by name alone; its imports and typed uses still resolve it.
- The second rule applies to every language. It is measured on Rust and on the full scan of this repository with level 2; Python and C# are not measured yet (the tools of their corpora are missing in the build container, issue #2393). The Python corpus holds no example files, so the rule cannot act there.
- A full scan is needed for the new rules to apply.
