# 0206 – ABAP: names that the code does not write (constructors, events, programs, return types)

Status: accepted (decision card of the product owner on 2026-12-10, option "both with a new ADR"; accepted by him on the same day; follow-up of ADR 0178 and issues #1316, #1317, #1318). Labelled `blueprint-change`: it adds a capture and a key to the pack vocabulary.

## Context

ADR 0178 made the ABAP pack resolve types, receivers and declared types. Four kinds of places are still not references because the code does not write the name the symbol bears, or the pack has no symbol for it:

1. `NEW zcl_x( )` and `CREATE OBJECT o TYPE zcl_x` call `constructor` of the class (#1317).
2. `RAISE EVENT e`, `METHODS m FOR EVENT e OF zcl_x` and `SET HANDLER obj->m` use events and handler methods, and events are no symbols (#1317).
3. `SUBMIT zprog` and `INCLUDE zinc` name programs and includes, which are modules named after their file (#1316).
4. The result type of a method call is unknown, so `x->m( )` after `DATA(x) = zcl_y=>get( )` is a guess by name (#1318).

## Decision

The work is cut into steps; each step is its own pull request and may only change the pack and the pack vocabulary.

**Step 1 (this ADR with its first pull request): implied names and events.**
- The marker `@implied` in `references.scm` and the key `implied_name` of `language.toml` (ABAP: `"constructor"`): an occurrence marked `@implied` is a reference whose name is the key, not the text of its node. The receiver is given as for any call (`@receiver.type`), so the reference finds the member of that class and of its bases. The occurrence stands on the keyword (`new`, `create`), not on the class name, because a receiver belongs to the range of a name and the class name keeps its type use.
- `EVENTS name` in a class or an interface is a symbol of the kind `event`. `RAISE EVENT name` is a call with the own class as receiver, `METHODS m FOR EVENT name OF cls` is a read of the event of `cls`, and `SET HANDLER obj->m` and `SET HANDLER cls=>m` are calls of `m`. Limits: `CREATE OBJECT o.` without `TYPE` (the class comes from the declaration of `o`) and `NEW #( )` (the class comes from the target type) find no constructor; a class without a constructor of its own reaches the constructor of its base class.

**Step 2: programs and includes (#1316).** A pack key `file_symbols` (file name suffix to symbol kind) gives a file a symbol of its own: `zinc.prog.abap` holds the `function` `zinc`, a child of the module of the file, with the qualified name `<package>::zinc` (as every top-level symbol of the package). `SUBMIT name` and `INCLUDE name` are calls of it; the flat namespace of the pack (`global_names`) reaches it from every file, so the target is `certain` when exactly one file bears the name. `INCLUDE TYPE x` and `INCLUDE STRUCTURE x` are excluded by the pattern. Limits: includes of a function group (`zlog.fugr.lzlogtop.abap`) have no symbol, `CALL TRANSACTION` names a transaction code that is no file, and a dynamic `SUBMIT (name)` is not read. The fixture (`languages/abap/tests/resolve/`) is written for the test; the corpus count of `function` rises by the one program of abap2xlsx.

**Step 3: the result type of a method (#1318, second part).** ADR 0231 gave the packs `@return_type`, `@receiver.call` and `@declared_call`; ABAP uses them.
- A method of an interface is a symbol where it is declared, so `RETURNING VALUE(r) TYPE REF TO zcl_y` gives it the result type `zcl_y` in the same pattern. A method of a class is a symbol at its implementation (`METHOD name.`), which does not repeat the result. The pack therefore has a pattern with `@owner` (the class), `@name` (the method) and `@return_type` and no `@symbol`: the adapter reads it as a fact (owner, method, type) of the file and gives the implementation of that method in that class the result type. This is the only change to the vocabulary: `@return_type` may stand without `@symbol` if `@owner` and `@name` are present. The first declaration of a method wins.
- `DATA(x) = zcl_y=>get( )`, `DATA(x) = get( )` and `DATA(x) = o->get( )` give `x` the callable `get` (`@declared_call`); `zcl_y=>get( )->m( )` and `get( )->m( )` give the receiver of `m` the callable `get` (`@receiver.call`). The resolver rules of ADR 0231 apply: all candidates of that name must report the same type.
- Limits: only `TYPE REF TO name` is a result type (a table, a structure or an elementary type is no receiver); `x = get( )` on a variable declared before, `RETURNING` of a method that an interface implementation takes over (`METHOD zif~m`; the call through the interface finds the interface method) and a result that a base class declares and a subclass redefines without its own declaration (the redefinition has none) give no type.
No new dependency and no new error code.

## Consequences

- A class that is only created by `NEW` no longer looks as if its constructor were unused; the usage lists of constructors and events become complete for the places that name the class.
- The corpus abap2xlsx has no `EVENTS`, so its counts do not change in step 1; the fixture in `languages/abap/tests/resolve/` and the tests of the pack carry the new cases.
- A creation of a class without an explicit constructor finds nothing (the inherited constructor of a base class is found through the hierarchy as for any method).
