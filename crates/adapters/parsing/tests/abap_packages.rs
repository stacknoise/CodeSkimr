//! The package of an ABAP file starts its names (ADR 0119): the folder below the starting folder,
//! its parts joined with `.`, then `::` and the names as before.

#[cfg(test)]
mod tests {
    use std::path::{Path, PathBuf};
    use std::{fs, time::Duration};

    use codeskimr_application::ids::IdSequence;
    use codeskimr_application::ports::{AnalyzeRequest, DiscoveredFile, FileAnalyzer, FileFacts};
    use codeskimr_domain::{
        ContentHash, FolderPath, LanguageId, RelativePath, SnapshotId, SymbolKind,
    };
    use codeskimr_parsing::{LanguagePacks, TreeSitterAnalyzer};

    /// Analyzes `file` (relative to `root`) as `language`, in a project whose packages start in
    /// `starting_folder` (ADR 0119).
    fn analyze_file_in(
        analyzer: &TreeSitterAnalyzer,
        ids: &IdSequence,
        root: &FolderPath,
        (file, language): (&str, &str),
        starting_folder: Option<&RelativePath>,
    ) -> FileFacts {
        let discovered = DiscoveredFile {
            path: RelativePath::new(file).expect("path"),
            language: LanguageId::new(language).expect("language"),
            content_hash: ContentHash::new("hash").expect("hash"),
            changed: true,
        };
        let request = AnalyzeRequest {
            root,
            snapshot: SnapshotId::new(1),
            file: &discovered,
            ids,
            starting_folder,
        };
        analyzer.analyze(&request).expect("analyzes")
    }

    const SOURCE: &str = "CLASS ZCL_Box DEFINITION PUBLIC.\n  PUBLIC SECTION.\n    METHODS Run.\nENDCLASS.\n\
                          CLASS zcl_box IMPLEMENTATION.\n  METHOD run.\n    helper( ).\n  ENDMETHOD.\nENDCLASS.\n";

    fn languages() -> PathBuf {
        Path::new(env!("CARGO_MANIFEST_DIR")).join("../../../languages")
    }

    /// The qualified names of `SOURCE` written to `path` in a project whose packages start in
    /// `start`.
    fn names_at(path: &str, start: Option<&str>) -> Vec<String> {
        let folder = tempfile::tempdir().expect("folder");
        let file = folder.path().join(path);
        fs::create_dir_all(file.parent().expect("parent")).expect("folders");
        fs::write(file, SOURCE).expect("file");
        let analyzer = TreeSitterAnalyzer::new(
            LanguagePacks::load(&languages()).expect("packs load"),
            Duration::from_secs(10),
        );
        let start = start.map(|start| RelativePath::new(start).expect("start"));
        let facts = analyze_file_in(
            &analyzer,
            &IdSequence::starting_at(1),
            &FolderPath::new(folder.path().to_string_lossy()).expect("root"),
            (path, "abap"),
            start.as_ref(),
        );
        facts
            .symbols
            .iter()
            .map(|symbol| symbol.qualified_name.to_string())
            .collect()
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
        let one = names_at("src/zfoo/a.clas.abap", Some("src"));
        let other = names_at("src/zfoo/b.clas.abap", Some("src"));
        assert_eq!(one.first(), other.first());
        assert_eq!(one.first().map(String::as_str), Some("zfoo"));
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
        let names = names_at("src/Z.Foo bar>=:x/zcl_box.clas.abap", Some("src"));
        assert_eq!(names.first().map(String::as_str), Some("z_foo_bar___x"));
    }

    #[test]
    fn a_folder_with_a_control_character_is_replaced_too() {
        let names = names_at("src/z\u{202e}x/zcl_box.clas.abap", Some("src"));
        assert_eq!(names.first().map(String::as_str), Some("z_x"));
    }

    #[test]
    fn the_package_is_the_module_symbol_and_the_types_below_it_keep_their_kinds() {
        let folder = tempfile::tempdir().expect("folder");
        let path = "src/zfoo/zcl_box.clas.abap";
        let file = folder.path().join(path);
        fs::create_dir_all(file.parent().expect("parent")).expect("folders");
        fs::write(file, SOURCE).expect("file");
        let analyzer = TreeSitterAnalyzer::new(
            LanguagePacks::load(&languages()).expect("packs load"),
            Duration::from_secs(10),
        );
        let start = RelativePath::new("src").expect("start");
        let facts = analyze_file_in(
            &analyzer,
            &IdSequence::starting_at(1),
            &FolderPath::new(folder.path().to_string_lossy()).expect("root"),
            (path, "abap"),
            Some(&start),
        );
        let kinds: Vec<_> = facts.symbols.iter().map(|symbol| symbol.kind).collect();
        assert_eq!(
            kinds,
            [SymbolKind::Module, SymbolKind::Class, SymbolKind::Method]
        );
        let targets: Vec<_> = facts.pending.iter().map(|p| p.target.as_str()).collect();
        assert_eq!(targets, ["helper"], "references stay by simple name");
    }

    #[test]
    fn other_languages_are_not_changed_by_a_starting_folder() {
        let folder = tempfile::tempdir().expect("folder");
        let path = "src/a/lib.rs";
        let file = folder.path().join(path);
        fs::create_dir_all(file.parent().expect("parent")).expect("folders");
        fs::write(file, "fn f() {}\n").expect("file");
        let analyzer = TreeSitterAnalyzer::new(
            LanguagePacks::load(&languages()).expect("packs load"),
            Duration::from_secs(10),
        );
        let start = RelativePath::new("src").expect("start");
        let names = |start: Option<&RelativePath>| -> Vec<String> {
            analyze_file_in(
                &analyzer,
                &IdSequence::starting_at(1),
                &FolderPath::new(folder.path().to_string_lossy()).expect("root"),
                (path, "rust"),
                start,
            )
            .symbols
            .iter()
            .map(|symbol| symbol.qualified_name.to_string())
            .collect()
        };
        assert_eq!(names(Some(&start)), names(None));
    }
}
