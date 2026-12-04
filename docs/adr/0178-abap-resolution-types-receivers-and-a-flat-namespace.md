# 0178 – ABAP resolution: type uses, receivers, declared types and a flat namespace

Status: proposed (the product owner asked on 2026-12-04 to raise the quality of the ABAP resolution; the design awaits his decision). Labelled `blueprint-change`.

## Context

ADR 0113 gave ABAP the basic tier: symbols, and references "by name only" (`PERFORM`, `CALL METHOD`, `name( )`). Measured on the corpus abap2xlsx (103 files, 2026-12-04, script `tools/accuracy/abap_coverage.py`, the numbers are in `docs/accuracy.md`):

1. **No class or interface is ever used.** The 1,450 places that write a class or interface name (`TYPE REF TO zcl_x`, `zcl_x=>run( )`, `INHERITING FROM`, `INTERFACES`, `RAISING`, `NEW`) gave no reference. `find_usages` and `impact_of_change` on a class returned nothing, the hierarchy (base classes, interfaces) was empty, so no dispatch through an interface or a base class was ever found.
2. **A method called on an object is `probable` or wrong.** The pack gave no receiver, so `lo_row->get_index( )` was every method called `get_index` of the project: 804 of the 904 calls with a known receiver type were only `probable`, and 92 of them pointed to other classes as well.
3. **Even a unique name is a guess.** The resolver treats a name that no scope and no import reaches as the last resort, `probable`. In ABAP a class, an interface or a function module needs no import: the repository is one flat namespace, so the last resort is the normal case.
4. **Function modules are not called.** `CALL FUNCTION 'NAME'` has the name in a string.

## Decision

Everything that the language says goes into the pack (rule 8.2 of the blueprint); the core gets one small key.

- **Type uses and base types** (`references.scm`). The word after `TYPE`, `TO`, `OF`, `NEW`, `CAST`, `CATCH`, `RAISING` and `FRIENDS`, the class or interface in front of `=>` and `~`, and the interface in `METHOD zif_x~name` are `type_use`. `INHERITING FROM name` is `inherit`, `INTERFACES name` is `inherit` too (the resolver reports it as `implement` when the target is an interface). The elementary types (`i`, `string`, `ref`, ...) are left out by the query, every other name that is no project type resolves to nothing and is dropped.
- **Receivers.** `me->`, `super->`, `obj->`, `cls=>` and `zif~` in front of a call or a static read give the resolver the receiver, as in the other languages. A chain behind a call (`a( )->b( )`) is a receiver of unknown type. `CALL METHOD obj->name` is read the same way.
- **Declared types.** `DATA x TYPE REF TO zcl_c`, the parameters of a method and of a form (`!io TYPE REF TO zif_y`, `VALUE(ro) TYPE REF TO zcl_c`), `DATA(x) = NEW zcl_c( )` and `CAST` are declarations with a type. Every declared name is a `@field`, never a `@local`: a data object does not hide a symbol, and the type is only used to find the method behind `x->m( )`. The scope of a declaration is the method, the form or the function, else the whole file: the grammar is flat, and the attributes and parameters that the definition of a class declares are used in the implementation, which is another node. Where one file declares the same name with several types, the latest declaration wins; that is a known limit (about 2 % of the receivers of the corpus).
- **Names are folded and cleaned in the adapter.** With the new key `name_escape` (the mark before a declared name, `!` for ABAP; unset for every other pack) a declared name, a declared type and a receiver go through `fold_name` (ABAP does not tell cases apart) and lose the escape mark `!` and the brackets of `VALUE(x)`. A name that the code writes as a string (`CALL FUNCTION 'NAME'`) loses its quotes.
- **`CALL FUNCTION 'NAME'`** is a call of the function module `name`.
- **Overrides.** `METHOD zif_x~name` overrides the method of the interface, and `METHOD name` overrides the method of a base class that has this name (a method that overrides nothing finds no target). Together with the base types this gives the dispatch of the resolver: a call through an interface or a base class is `probable` and reaches the implementations and redefinitions.
- **The flat namespace.** The new key `global_names = true` of `language.toml` (default `false`) says that the names of the top-level declarations of a language are visible from every file of the project. The analysis port `FileAnalyzer::names_are_global` and `Reach::global_files` carry it to the resolver. In the last resort of the resolver (step 5 of blueprint 9.2), a name that only one top-level declaration of the project bears (a class, an interface, a program or a function module, the parent is the module of its file) is then found in the scope of the file and is `certain`, not `probable`. A name with several candidates stays the last resort. The key is part of the naming rules of the packs only where it is set, so the other languages are not scanned again for it.
- **No new dependency, no new symbol kind, no new error code.** The rules of the other packs do not change.

## Consequences

- On abap2xlsx: 1,772 type uses, 14 base classes and interfaces, all `certain`; 1,761 instead of 745 calls `certain`; the calls with a known receiver type: 932 find the right method (810 before), 3 point to other methods besides (92 before), 820 are `certain` (98 before). A call through an interface or a redefined method stays `probable` by design (ADR 0033).
- The places that match several symbols (`RES-301`) fall from 576 to 195 (3 per mille of the places that refer to a symbol).
- The scan keeps more than twice as many pending names for ABAP (7,388 before, 17,353 after on abap2xlsx: the type names, the receivers and the overrides), the scan stays under a second for the 103 files, and the first scan after the update is a full scan (the queries and the key change the resolution; every program version scans again).
- Left open on purpose, with issues: `SUBMIT` and `INCLUDE` (their targets are modules named after the file, `zinc.prog`), the constructor behind `NEW zcl_x( )` and `CREATE OBJECT`, events (`RAISE EVENT`, `SET HANDLER`), the attributes of a class and `TYPES` as symbols (they need the symbol kinds `field` and `type_alias` in the pack, ADR 0113 says basic tier), and the type of a method result (`DATA(x) = zcl_y=>get( )`).
