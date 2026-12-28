# 0306 – A name in markup is looked for in the namespace its prefix names

Status: accepted (Anton, 28 December 2026, decision card, option "Annehmen"; addendum to ADR 0156; the issue #2114, point 5 of the completion of ADR 0156)

## Context

The XAML pack reads names only by their bare name (ADR 0156). `<local:Card/>` drops the prefix `local` and is a use of every type named `Card`, whatever its namespace; `x:Class="Demo.Views.OrderPage"` is a use of `OrderPage` in every namespace. In a project with two types of one name (a view and a model, or two versions) both get the use, and an unused one looks used. The markup says exactly which one it means: `xmlns:local="using:Demo.Views"` (WinUI, MAUI) or `xmlns:local="clr-namespace:Demo.Views;assembly=Demo"` (WPF) binds the prefix to a namespace, and `x:Class` spells the namespace out.

## Options

1. Leave it: every name is `probable` with all candidates of the name.
2. Drop the candidates that are not in the namespace. A wrong or foreign namespace (a library, a generated type) would lose the use.
3. Prefer the candidates in the namespace and keep the others where there is none.

## Decision

Option 3.

- A pack with `[value_names]` names the attribute that binds a prefix (`namespace_attribute = "xmlns:"`) and the texts that start a namespace value (`namespace_schemes = ["using:", "clr-namespace:"]`); the namespace is what follows, up to a `;`. A value without such a scheme (`http://schemas…`) binds nothing.
- An occurrence of a name written behind a prefix has the receiver `Namespace(<namespace>)`; for a value that the pack reads as the class of a page (`x:Class`) the namespace is the dotted name in front of the last name. The receiver is stored with the pending names (label `namespace`, no migration).
- The resolver keeps, of the candidates of the name, those declared directly in that namespace. If there is one, the name is no last resort any more and the hit is `certain` (the markup names the namespace exactly); if there is none, nothing is dropped and the hits stay `probable` as before.
- Only the first name of a dotted path carries a prefix (`local:Limits.Max` gives `Limits` the namespace); members are as before. A name behind a prefix that is a property (`local:Panel.Spacing`, a `Setter`) has the receiver too; the rule is the same: only symbols of that name declared directly in the namespace, or as a member of a type declared directly in it, are kept, and where there are none nothing is dropped. The member right behind a prefixed name (`Spacing` of `local:Panel.Spacing`, `Max` of `{x:Static local:Limits.Max}`) gets the namespace of that name (clarified by issue #2470: the first version left these members without a receiver).

## Consequences

- A type of the same name in another namespace is no longer a hit of a prefixed element, `TargetType`, `{x:Type}`, `{x:Static}`, `{local:Extension}` or `x:Class`; `x:Class` points at exactly one type.
- Nothing is lost for a namespace the project does not declare, and names without a prefix behave as before.
- Pending names with the new receiver appear at the next scan of a markup file; no full scan is needed. Release notes: XAML names are resolved through `xmlns`.
