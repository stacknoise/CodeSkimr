//! A Java type that a file imports by its qualified name is reached by its bare name with a
//! certain reference (ADR 0227, amendment 2026-12-16).

#[cfg(test)]
mod common;
#[cfg(test)]
mod resolving;

#[cfg(test)]
mod tests {
    use std::path::Path;

    use codeskimr_domain::{Confidence, ReferenceKind};

    #[test]
    fn an_imported_interface_is_implemented_with_a_certain_reference() {
        let root = Path::new(env!("CARGO_MANIFEST_DIR")).join("tests/fixtures/java_import");
        let (facts, found) = super::resolving::resolve_files(
            &root.to_string_lossy(),
            "java",
            &["a/Store.java", "b/MemoryStore.java"],
        );
        let name_of = |id| {
            facts
                .iter()
                .flat_map(|file| file.symbols.iter())
                .find(|symbol| symbol.id == id)
                .map(|symbol| symbol.qualified_name.to_string())
                .unwrap_or_default()
        };
        let implements: Vec<(String, String, Confidence)> = found
            .iter()
            .filter(|reference| reference.kind == ReferenceKind::Implement)
            .map(|r| (name_of(r.from), name_of(r.to), r.confidence))
            .collect();
        assert_eq!(
            implements,
            vec![(
                "demo.b.MemoryStore".to_owned(),
                "demo.a.Store".to_owned(),
                Confidence::Certain
            )]
        );
    }
}
