//! A TypeScript call on the result of a call is typed by the return type of the callable, but a return
//! type that is a type parameter names no type (ADR 0231, ADR 0308, issue #1806).

#[cfg(test)]
mod common;
#[cfg(test)]
mod resolving;

#[cfg(test)]
mod tests {
    use std::path::Path;

    #[test]
    fn a_chain_is_typed_by_the_return_type_and_a_type_parameter_is_no_type() {
        let root =
            Path::new(env!("CARGO_MANIFEST_DIR")).join("../../../languages/typescript/tests");
        let (facts, found) = super::resolving::resolve_files(
            &root.to_string_lossy(),
            "typescript",
            &["return_types.ts"],
        );
        // Line 35 (0-based, `store.reader().open()`) names `Reader.open` only. Line 39
        // (`cell.get().open()`, `get` returns the type parameter `V`), line 43 (`step(): this`)
        // and line 47 (`make(): any`) name no type, so every `open` stays a candidate.
        assert_eq!(
            super::resolving::usage_lines(&found, &facts, "return_types.Reader.open"),
            [35, 39, 43, 47]
        );
        for other in ["return_types.Writer.open", "return_types.Builder.open"] {
            assert_eq!(
                super::resolving::usage_lines(&found, &facts, other),
                [39, 43, 47]
            );
        }
    }
}

#[cfg(test)]
mod bare_names {
    use std::path::Path;

    #[test]
    fn a_bare_name_is_no_member_but_an_object_literal_sets_the_property() {
        let root =
            Path::new(env!("CARGO_MANIFEST_DIR")).join("../../../languages/typescript/tests");
        let (facts, found) = super::resolving::resolve_files(
            &root.to_string_lossy(),
            "typescript",
            &["bare_names.ts"],
        );
        // Line 7 (0-based, `return id;`) names the local `id`, not the property. Line 11
        // (`{ id, size: 0 }`) sets the properties `id` and `size`; line 15 reads `id` of a cell.
        let lines = |name| super::resolving::usage_lines(&found, &facts, name);
        assert_eq!(lines("bare_names.Cell.id"), [11, 15]);
        assert_eq!(lines("bare_names.Cell.size"), [11]);
        // An enum member in an initializer and a namespace sibling inside a function stay found.
        assert_eq!(lines("bare_names.Flag.A"), [20]);
        assert_eq!(lines("bare_names.Shelf.slot"), [26]);
    }
}
