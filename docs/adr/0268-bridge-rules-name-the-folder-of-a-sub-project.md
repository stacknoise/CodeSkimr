# 0268 – Bridge rules name the folder of a sub project, not its name

Status: accepted (the product owner chose "Regeln über Unterordner binden" on 2026-12-21 and said that no migration is needed during development). Follows up ADR 0256, point 5.

## Context

The sides of a bridge rule of a main project named a sub project by its display name (`project = "backend"`). A display name is only a label everywhere else: the id and the source never change, and a rename costs nothing. For the rules the name became a key, so renaming a sub project (or typing `Backend` in the window "New project") made every rule that named it fail with `CFG-114`, and the diagram showed no arrow.

## Decision

- `project` on a side of a rule names the folder of the sub project inside the main project (`sub_path`, such as `backend` or `src/web`), or `*` for all of them. The folder cannot be renamed; the name can.
- The comparison ignores the case of the folder, because the folders of a main project are compared that way already (ADR 0256).
- There is no migration and no fallback to the name (the product owner, 2026-12-21: the program is in development). A rule that still names a sub project by a name that differs from its folder is `CFG-114` until it is corrected in the dialog.
- The answer of `bridges.show` gives every sub project its `path` next to its `name`; the dialog of a rule offers the sub projects by name and writes the folder; the rule cards show the current name of the folder.
- The diagram does not change: it works with the ids of the sub projects. When the rules cannot be linked it names the code (`CFG-114`) in place of "No rule links two sub projects yet".

## Consequences

- Renaming a sub project never breaks a rule.
- Hand-written rules of the demo repository keep working because its sub projects are named like their folders.
- No new error code and no new dependency.
