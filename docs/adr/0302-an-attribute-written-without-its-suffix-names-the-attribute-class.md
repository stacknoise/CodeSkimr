# 0302 – An attribute written without its suffix names the attribute class

Status: accepted (Anton, 28 December 2026, decision card, option "Annehmen"; follow-up of ADR 0274; the issue #2093, found while testing ADR 0274)

## Context

In C# `[Marker]` and `[Marker<int>]` name the class `MarkerAttribute` (or `Marker` if only that exists). Level 1 of the C# pack reported no reference for the name in an attribute, so the uses of an attribute class were missing from `find_usages`, from the unused-code check and from the impact of a change. The same holds for `[Demo.Marker]`.

## Options

1. Report only the name as written (`Marker`). The class is named `MarkerAttribute`, so nothing matches.
2. Make the resolver try the suffix for every type use of a C# file. Every type use would cost a second lookup and `Marker` as a plain type could match `MarkerAttribute` by mistake.
3. Let the pack mark the places where the language allows the shorter name, and give the pack the suffix.

## Decision

Option 3.

- The marker `@attribute` in `references.scm`: the occurrence means the name as written and the name followed by the key `attribute_suffix` of `language.toml` (C#: `"Attribute"`). Both are occurrences of the same node; the one that names no symbol stays without a target. A name that already ends with the suffix (`[MarkerAttribute]`) gives only itself.
- The C# pack reports the name of every `attribute` node this way, also behind a qualifier and with type arguments.
- The kind is `type_use`.

## Consequences

- Attribute classes get their uses (`find_usages`, rename, the unused-code check, impact). No other reference changes.
- A class that is only used as an attribute is no longer reported as unused.
- References are added for files with attributes, so the effect appears at the next scan of those files; no migration, no full scan needed.
- Release notes: uses of attribute classes in C# are now found.
