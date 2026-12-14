# 0182 – Level 2 removes a level 1 guess when the index names another symbol at that place

Status: accepted (the product owner chose this on 2026-12-04 from a decision card: "Yes, with a new ADR"). Label `blueprint-change`: it changes how level 2 treats the level 1 references of a file (ADR 0033, addendum, and `docs/level2-import.md` step 5).

## Context

Level 1 reads a member access by name when it does not know the type of the receiver (`a.width`): it keeps a reference to every project symbol of that name, `probable` and not verified (RES-301, `docs/references.md`). Level 2 replaced only those level 1 references that overlap a verified one. A guess at a place where the index shows no project symbol therefore stayed, even though the indexer had looked at exactly that place and named something else.

Found in a project of the product owner (TypeScript): in the view "Change" a removed property `width` of a class listed a use `a.width - b.width` in a sort comparator. The two operands are plain local objects, `{ width, depth }`, which have nothing to do with the class. scip-typescript names the property of an object literal a local symbol; level 2 ignored it (no project symbol) and the level 1 guess stayed, shown as "probable". The product owner wants a sure result to win over a guess (ADR 0171).

## Decision

1. **The rule.** When level 2 imports a file, a level 1 reference is removed if the index has an occurrence at the very place of the reference (the reference lies inside the range of the occurrence, and starts where it starts) and that occurrence names a symbol that is not a project symbol: a symbol of a library (no definition in the index), a symbol that the index defines only outside the scan, or a local symbol that no project symbol stands for.
2. **Not removed:** a reference that is verified (an indexer checked it); a reference that merely overlaps the occurrence (it starts earlier or ends later: `a::foo()` is judged by the occurrence of `foo`); a reference at a place without an occurrence (the index says nothing there); and a reference where the occurrence maps to a project symbol (that is the shadowing of ADR 0033, which stays as it is). A symbol that the index defines but that matches no project symbol (`unmapped`) does not remove anything either: it may be a gap of our mapping, not a different symbol. Parameters, type parameters, macros and namespaces count as `ignored` as before and remove nothing.
3. **Only after a successful import.** Where level 2 does not run, is cancelled, or fails the threshold (`level2.min_mapped`, RES-305 for too few uses), nothing is removed: level 1 stays as it was.
4. **Where.** The importer (`crates/adapters/scip`) reports the ids of the contradicted level 1 references (`ImportOutcome.disowned`, `Imported.disowned`), the pass hands them to `replace_level2` (`Level2Replacement.disowned`), and the storage deletes them in the same transaction as the replacement, only in the replaced files and only where `verified = 0`.
5. **Wording.** Nothing changes in the UI: the place simply is no use any more. The doc of level 2 says so.

## Consequences

- The probable hit in the view "Change", the usages and the statistics disappears where level 2 knows better; the counts of "probable" go down by exactly these places.
- Risk: a level 1 reference that is right but at a place where the index names a library or local symbol is lost. That can happen if the indexer sees a declaration file (`.d.ts`) instead of the project source. It is accepted because the index is the more reliable witness, and the rule is limited to occurrences that begin where the guess begins.
- No new dependency, no change to the stored schema, no new setting. Tests: the mapping test `a_guess_of_level_one_goes_where_the_index_names_a_symbol_outside_the_project` and the storage test for the deletion; `docs/level2-import.md` step 5 and `docs/references.md` describe the rule.

## Addendum (2026-12-13): a symbol of another workspace is no outside symbol

Found with the demo project "Nordhafen Lager": without a solution file in the root, `scip-dotnet` runs once per project. In the index of `Nordhafen.Application` the symbol `Domain/Money#Multiply().` has no definition, because `Money` is defined in the index of `Nordhafen.Domain`. The rule above took that for a library symbol and removed the level 1 guesses `basePrice.Multiply(...)` in the Application files, so the dialog "Check a rename" listed five unambiguous calls only as text hits.

Rule 1 gets one exception: the guess stays if its target is a project symbol whose name is the last name of the index symbol and whose holder bears the name before it (a namespace in front says nothing). A real library symbol has the same name and the same holder name as a project symbol only by accident; then the guess stays as `probable`, which is what level 1 had said anyway. Test: `a_guess_stays_where_the_index_names_a_symbol_of_a_project_that_it_did_not_take_in`.
