//! The package of an ABAP file starts its names (ADR 0119): the folder below the starting folder,
//! its parts joined with `.`, then `::` and the names as before.

#[cfg(test)]
mod common;

#[cfg(test)]
mod tests {
    use std::path::{Path, PathBuf};
    use std::{fs, time::Duration};

    use super::common::{analyze_file, analyze_file_in};
    use codeskimr_application::ids::IdSequence;
    use codeskimr_application::ports::FileFacts;
    use codeskimr_domain::{FolderPath, RelativePath, SymbolKind};
    use codeskimr_parsing::{LanguagePacks, TreeSitterAnalyzer};

    const SOURCE: &str = "CLASS ZCL_Box DEFINITION PUBLIC.\n  PUBLIC SECTION.\n    METHODS Run.\nENDCLASS.\n\
                          CLASS zcl_box IMPLEMENTATION.\n  METHOD run.\n    helper( ).\n  ENDMETHOD.\nENDCLASS.\n";

    fn languages() -> PathBuf {
        Path::new(env!("CARGO_MANIFEST_DIR")).join("../../../languages")
    }

    /// The facts of `text` written to `path` and analysed as `language` in a project whose packages
    /// start in `start`; `None` analyses it without a starting folder (the call of `analyze_file`).
    fn facts_of(
        (path, text, language): (&str, &str, &str),
        start: Option<&str>,
        plain: bool,
    ) -> FileFacts {
        let folder = tempfile::tempdir().expect("folder");
        let file = folder.path().join(path);
        fs::create_dir_all(file.parent().expect("parent")).expect("folders");
        fs::write(file, text).expect("file");
        let analyzer = TreeSitterAnalyzer::new(
            LanguagePacks::load(&languages()).expect("packs load"),
            Duration::from_secs(10),
        );
        let ids = IdSequence::starting_at(1);
        let root = FolderPath::new(folder.path().to_string_lossy()).expect("root");
        if plain {
            return analyze_file(&analyzer, &ids, &root, path, language);
        }
        let start = start.map(|start| RelativePath::new(start).expect("start"));
        analyze_file_in(&analyzer, &ids, &root, (path, language), start.as_ref())
    }

    /// The qualified names of `SOURCE` written to `path` in a project whose packages start in
    /// `start`.
    fn names_at(path: &str, start: Option<&str>) -> Vec<String> {
        facts_of((path, SOURCE, "abap"), start, false)
            .symbols
            .iter()
            .map(|symbol| symbol.qualified_name.to_string())
            .collect()
    }

    fn first_name(path: &str) -> Option<String> {
        names_at(path, Some("src")).into_iter().next()
    }

    #[test]
    fn a_file_in_a_package_starts_its_names_with_the_package() {
        assert_eq!(
            names_at("src/zfoo/zbar/zcl_box.clas.abap", Some("src")),
            ["zfoo.zbar", "zfoo.zbar::zcl_box", "zfoo.zbar::zcl_box=>run"]
        );
    }

    #[test]
    fn every_file_of_a_package_gives_its_module_the_name_of_the_package() {
        assert_eq!(
            first_name("src/zfoo/a.clas.abap"),
            first_name("src/zfoo/b.clas.abap")
        );
        assert_eq!(first_name("src/zfoo/a.clas.abap").as_deref(), Some("zfoo"));
    }

    #[test]
    fn a_file_in_the_starting_folder_is_in_the_root_package_and_keeps_its_names() {
        assert_eq!(
            names_at("src/zcl_box.clas.abap", Some("src")),
            ["src/zcl_box.clas.abap", "zcl_box", "zcl_box=>run"]
        );
    }

    #[test]
    fn a_project_folder_as_starting_folder_makes_every_folder_a_package() {
        assert_eq!(
            names_at("zfoo/zcl_box.clas.abap", None),
            ["zfoo", "zfoo::zcl_box", "zfoo::zcl_box=>run"]
        );
    }

    #[test]
    fn a_folder_outside_the_starting_folder_is_a_package_as_it_lies() {
        assert_eq!(
            names_at("other/zcl_box.clas.abap", Some("src")),
            ["other", "other::zcl_box", "other::zcl_box=>run"]
        );
    }

    #[test]
    fn the_characters_of_the_name_syntax_in_a_folder_name_are_replaced() {
        assert_eq!(
            first_name("src/Z.Foo bar>=:x/zcl_box.clas.abap").as_deref(),
            Some("z_foo_bar___x")
        );
    }

    #[test]
    fn a_folder_with_a_control_character_is_replaced_too() {
        assert_eq!(
            first_name("src/z\u{202e}x/zcl_box.clas.abap").as_deref(),
            Some("z_x")
        );
    }

    #[test]
    fn the_package_is_the_module_symbol_and_the_types_below_it_keep_their_kinds() {
        let facts = facts_of(
            ("src/zfoo/zcl_box.clas.abap", SOURCE, "abap"),
            Some("src"),
            false,
        );
        let kinds: Vec<_> = facts.symbols.iter().map(|symbol| symbol.kind).collect();
        assert_eq!(
            kinds,
            [SymbolKind::Module, SymbolKind::Class, SymbolKind::Method]
        );
        let targets: Vec<_> = facts.pending.iter().map(|p| p.target.as_str()).collect();
        assert_eq!(
            targets,
            ["run", "helper"],
            "references stay by simple name, the method names itself as a possible override"
        );
    }

    #[test]
    fn other_languages_are_not_changed_by_a_starting_folder() {
        let unit = ("src/a/lib.rs", "fn f() {}\n", "rust");
        let names = |facts: FileFacts| -> Vec<String> {
            facts
                .symbols
                .iter()
                .map(|symbol| symbol.qualified_name.to_string())
                .collect()
        };
        assert_eq!(
            names(facts_of(unit, Some("src"), false)),
            names(facts_of(unit, None, true))
        );
    }
}
