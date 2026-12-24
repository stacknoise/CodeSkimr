# 0294 – Names in markup (`x:Name`) are fields of the class of the page

Status: accepted (issue #2232; accepted by the product owner on 2026-12-24; follows ADR 0156 step 2, ADR 0284 and ADR 0286; the product owner asked on 2026-12-24 to take it on). Label `blueprint-change`: the markup pack reports symbols.

## Context

`<Button x:Name="SaveButton" />` makes the build generate a field `SaveButton` in the class that `x:Class` names (a partial class whose other half is written in C#). The code behind reads `SaveButton.IsEnabled`, but no symbol `SaveButton` exists in the project, so level 1 sees an unknown name and keeps every property or field of that name as a probable target; scip-dotnet does not read markup.

## Decision

1. **Symbols.** For every element with `x:Name` in a page, the pack `xaml` reports a symbol of kind `field` named like the value, with the qualified name `<Class>.<name>` (the last name of `x:Class`, as in ADR 0284). The symbol is a child of the module of the markup file; its owner is every type of that name, found by the qualified name like a member written apart from its type (the rule the resolver already has for members of a type that another file declares). Elements inside a template (`DataTemplate`, `ControlTemplate`, `ItemsPanelTemplate`) are skipped: their names belong to the template, not to the class.
2. **Type.** The element name without its prefix (`Button`, `CardView`) is the return type of the field. Reads through the type of the field (`Save.IsEnabled`) are not narrowed by it in this step.
3. **Resolution.** A name that C# code reads inside the class (own member, `this.SaveButton`) reaches the symbol of the markup file, and no other symbol of that name any more. A class that is not the one of the page never reaches it.
4. **Not unused.** The field is generated and set by the framework: it is an entry point of the pack and never listed as unused.
5. **Visible as markup.** The symbol belongs to the file of the markup, so lists show the markup file as its place; the signature says `generated from markup`; the resolver knows the field by that signature.
6. **Not read.** `x:Name` inside templates, `x:FieldModifier`, names set from code, and pages whose `x:Class` is missing. Names with a duplicate in the same page keep the first. A data type on the root element does not make the page a template; on any other element it does, and the names below it are left out.
7. **Never more certain than before.** Where the class of the page is not found in the project, the symbol stays unreachable by an own receiver and the places stay as ambiguous as before. No migration: files scanned before keep their references until the next full scan; markup files must be scanned again for the symbols.

## Consequences

- The places that read a generated field resolve to one target; the usage list of a field shows the reads in code behind.
- New symbols appear in the file list and in the explorer under the markup file; counts of symbols grow by the number of named elements.
- Not in this step: `{x:Bind}` to named elements (`{x:Bind SaveButton.IsEnabled}` already counts through ADR 0284 as a member of the page), and `ElementName` bindings.
