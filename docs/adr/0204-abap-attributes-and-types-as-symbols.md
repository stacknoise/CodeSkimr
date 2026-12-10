# 0204 – ABAP: attributes and types of a definition are symbols

Status: proposed (pull request of issues #1318 and #914; the product owner decides with the merge). Labelled `blueprint-change`: ADR 0113 gave the basic tier of ABAP no new symbol kind beyond the ones of the first step.

## Context

Only the constants of a class were symbols (ADR 0129). `DATA` and `CLASS-DATA` attributes and `TYPES` were not, so their usages could not be listed and a class that only uses its own attributes looked as if it had no state. Issue #914 asked for the bare name of an attribute inside its own class to be found; ADR 0129 did that for constants through the mechanism `@file_bound`, but the attributes had no symbol that a name could point at. Issue #1318 asked for the symbols themselves.

## Decision

- **Symbols.** In `symbols.scm` the entries of `DATA` and `CLASS-DATA` inside `CLASS ... DEFINITION` and `INTERFACE` are `field`s, the entries of `TYPES` there are `type_alias`es. A variable that a method declares is no symbol (the flat grammar puts it in the implementation, which the query does not match). Structures are grouped as in ADR 0129: `BEGIN OF s` is the symbol `s` and opens a group, `END OF s` is none, and the components are named `s-a`. The same markers (`@group.open`, `@group.close`), no new mechanism.
- **Reads.** `file_bound_kinds` of the pack is `["constant", "field"]`: a bare name that the same file declares as an attribute is a read of it. `TYPE name` finds a type alias through the existing type use.
- **No visibility.** As for the other symbols of the pack, the sections of a class are not in the grammar, so the symbols carry none.
- **Limits.** A variable of a method with the name of an attribute of the same file counts as a read of the attribute (the grammar does not tell the scopes apart; the resolver gives the match as `certain` only if there is one candidate). An attribute that a base class declares in another file is not found by its bare name. The result type of a method call is still not known, so `x->m( )` after `DATA(x) = zcl_y=>get( )` stays a guess by name; that part of #1318 needs a declared return type and stays open (issue #1318 keeps it, ADR 0206). `DATA gv.` without a type and `DATA gv(10)` with a length in brackets are no symbols: the entry has no second word that the query can read.
- **No new dependency, no new error code, no new key.**

## Consequences

- The corpus abap2xlsx counts 541 fields (545 entries of `DATA` and `CLASS-DATA`, less four `END OF`) and 368 type aliases (433 entries of `TYPES`, less 65 `END OF`), checked with an independent count over the source text.
- Statistics and "without usage" list attributes and types. An attribute that nothing reads is reported like an unused constant.
- A scan reads every identifier once more already (ADR 0129); the new patterns add a few matches per class definition.
