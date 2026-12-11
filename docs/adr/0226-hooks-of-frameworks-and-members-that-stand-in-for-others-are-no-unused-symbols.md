# 0226 – Framework hooks and members that stand in for others are no unused symbols

Status: accepted (decision of Anton of 2026-12-11); first proposed (feedback on `find_unused` after a check at a TypeScript and Python project, 2026-12-11; the same class of feedback came with 1.1.0-rc.9)

## Context

`find_unused`, `codeskimr unused` and the statistics list a symbol when no usage was found (ADR 0081, ADR 0101). ADR 0151 already leaves out constructors, members that say they override (`override`, `@Override`, a Rust `impl` of a trait) and the entry points that a pack names. A check of the answer on a real project found four kinds of symbols that are listed although the code uses them:

1. **Hooks that a framework calls by name**: the life cycle of web components (`connectedCallback`, `disconnectedCallback`), of Lit elements (`render`, `willUpdate`, `updated`, `firstUpdated`) and of Lit reactive controllers (`hostConnected`, `hostDisconnected`).
2. **Members that stand in for a member of a base type, without saying so.** TypeScript before 4.3 and a project without `noImplicitOverride` write no `override`; Python has no keyword; a base type that stands outside the project (`LitElement`) gives the keyword nothing to point at. A call goes through the base type, so no usage of the member itself is found.
3. **Implementations of interfaces by structure**: a Python `Protocol` or a Go or TypeScript interface is met by every class that has the methods, without naming it. Calls go through the interface.
4. **Helpers that only tests use**: files such as `dial.testing.ts` hold fakes and builders and no pack knows them as test files.

## Decision

1. **Hooks (1).** The packs `typescript`, `tsx` and `javascript` get an `[entry_points]` table with the names above. Two keys are new: `members_only` (default `false`; `true` marks methods only, so a free function `render` is not an entry point) and `modifiers` (keywords that make a method or property an entry point; `override` for TypeScript and TSX, so a member that says it replaces a member of a library type is not listed, whether or not the base type is in the project). The scan marks the symbol as before (`is_entry`, ADR 0151).
2. **Replacing members without a keyword (2).** When the statistics of a snapshot are counted, a member of a type that has a base type in the project (a reference of kind `inherit` or `implement`, direct or through further bases), with the name and kind of a member of that base and written in the same language, is read as overriding (`SymbolFacts::overrides`), as if the keyword had been written, so it is no longer listed. The step reads the finished snapshot (`mark_standing_in` in the domain, called where the storage loads the facts), not the resolution of a scan: a rule of the resolver would depend on which names an incremental scan resolves again, and the incremental scan must give the references of a full scan.
3. **Structural implementations (3).** In the same step, a class or struct that holds a method of the name of every method of an interface is read as implementing it: its members of those names are overriding. An interface without a method is not looked at. An interface whose rarest method name is held by more than 64 classes (`MAX_STRUCTURAL_IMPLEMENTORS`) tells none of them from the others and is skipped. The rule applies to every language that has interfaces; where interfaces are implemented by name (Java, C#) an explicit base list exists anyway, and the rule can only name a class that holds every method of the interface, so it errs towards "used", which ADR 0151 prefers.
4. **Test helpers (4).** The test patterns of `typescript`, `tsx` and `javascript` get `**/*.testing.<ext>`. Symbols there are test code and are left out of the ranking unless `include_tests` is set.

## Not decided here

- A public symbol that production code does not use but a test does (a helper that only `dial.test.ts` calls) is still listed as unused in production code. That is the meaning of the ranking (ADR 0081: usages of production code count, tests only with `include_tests`), and the answer to the finding is a different one: the symbol is *only tested*. A separate reason for such rows is proposed to the product owner and not part of this change.
- A framework outside the list (Vue, Angular, Django): a pack file gets the names it needs; the project exception list (ADR 0101) covers one-off cases.

## Consequences

- The names of the hook list (`render`, `update`, `updated`) are common. In TypeScript, TSX and JavaScript every method of such a name is an entry point, also in a class that has nothing to do with Lit or web components; the pack cannot tell the base class. This errs towards "used" (ADR 0151). Narrowing the rule to classes that derive from `HTMLElement` or `LitElement` would need the base list in the pack and is not part of this change.
- The numbers of `find_unused` and the statistics fall on projects with web components, Lit, Python protocols and class hierarchies. `docs/mcp.md` and `docs/language-packs.md` say so.
- The base member keeps its own count: no reference is added, only the flag of the replacing member changes. The structural rule makes no usage out of an implementation, it only keeps it out of the list.
- A member that only has the name of a base member (an unrelated method that happens to be called `update`) is also not listed. That is the price of the name-based rule and is in the direction ADR 0151 chose.
- The pack text changes (naming rules), so the first scan after the update is a full scan; the statistics of the rules of 2 and 3 are counted again with every scan.
- Cost: one pass over the symbols when the statistics are counted, linear in the number of members, plus one lookup in a name index per interface.
