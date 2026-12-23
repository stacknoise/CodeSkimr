# 0281 – A namespace belongs to one layer

Status: proposed on 2026-12-23; the product owner decided "only the very same namespace" in the thread "Schichten parallel auf einer Ebene erlauben" (card of 13:28 UTC). Label `blueprint-change`: it refines blueprint 4.2 and ADR 0065.

## Context

Until now a layer file could list the same namespace in two layers. The first layer in the list then owned the name and the second one never got it, but nothing said so: the editor even moved a namespace silently from one layer to the other when it was ticked again. With layers that stand side by side (ADR 0280) this is easier to do by mistake and harder to see.

## Decision

1. **The very same namespace in two different layers is refused.** The configuration check of `[[layers]]` fails with `CFG-101` (violation `MustNotShareNamespace`) when two layers list the same namespace (`a.b` and `a::b` count as the same). The message names the key `layers` only, not the namespace; naming it is left to a later change (#2183). The check runs wherever a project file is read or written: the file itself, `layers.set`, "Suggest layers" and `edit_architecture`. A file that is refused is not written; a file that has the duplicate already is refused when it is read, and the message names the key `layers`.
2. **A namespace below the namespace of another layer stays allowed.** `a` in one layer and `a.b` in another is the exception that the owner rule (the first matching layer wins) already describes. Listing a namespace twice in the same layer is harmless and stays allowed.
3. **The editor locks what is taken.** In "Layers" the tick of a namespace that a layer lists exactly is greyed out, its row still says which layer has it ("in …"). A namespace below or above a taken one stays free. A layer made from a choice never takes a namespace from another layer any more (before, it did). A draft that lists a namespace twice cannot be saved.
4. Levels (ADR 0280) are not read by the check.

## Consequences

- A project file with the same namespace in two layers fails to load until one entry is removed. CodeSkimr's own file and the examples have none.
- `layers.set` and `edit_architecture` answer `CFG-101` for such layers and leave the file as it is.
- The release notes name the refusal of a file that has such a duplicate already.
- No migration: the stored layers are written from the file.
