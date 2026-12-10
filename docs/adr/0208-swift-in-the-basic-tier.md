# 0208 – Swift in the basic tier

Status: accepted (decision of Anton of 2026-12-10, card "ADR 0208 annehmen")

## Context

The product owner asked on 2026-12-10 which further languages come next (Objective-C, R, Swift, PHP, Ruby) and chose Swift as the next basic-tier language. ADR 0011 defines the tiers, ADR 0020 how basic-tier grammars are compiled in, ADR 0175 is the pattern for a language that is added this way (Dart). The product owner has no Mac; level 2 for Swift would need the Swift toolchain and is not part of this package.

## Options

1. `tree-sitter-swift` 0.7.4 (`alex-pinkus/tree-sitter-swift`, MIT): the grammar of the Swift ecosystem, uses `tree-sitter-language` 0.1 and builds with the workspace's `tree-sitter` 0.27 (chosen). It ships `queries/highlights.scm`, which the pack takes over.
2. `npezza93-tree-sitter-swift` 0.4.4 and `devgen-tree-sitter-swift`: forks of the same grammar. Not chosen: older or without a statement of what they change.
3. Vendor a grammar (ABAP, ADR 0113). Rejected: a maintained crate exists.

## Decision

1. **Swift is a basic-tier language** (`languages/swift/`, `tier = "basic"`), loaded on first use (ADR 0020, 0059). Extension `.swift`; project file `Package.swift`; test files `*Tests.swift`, `*Test.swift` and `Tests/`.
2. **New dependency** `tree-sitter-swift` 0.7 (MIT, `cc` build, optional behind `basic-grammars`); one grammar constant and one line in `grammar.rs`.
3. **Mapping** (as in `docs/language-packs.md`): `class` and `actor` are `class`, `struct` is `struct`, `enum` is `enum` with its cases as `enum_member`, `protocol` is `trait`, `typealias` is `type_alias`. A function at the top of a file is a `function`, in a type or protocol a `method` (operator functions too, named by the operator). `init` is a `constructor` named `init`. A computed property and a property of a protocol are `property`; `let` with a value is a `constant`; any other stored property of a type is a `field`; at the top of a file `let` with a value is a `constant` and any other variable a `property`.
4. **An extension is a container, not a symbol of its own** (ADR 0039, as a Rust `impl`): its members get the qualified name `Type.member` and are children of the type when it is declared earlier in the same file. This is deliberate. Extensions mostly extend types that live in another file or in the standard library (`extension Array where Element == Int`); a symbol named like the type would stand next to the type and confuse every search by name. The name is the last part of the extended type (`extension Outer.Inner` gives `Inner`). A request for extensions as symbols of their own needs a new decision.
5. **Visibility** from the keyword: `open` and `public` are `public`, `package` and `internal` are `internal`, `fileprivate` and `private` are `private`; without a keyword a declaration is `internal`. `private(set)` is not read (the declaration stays `internal`). A case of an enum has no visibility, because it takes the access of its enum, which the pack cannot read; the same holds for members of a protocol without keyword, which show `internal` although the protocol may be public. `static` and `class` are the static keywords.
6. **Metrics:** comments and decision points (`if`, `guard`, `for`, `while`, `repeat`, every `case` of a switch (one per case, `default` not), `catch`, `?:`, `??`, `&&`, `||`); no Halstead counts, so no MI. **References:** calls by name, plain (`f(x)`, `Type(x)`) and by member (`a.f(x)`); no receivers, no type uses, no imports.
7. **Corpus:** `Alamofire/Alamofire` (MIT), `Source/` and the three `Package*.swift`, 47 files. No Swift parser was reachable from the build environment, so the counts of classes and actors (49), structs (64), enums (47), protocols (27), type aliases (39), initialisers (116) and functions (797) were checked against a count of the source text (declarations at the start of a line, comments and strings removed); all seven agree. The other counts are the measurement of the pack and are not independently verified, which is acceptable for the basic tier.

## Consequences

- Level 1 only, no indexer: references are by name. `subscript`, `deinit`, `associatedtype`, `macro`, operator declarations and `#if` branches are not symbols or are read as the grammar reads them.
- **Full tier is a work package of its own.** It needs type uses, `inherit` and `implement` edges, imports and module resolution (Swift Package Manager targets), doc comments (`///`), a locals query, Halstead and cognitive complexity queries and a level 2 indexer (`scip-swift` does not exist in a maintained form; the compiler's index store would have to be read, on macOS or Linux with the toolchain).
