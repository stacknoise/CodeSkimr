# 0284 – XAML bindings are read from the class of the page

Status: accepted (issue #2114; follows ADR 0156 and ADR 0283; the product owner asked for it on a decision card on 2026-12-24; accepted by him on the same day). Label `blueprint-change`: a new kind of receiver and new keys in `[value_names]` of a markup pack.

## Context

A full scan of a small WinUI project left most of its unresolved places after level 2 in XAML files. Level 2 (scip-dotnet) writes no occurrences for XAML, so level 1 decides, and it reads the names of a binding by the bare name (ADR 0156). Two causes:

1. `{x:Bind Model.Title}` gives `Model` and `Title` with no receiver: every property of that name in the project is a candidate, although the page and the type of `Model` are known.
2. `x:Class="Shop.App.Pages.OrderPage"` was read as a type use of each segment, so the namespace segment `App` met a class `App` and gave a second candidate.

## Decision

1. **Only the class counts in `x:Class`.** The capture `@last_name` marks a value of which only the last dotted name is an occurrence. The XAML pack uses it for `x:Class`.
2. **A binding is read from the class of the page.** `[value_names]` has `class_attribute` (`x:Class`). A form with `bound = true` (`{x:Bind }`) whose path is a plain dotted path (no call, no cast, no prefix) gives each name the receiver `Page`: the simple name of the class and the names in front of this one, outermost first. `{Binding}` is not bound: its source is the data context, which the markup does not name.
3. **Not in a template.** A binding inside one of `template_elements` (`DataTemplate`, `ControlTemplate`, `ItemsPanelTemplate`) or inside an element with the `data_type_attribute` (`x:DataType`) has another source. It keeps no `Page` receiver and is read by the bare name as before.
4. **Resolver.** For `Receiver::Page(class, steps…)` the class is looked up by its name; each step is looked up among the members of the types before it and its declared type gives the next types (ADR 0231, 0283); the name is then searched in the last types. If the class or a step is unknown, or the last types have no member of that name, the ordinary lookup decides, so a candidate is never dropped without cause and nothing is made more certain than before.
5. **Types of properties.** The C# pack captures `@return_type` for properties and fields (ADR 0283 for the field in the symbol).
6. **Storage.** The receiver is stored in the existing columns (label `page`, the names joined as for a chain). No migration. Files that were scanned before keep their old receivers until the next full scan.

## Consequences

- A binding reaches the property of the type of its own page, not those of other pages that bear the same name. The place stays open (and is counted as ambiguous) only where the model type is unknown or is a binding in a template.
- `x:Class` no longer meets a class that bears the name of a namespace segment.
- Not in this step: resolve `xmlns` prefixes (issue #2114, rest), the source of a binding in a template from `x:DataType`, `{Binding}` through a data context, fields that markup generates from `x:Name`.
