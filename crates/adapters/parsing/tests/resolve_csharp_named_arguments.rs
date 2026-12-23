//! The label of a named argument of `new T(..)` reaches the property of T (ADR 0276).

#[cfg(test)]
mod common;
#[cfg(test)]
mod resolving;

#[cfg(test)]
mod tests {
    use std::path::Path;

    use codeskimr_application::ports::FileFacts;
    use codeskimr_domain::Reference;

    /// Analyzes and resolves the sample file of the pack.
    fn resolved() -> (FileFacts, Vec<Reference>) {
        let root = Path::new(env!("CARGO_MANIFEST_DIR")).join("../../../languages/csharp/tests");
        let (mut facts, found) = super::resolving::resolve_files(
            &root.to_string_lossy(),
            "csharp",
            &["named_arguments.cs"],
        );
        (facts.remove(0), found)
    }

    /// The qualified names of the symbols that the reference at `(line, column)` (0-based) reaches.
    fn targets_at(line: u32, column: u32) -> Vec<String> {
        let (facts, found) = resolved();
        let mut names: Vec<String> = found
            .iter()
            .filter(|r| r.span.start().line == line && r.span.start().column == column)
            .filter_map(|reference| facts.symbols.iter().find(|s| s.id == reference.to))
            .map(|target| target.qualified_name.as_str().to_owned())
            .collect();
        names.sort();
        names
    }

    #[test]
    fn a_label_of_a_typed_creation_reaches_the_property_of_that_type() {
        assert_eq!(targets_at(8, 44).len(), 1);
        assert!(targets_at(8, 44)[0].ends_with("Item.Flag"));
        assert_eq!(targets_at(10, 46).len(), 1);
        assert!(targets_at(10, 46)[0].ends_with("Entry.Flag"));
    }

    #[test]
    fn a_label_of_a_creation_without_a_type_keeps_every_property_of_that_name() {
        assert_eq!(targets_at(12, 41).len(), 2);
    }

    #[test]
    fn a_label_of_a_method_call_names_no_property() {
        assert_eq!(targets_at(14, 37).len(), 0);
    }
}
