//! The names of Rust items do not contain `src`, and a root file stands for its folder (ADR 0052).

#[cfg(test)]
mod common;
#[cfg(test)]
#[path = "common/inline.rs"]
mod inline;

#[cfg(test)]
mod tests {
    use super::inline::facts_of;

    const SOURCE: &str = "pub struct Item;\n";

    /// The qualified name of the struct `Item` of `source` written to `file`, and of its module.
    fn names(file: &str) -> (String, String) {
        let facts = facts_of("rust", file, SOURCE);
        let named = |kind| {
            facts
                .symbols
                .iter()
                .find(|s| s.kind == kind)
                .map(|s| s.qualified_name.to_string())
                .unwrap_or_default()
        };
        (
            named(codeskimr_domain::SymbolKind::Struct),
            named(codeskimr_domain::SymbolKind::Module),
        )
    }

    #[test]
    fn src_is_left_out_of_the_names() {
        let (item, module) = names("crates/domain/src/reverse_index.rs");
        assert_eq!(item, "crates::domain::reverse_index::Item");
        // The module symbol keeps the whole path of its file (ADR 0052, decision 4).
        assert_eq!(module, "crates::domain::src::reverse_index");
    }

    #[test]
    fn a_root_file_stands_for_its_folder() {
        for file in ["crates/domain/src/lib.rs", "crates/domain/src/main.rs"] {
            assert_eq!(names(file).0, "crates::domain::Item", "{file}");
        }
        assert_eq!(names("crates/x/src/a/mod.rs").0, "crates::x::a::Item");
    }

    #[test]
    fn only_src_and_the_three_root_names_are_special() {
        assert_eq!(
            names("crates/x/src/bin/tool.rs").0,
            "crates::x::bin::tool::Item"
        );
        assert_eq!(
            names("crates/x/tests/case.rs").0,
            "crates::x::tests::case::Item"
        );
        assert_eq!(names("build.rs").0, "build::Item");
    }

    #[test]
    fn a_pack_without_the_keys_keeps_the_whole_path() {
        let facts = facts_of("python", "pkg/src/mod.py", "class Item:\n    pass\n");
        let item = facts
            .symbols
            .iter()
            .find(|s| s.kind == codeskimr_domain::SymbolKind::Class)
            .map(|s| s.qualified_name.to_string());
        assert_eq!(item.as_deref(), Some("pkg.src.mod.Item"));
    }
}
