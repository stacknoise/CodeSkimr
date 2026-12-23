# 0281 – A namespace belongs to one layer

Status: accepted on 2026-12-23 by the product owner (card of 22:07 UTC); he decided "only the very same namespace" in the thread "Schichten parallel auf einer Ebene erlauben" (card of 13:28 UTC). Label `blueprint-change`: it refines blueprint 4.2 and ADR 0065.

## Context

Until now a layer file could list the same namespace in two layers. The first layer in the list then owned the name and the second one never got it, but nothing said so: the editor even moved a namespace silently from one layer to the other when it was ticked again. With layers that stand side by side (ADR 0280) this is easier to do by mistake and harder to see.

## Decision

1. **Writing the very same namespace into two different layers is refused.** `with_layers`, `with_exact_layers` and `with_exact_layers_keeping_levels` fail with `CFG-101` (violation `MustNotShareNamespace`) when two layers list the same namespace (`a.b` and `a::b` count as the same). These are the writers behind the editor (`layers.set`), "Suggest layers" and `edit_architecture`. The file is not written. The message names the key `layers` only, not the namespace; naming it is left to a later change (#2183).
2. **A namespace below the namespace of another layer stays allowed.** `a` in one layer and `a.b` in another is the exception that the owner rule (the first matching layer wins) already describes. Listing a namespace twice in the same layer is harmless and stays allowed.
3. **The editor locks what is taken.** In "Layers" the tick of a namespace that a layer lists exactly is greyed out, its row still says which layer has it ("in …"). A namespace below or above a taken one stays free. A layer made from a choice never takes a namespace from another layer any more (before, it did). A draft that lists a namespace twice cannot be saved; the note beside the button says so.
4. Levels (ADR 0280) are not read by the check.

## Consequences

- **Reading stays as it was.** A project file that has the same namespace in two layers is still read, the first layer in the list owns the name (ADR 0065), so no setting of the project fails after the update. Only the editor refuses to save it until the duplicate is removed. CodeSkimr's own file and the examples have none.
- `layers.set` and `edit_architecture` answer `CFG-101` for such layers and leave the file as it is.
- Not done: a warning when such a file is read outside the editor (scan, `check`); a later package may add it.
- No migration: the stored layers are written from the file.
