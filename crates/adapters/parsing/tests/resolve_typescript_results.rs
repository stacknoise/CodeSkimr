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
