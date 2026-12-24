//! XAML bindings resolved through the class of the page (ADR 0284): two pages whose `Model`
//! properties have types of their own, each type with a property `Title`.

#[cfg(test)]
mod common;

#[cfg(test)]
mod tests {
    use std::path::Path;

    use codeskimr_application::cancel::CancelToken;
    use codeskimr_application::ids::IdSequence;
    use codeskimr_application::ports::{FileFacts, Reach, ReferenceResolver};
    use codeskimr_application::resolve::ScopedResolver;
    use codeskimr_domain::{Confidence, FolderPath, Reference};

    /// The facts of the three files and the references that the resolver finds in them.
    fn resolved() -> (Vec<FileFacts>, Vec<Reference>) {
        let root = Path::new(env!("CARGO_MANIFEST_DIR")).join("tests/fixtures/xaml_pages");
        let root = FolderPath::new(root.to_string_lossy()).expect("root");
        let analyzer = super::common::repository_analyzer();
        let ids = IdSequence::starting_at(1);
        let files = [
            ("Pages.cs", "csharp"),
            ("OrderPage.xaml", "xaml"),
            ("ListPage.xaml", "xaml"),
        ];
        let facts: Vec<FileFacts> = files
            .iter()
            .map(|(file, language)| {
                super::common::analyze_file(&analyzer, &ids, &root, file, language)
            })
            .collect();
        let symbols: Vec<_> = facts.iter().flat_map(|f| f.symbols.clone()).collect();
        let pending: Vec<_> = facts.iter().flat_map(|f| f.pending.clone()).collect();
        let found = ScopedResolver::default()
            .resolve(
                &symbols,
                &pending,
                &Reach::default(),
                (&ids, &CancelToken::new()),
            )
            .expect("resolves")
            .references;
        (facts, found)
    }

    /// The qualified names that the references of `file` at `line` (0-based) reach, with their
    /// confidence, for names that end in `.suffix`.
    fn reached(
        (facts, found): &(Vec<FileFacts>, Vec<Reference>),
        file: usize,
        line: u32,
        suffix: &str,
    ) -> Vec<(String, Confidence)> {
        let in_file: Vec<_> = facts[file].pending.iter().map(|p| p.file).collect();
        let file_id = in_file.first().copied();
        let mut names: Vec<(String, Confidence)> = found
            .iter()
            .filter(|r| Some(r.file) == file_id && r.span.start().line == line)
            .filter_map(|r| {
                facts
                    .iter()
                    .flat_map(|f| f.symbols.iter())
                    .find(|s| s.id == r.to)
                    .map(|s| (s.qualified_name.to_string(), r.confidence))
            })
            .filter(|(name, _)| name.ends_with(suffix))
            .collect();
        names.sort_by(|a, b| a.0.cmp(&b.0));
        names
    }

    #[test]
    fn a_binding_reaches_the_property_of_the_type_of_its_own_page() {
        let all = resolved();
        let order = reached(&all, 1, 4, ".Title");
        assert_eq!(
            order,
            [(
                "Shop.Pages.OrderModel.Title".to_owned(),
                Confidence::Certain
            )]
        );
        let list = reached(&all, 2, 4, ".Title");
        assert_eq!(
            list,
            [("Shop.Pages.ListModel.Title".to_owned(), Confidence::Certain)]
        );
    }

    #[test]
    fn the_class_of_the_page_is_not_confused_with_a_namespace_segment_of_its_name() {
        let all = resolved();
        let classes = reached(&all, 1, 0, ".App");
        assert!(classes.is_empty(), "{classes:?}");
        assert_eq!(reached(&all, 1, 0, ".OrderPage").len(), 1);
    }

    #[test]
    fn a_binding_inside_a_template_keeps_every_candidate() {
        let all = resolved();
        assert_eq!(reached(&all, 2, 8, ".Title").len(), 2);
    }
}
