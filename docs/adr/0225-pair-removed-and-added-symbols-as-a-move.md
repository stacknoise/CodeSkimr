# 0225 – Pair a removed and an added symbol as a move, and tell a changed value from a changed signature

Status: accepted (the product owner chose "pair and check the usages" on a decision card on 2026-12-11). Changes ADR 0097, decision 3 ("a renamed or re-homed symbol is removed and added; the comparison never guesses"). Label `blueprint-change`.

## Context

A type was moved to another file and another namespace (a layer violation was fixed by giving it a new home). Its qualified name changed, so the key of ADR 0068 (kind, qualified name, parameter types) no longer matches. The comparison reports the type and each of its members as *removed* and again as *added*. The impact view then lists every use of the old members as an open place ("sure", "not touched"), although the same holder still uses the new symbol. The checklist is full of false work and hides the real one.

## Decision

1. **Pairing step.** After the pairing by key, the symbols that are only in the base (`removed`) and only in the target (`added`) are paired a second time. Two symbols are a pair when they have the same kind, the same simple name, the same parameter types and the same signature text, and the pair is **unique**: no other removed and no other added symbol has that combination. Anything that is not unique stays removed and added; the comparison still does not guess.
2. **Members follow their holder.** A member (method, property, field, enum member) is paired only if the holder it sits in was paired in step 1, and then by its name relative to the holder. So `Order.quantity` is paired because `Order` is, not because a property of that name exists somewhere.
3. **A pair is a move.** It is listed in `moved`, with the reasons of a change if the signature, visibility or content differ. The `removed` and `added` lists lose both symbols.
4. **Usages of a moved symbol are checked in the target.** A usage in the base is *adapted* if its holder is touched, as before, or if the target snapshot has a usage from the same holder (same qualified name) of the paired symbol. Only the places that have no counterpart stay on the checklist (a holder that still points at nothing).
5. **Visible as a guess.** The screen and the Markdown mark a pair found in step 1 of this decision as "paired by name and shape" (a pair by key stays "moved"), so nobody takes it for a certainty.

6. **A changed value is a hint, not a break.** The signature of a constant or field reads `NAME: Type = value`. If the part in front of the `=` and a trailing `as const` are equal and the value is of the same kind on both sides (a text, a number, a truth value, a list `[...]` or an object `{...}` whose top-level keys are the same), the reason is `value` instead of `signature`. Usages of such a symbol cannot break: they are not on the checklist and are only counted, as for a change of content. A call, an expression, an object with other keys or another kind of value stays a signature change. The product owner chose this limit on a decision card on 2026-12-11 (the alternatives were only text, number, truth value and list, or everything after the `=`).
7. **Brackets in the initializer are no parameters.** For the comparison only a callable has parameter types. Before, a constant such as `LIMITS = f(1)` had the parameter `1`, and changing the value made it a removed and a new symbol.

## Consequences

- A move to another layer or file shows as a move; the checklist keeps only places that really are open.
- Two types with the same name and shape in different places are not paired (not unique); the user still sees removed and added. A rename is still removed and added (the name is part of the pairing).
- The comparison reads one more thing for the check of decision 4: the usages of the target for the paired symbols, limited by `compare.max_usages`.
- A value change shows as "Value"; the screens and the Markdown tell it apart from a signature change.
- Tests: moved type with members; two candidates (no pairing); member whose holder is not paired; usage that the target still has; usage that is gone.
