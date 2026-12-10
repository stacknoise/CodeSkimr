# 0175 – Dart in the basic tier

Status: accepted (decision of Anton of 2026-12-04, card "ADR 0175 annehmen")

## Context

The product owner asked for Dart (and Flutter code) as a new language on 2026-12-03. ADR 0011 defines the tiers, ADR 0020 how basic-tier grammars are compiled in. A Dart grammar for Tree-sitter exists on crates.io.

## Options

1. `tree-sitter-dart` 0.3.0 (`nielsenko/tree-sitter-dart`, MIT): covers Dart up to 3.13 (records, patterns, class modifiers, extension types), uses `tree-sitter-language` 0.1 and works with the workspace's `tree-sitter` 0.27 (chosen).
2. `willbooster-tree-sitter-dart` 25.0.1 (MIT): a second grammar crate. Not chosen: it names no Dart version it covers, the other one states Dart 3.13.
3. Vendor a grammar like ABAP (ADR 0113). Rejected: a maintained crate exists, no need for `unsafe` or a copy.

## Decision

1. **Dart is a basic-tier language** (`languages/dart/`, `tier = "basic"`), loaded on first use like the others (ADR 0020, 0059). Extension `.dart`; project files `pubspec.yaml` (so Flutter projects need nothing extra); test files `*_test.dart`, `test/`, `integration_test/`.
2. **New dependency** `tree-sitter-dart` 0.3 (MIT, cc build, optional behind `basic-grammars`); one grammar constant and one line in `grammar.rs`, as ADR 0020 prescribes.
3. **Mapping** as in `docs/language-packs.md`: classes (all modifiers), extensions and extension types are `class`, `mixin` is `trait`, getters are `property`, `final`/`const` with a value are `constant`. Constructors are named `Type.name`. A name that starts with `_` is `private` (library privacy, which is nearly always the file), every other name `public`; this is the one visibility rule of the basic tier because Dart has no keywords for it.
4. **Metrics:** comments and decision points (`if`, `for`, `while`, `do`, `case`, `catch`, `?:`, `??`, `&&`, `||`, also the collection elements `if` and `for`); no Halstead counts, so no MI.
5. **Corpus:** `dart-lang/collection` (BSD-3-Clause), `lib/`, 29 files. The class count was checked against an independent count of the source text (61 of 62 by text; the 62nd, `abstract /*mixin*/ class BoolList`, only by the grammar). The other counts are the measurement of the pack and are not independently verified, which is acceptable for the basic tier.
6. **Generated code** (`*.g.dart`, `*.freezed.dart`) is scanned like other code; it can be left out with the scope setting of the project.

## Consequences

- Level 1 only: no indexer, so references are by name. Calls and object creation (`new`, `const`) are references; imports, `part` and type uses are not yet.
- **Full tier is realistic, but a work package of its own.** It needs: type uses and `extends`/`with`/`implements` as references (inherit/implement), imports and `part`/`part of` for module resolution (`package:` URIs map to `lib/`), a locals/scopes query, Halstead and cognitive complexity queries, doc comments (`///`), `static` flags, setters and the `[]` operators, and a level 2 indexer. An indexer exists in principle (`scip-dart`, built on the Dart analyzer), but it needs the Dart SDK and a resolved `pub get`, and its maturity must be checked first. The basic tier already gives the explorer, statistics, conventions and the similarity search for Dart.
