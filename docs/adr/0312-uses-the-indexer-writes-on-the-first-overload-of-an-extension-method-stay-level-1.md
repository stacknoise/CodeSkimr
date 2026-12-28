# 0312 – Uses that the indexer writes on the first overload of an extension method stay with level 1

Status: accepted (Anton, 28 December 2026, decision card, option "Annehmen")

## Context

scip-dotnet 0.2.16 defines every overload of an extension method (`Name().`, `Name(+1).`, ...) but writes each call in instance syntax (`guard.Name(x)`) as a use of the first one, `Name().`. The other overloads have a definition and no use. The static form (`Ext.Name(guard, x)`) is written correctly. It is a fault of the indexer, reported upstream (issue #258 of this repository, scip-dotnet issue 134).

In the GuardClauses corpus (7 overloads of `NegativeOrZero`, 7 of `Negative`, 2 of `NullOrOutOfRange`, many more) all 68 uses of `NegativeOrZero` stand on `NegativeOrZero().`; the overload the reference counts 11 uses for gets none. At level 2 a verified use replaces the level 1 uses that it overlaps (`docs/level2-import.md` point 5), so the right overloads lose their uses and the first one is shown with wrong `certain` uses (issue #2475).

## Options

1. Do nothing and wait for the indexer.
2. Leave the uses of such a group to level 1: no level 2 reference at these places, so the level 1 references stay (`probable`, chosen by the number of arguments, ADR 0191).
3. Write the use on every overload of the group as `probable`, on top of the one for the first overload.
4. Tell the overloads apart at level 2 by the types of the arguments. The import has no types of expressions; this would be a second type checker.

## Decision

Option 2, narrowly.

- The import treats a SCIP symbol as the first overload of a defective group if: the group (the symbols of one holder and one name, ending in a disambiguator) has two or more symbols, every project symbol the group maps to is an extension method (`CallForm::Extension`), the symbol is written `Name().`, and **all** uses of the group in the whole index stand on it. The occurrences of such a symbol give no level 2 reference (counted as `ignored`); the level 1 references at these places stay as they are.
- The rule needs no setting and no list of indexers. It ends by itself when an indexer writes a use on any other overload of the group, and it does not touch normal overloads (not extension methods), groups of one, or other languages (only the C# pack marks extension methods today, by `receiver = ["this "]`).
- A real project whose extension overloads are all called through the first one only is treated the same: its uses stay `probable` instead of `certain`. That costs the label, not a use.
- Option 3 would repeat the level 1 candidates with a worse label; option 4 is out of scope.

## Measured

`tools/accuracy/measure.py csharp --samples 300 --seed 2 --workspace` (Roslyn is the reference, GuardClauses at commit 5434b262, scip-dotnet 0.2.16 by hand, same binary otherwise, `main` against this change). Level 1 alone: precision 36.1 %, recall 98.8 %.

| Count | Before | After |
| --- | --- | --- |
| All references (level 1 and 2), precision / recall | 59.6 % / 85.0 % | 38.5 % / 99.7 % |
| Only `certain`, precision / recall | 65.4 % / 79.1 % | 98.8 % / 51.9 % |
| Only verified (level 2), precision / recall | 65.3 % / 78.1 % | 99.4 % / 50.9 % |
| Wrong `certain` uses (`certain` only) | 134 | 2 |

Reading: the 132 wrong `certain` uses (134 to 2) are gone, and the 14.7 points of recall that the replacement had cost are back, as `probable` uses of the overload group. The right overload is not named: the overloads of these methods differ in the type of an argument (`int`, `long`, `decimal`, ... of `Negative(this IGuardClause, T)`), which neither the argument count of ADR 0191 nor level 1 can tell apart (not measured use by use). Level 2 proves the group, level 1 cannot say more, so `probable` is the honest label (rule of the product owner: mark uncertain, do not drop).

## Consequences

- No migration. A project with C# needs a new level 2 run to take effect (a full scan).
- `docs/level2-import.md` point 16 describes the rule; `docs/accuracy.md` holds the measurement.
- When scip-dotnet writes the uses on the right overloads, the rule does not apply and nothing has to be removed. Issue #2475 stays open until that, as the tracking issue of the upstream fault.
