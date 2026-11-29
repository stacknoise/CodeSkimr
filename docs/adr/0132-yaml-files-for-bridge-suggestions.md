# 0132 – Reading YAML interface files for bridge suggestions

Status: proposed (work package #939 of ADR 0126, point 5; needs a new library; the product owner decides by card)

## Context

`bridges.suggest` drafts bridge rules from `OpenAPI` and Swagger files in JSON (`openapi*.json`, `swagger*.json`), from `.proto` files (ADR 0126) and, with ADR 0130, from route attributes in code. Most `OpenAPI` files in real projects are YAML (`openapi.yaml`, `openapi.yml`, `swagger.yaml`), not JSON, so the largest group of contract files is not read today. `docs/server.md` says so: "YAML files are not read yet; that needs a library for it and its own decision."

The workspace has no YAML library (checked in `Cargo.lock`: no `yaml-rust2`, `saphyr`, `serde_yaml` or similar). A YAML parser is not small: anchors, aliases, multi-line strings, flow and block styles and several scalar types make a hand-written reader for "just the `paths:` block" fragile. A new dependency needs an ADR and the label `new-dependency` (CLAUDE.md, rule 10); the licence check of `deny.toml` accepts only permissive licences.

What the reader needs is small: parse a document to a tree, then walk `paths`, the methods below it and the `operationId` of each. It never writes YAML, and it never needs typed structs.

## Options

Figures from crates.io on 2026-11-29 (to be checked again in the pull request with `cargo deny` and `cargo tree`).

1. **`yaml-rust2` (proposed).** Pure Rust YAML 1.2 parser with a dynamic `Yaml` tree. Version 0.13.2, updated 2026-11-21, about 80 million downloads, licence `MIT OR Apache-2.0`, three direct dependencies (`arraydeque`, `encoding_rs`, `hashlink`), no `serde`. Its loader clones the node of an alias (`Event::Alias` in `yaml.rs`), so the loader of the crate (`load_from_str`) would expand a document of nested aliases (a "billion laughs" file) without bound; see decision point 1 for how the reader avoids that.
   - Pro: pure Rust, no `unsafe` of its own that matters for us, small, widely used, still maintained; the tree is what the reader needs; no `serde` layer.
   - Con: a dynamic tree without typed access, so the walk is written by hand (about 40 lines); the crate is a fork of an older one, so its history is less simple than a first-party library.
2. **`saphyr`.** The successor of `yaml-rust2` by the same line of authors, YAML 1.2, version 0.4.1 (updated 2026-11-25), about 3.6 million downloads, `MIT OR Apache-2.0`, five direct dependencies (`encoding_rs`, `hashlink`, `ordered-float`, `saphyr-parser`, `thiserror`).
   - Pro: the most current line, nicer typed accessors.
   - Con: a pre-1.0 API that still moves, more dependencies, far fewer users today.
3. **`serde_norway`** (a fork of the archived `serde_yaml`). Version 0.9.42, last release 2024-12-21, `MIT OR Apache-2.0`, built on `unsafe-libyaml-norway`, a translation of the C library `libyaml` with `unsafe` code.
   - Pro: reads straight into `serde_json::Value`, so the existing reader would not change.
   - Con: `unsafe` code in the dependency chain, no release for almost a year, and a fork of a fork. `serde_yaml` itself is deprecated and archived (`0.9.34+deprecated`); `serde_yml` is marked unmaintained by its author and must not be used.
4. **A reader of our own** for the subset that `OpenAPI` files use. No dependency, but every real file with an anchor, a multi-line key or a flow style that we did not foresee gives a wrong draft or none, and the reader becomes code that needs its own tests for a language we do not own. Not recommended.
5. **No YAML.** The user writes the rule by hand or converts the file to JSON. No work, but the most common contract format stays out of the suggestions.

## Decision (proposed)

Option 1, `yaml-rust2`, behind one small function.

1. **Where it lives.** `bridge_yaml.rs` in the app crate, next to `bridge_proto.rs` and `bridge_routes.rs`. It does not use the loader of the crate. It reads the events of the parser (`Parser` with a `MarkedEventReceiver`) and builds a `serde_json::Value` itself (maps with text keys, lists, texts, numbers, booleans, null), so `drafts_from_openapi` is used unchanged. The reader counts the nodes it builds; an alias counts as the whole size of the node it points to, so a document of nested aliases passes the hard limit of 200 000 nodes after a few steps. A file that passes it is not read (no draft, no error) and the node it would have copied is never cloned. The reader stops at the end of the first document; later documents of the same file are ignored.
2. **Which files.** `openapi*.yaml`, `openapi*.yml`, `swagger*.yaml`, `swagger*.yml`, under the same limits as the JSON files (6 folders deep, 20 files per kind, 8 MB each). Only the first YAML document of a file is read.
3. **No new rule for the user.** A YAML draft is the same draft as a JSON one: the `source` is the file, the languages stay open, only a saved rule links anything (ADR 0126, point 6).
4. **Dependency hygiene.** The pull request carries the label `new-dependency` and one sentence of justification (CLAUDE.md, rule 10). `cargo deny` must pass without a new entry in `deny.toml`; if it does not, the decision falls back to option 5 until a new ADR says otherwise. The library is used only in the app crate, never in the domain or the application crate (blueprint 4.2).
5. **Budget.** A file is parsed once per question, with at most 200 000 nodes. At most 20 files of 8 MB are read, as for JSON; the parse of 8 MB must stay well below one second, which the package measures, also with an alias bomb, and states in its pull request. Only `arraydeque` is new in `Cargo.lock` (`encoding_rs` and `hashlink` are already there); whether the `encoding` feature of the crate stays on is decided in the package.

## Consequences

- New: one dependency (with its small tree) in the app crate, `bridge_yaml.rs`, tests with real-looking YAML files (anchors, flow style, comments, multi-line strings, a file that is no `OpenAPI`, a second document in the same file) and with an alias bomb that must be refused quickly and without much memory, a changed note in `docs/server.md` and `docs/bridges.md`, the label `new-dependency` on the package.
- Not covered: YAML files that are not `OpenAPI` (`asyncapi`, CI files), several documents in one file, and `$ref` into other files; the reader sees `operationId`s in the file itself.
- If the product owner prefers option 5, the package #939 is closed and the sentence "YAML files are not read yet" stays in `docs/server.md`.
