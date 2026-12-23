# 0276 – Named arguments of a C# creation name the property of the created type

Status: accepted (decision of Anton of 2026-12-23, see #2106)

## Context

A C# record declares its properties as the parameters of its primary constructor. `new Item(id, Flag: true)` therefore names the property `Flag` of `Item`. The C# pack read the label of every named argument as a plain read of a name, so two records with a property of that name made the place ambiguous (RES-301), and `Log(Flag: true)` (a label of a method parameter, which is no symbol) was even matched to unrelated properties. `scip-dotnet` writes no occurrence for these labels, so level 2 does not help. In a small project this left 11 of the last 12 ambiguous places after ADR 0274.

## Decision

In `languages/csharp/references.scm`:

- The label of a named argument is no longer read as a variable (the value of the argument still is).
- The label in `new T(..)` is a read of the name with receiver type `T`, so the resolver looks only at the members of `T`.
- The label in `new(..)` (target-typed) stays a read without a receiver: every property of that name remains a probable candidate, as before.
- The label in a method call is no reference.

## Consequences

- Only a pack file changes: no migration, no new port. A full scan updates the stored references.
- Labels of method calls are no longer reported as reads of properties; they were wrong before (parameters are no symbols).
- Open: a target-typed `new(..)` could take the type from its declaration; not done here.
