//! The names that the convention check gives the symbols (ADR 0303) are made beside the names of
//! the scan and are the very names an analysis without packages and without a starting folder gives
//! (what the check does): for Rust with packages and for ABAP with a starting folder.

#[cfg(test)]
mod common;

#[cfg(test)]
mod tests {
    use std::fs;
    use std::path::Path;

    use super::common::repository_analyzer;
    use codeskimr_application::ids::IdSequence;
    use codeskimr_application::ports::{
        AnalyzeRequest, DiscoveredFile, FileAnalyzer, FileFacts, WorkspaceCrate,
    };
    use codeskimr_domain::{ContentHash, FolderPath, LanguageId, RelativePath, SnapshotId};
    use codeskimr_parsing::TreeSitterAnalyzer;

    const RUST_SOURCE: &str = "pub struct Item { pub value: u32 }\n\
        impl Item {\n    pub fn run(&self) -> u32 { helper() }\n}\n\
        pub trait Shape {\n    fn area(&self) -> u32;\n}\n\
        fn helper() -> u32 { 1 }\n\
        pub mod inner {\n    pub fn deep() {}\n    pub struct Nested;\n    impl Nested {\n        pub fn go(&self) {}\n    }\n}\n\
        #[cfg(test)]\nmod tests {\n    #[test]\n    fn holds() {}\n}\n\
        impl std::fmt::Display for Item {\n    fn fmt(&self, f: &mut std::fmt::Formatter) -> std::fmt::Result { Ok(()) }\n}\n\
        impl Foreign {\n    pub fn extra(&self) {}\n}\n\
        impl inner::Nested {\n    pub fn again(&self) {}\n}\n\
        macro_rules! make { () => {}; }\n\
        fn outer() {\n    fn inside() {}\n    struct Local;\n    impl Local {\n        fn method(&self) {}\n    }\n}\n";
    const ABAP_SOURCE: &str = "CLASS ZCL_Box DEFINITION PUBLIC.\n  PUBLIC SECTION.\n    METHODS Run.\nENDCLASS.\n\
        CLASS zcl_box IMPLEMENTATION.\n  METHOD run.\n    helper( ).\n  ENDMETHOD.\nENDCLASS.\n\
        CLASS zcl_other IMPLEMENTATION.\n  METHOD go.\n    helper( ).\n  ENDMETHOD.\nENDCLASS.\n";
    const RUST_FILES: &[&str] = &[
        "crates/domain/src/lib.rs",
        "crates/domain/src/access.rs",
        "crates/domain/src/deep/mod.rs",
        "crates/domain/tests/glob.rs",
        "crates/app/src/main.rs",
        "loose/free.rs",
        "build.rs",
    ];
    const ABAP_FILES: &[(&str, Option<&str>)] = &[
        ("src/zfoo/zbar/zcl_box.clas.abap", Some("src")),
        ("src/zcl_box.clas.abap", Some("src")),
        ("other/zcl_box.clas.abap", Some("src")),
        ("zfoo/zcl_box.clas.abap", None),
        ("zcl_box.clas.abap", None),
        ("src/z.Foo bar/zcl_box.clas.abap", Some("src")),
    ];

    fn write(root: &Path, file: &str, text: &str) {
        let target = root.join(file);
        fs::create_dir_all(target.parent().unwrap_or(root))
            .and_then(|()| fs::write(&target, text))
            .expect("written");
    }

    fn facts(
        (analyzer, root): (&TreeSitterAnalyzer, &FolderPath),
        (file, language): (&str, &str),
        (starting_folder, packages): (Option<&RelativePath>, &[WorkspaceCrate]),
    ) -> FileFacts {
        let discovered = DiscoveredFile {
            path: RelativePath::new(file).expect("path"),
            language: LanguageId::new(language).expect("language"),
            content_hash: ContentHash::new("hash").expect("hash"),
            changed: true,
        };
        let ids = IdSequence::starting_at(1);
        analyzer
            .analyze(&AnalyzeRequest {
                root,
                snapshot: SnapshotId::new(1),
                file: &discovered,
                ids: &ids,
                starting_folder,
                packages,
            })
            .expect("analyzes")
    }

    /// The names of the check: those the scan facts carry, or its own names if none are carried.
    fn check_names_of(scan: &FileFacts) -> Vec<String> {
        let names: Vec<_> = if scan.check_names.is_empty() {
            scan.symbols
                .iter()
                .map(|s| s.qualified_name.clone())
                .collect()
        } else {
            scan.check_names.clone()
        };
        names.iter().map(ToString::to_string).collect()
    }

    fn names_of(facts: &FileFacts) -> Vec<String> {
        facts
            .symbols
            .iter()
            .map(|s| s.qualified_name.to_string())
            .collect()
    }

    #[test]
    fn rust_names_of_the_check_are_those_of_an_analysis_without_packages() {
        let folder = tempfile::tempdir().expect("folder");
        write(
            folder.path(),
            "crates/domain/Cargo.toml",
            "[package]\nname = \"demo-domain\"\n",
        );
        write(
            folder.path(),
            "crates/app/Cargo.toml",
            "[package]\nname = \"demo-app\"\n",
        );
        for file in RUST_FILES {
            write(folder.path(), file, RUST_SOURCE);
        }
        let analyzer = repository_analyzer();
        let root = FolderPath::new(folder.path().to_string_lossy()).expect("root");
        let packages = analyzer.naming_packages(&root);
        assert_eq!(packages.len(), 2);
        for file in RUST_FILES {
            let scan = facts((&analyzer, &root), (file, "rust"), (None, &packages));
            let check = facts((&analyzer, &root), (file, "rust"), (None, &[]));
            assert_eq!(check_names_of(&scan), names_of(&check), "{file}");
            assert_eq!(scan.symbols.len(), check.symbols.len(), "{file}");
        }
        let scan = facts(
            (&analyzer, &root),
            ("crates/domain/src/access.rs", "rust"),
            (None, &packages),
        );
        assert!(
            names_of(&scan)
                .iter()
                .any(|name| name.starts_with("demo_domain::"))
        );
        assert!(
            !scan.check_names.is_empty(),
            "the names differ in a package"
        );
    }

    #[test]
    fn a_file_outside_every_package_carries_no_names_of_the_check() {
        let folder = tempfile::tempdir().expect("folder");
        write(folder.path(), "loose/free.rs", RUST_SOURCE);
        let analyzer = repository_analyzer();
        let root = FolderPath::new(folder.path().to_string_lossy()).expect("root");
        let scan = facts((&analyzer, &root), ("loose/free.rs", "rust"), (None, &[]));
        assert_eq!(scan.check_names, []);
    }

    #[test]
    fn abap_names_of_the_check_are_those_of_an_analysis_without_a_starting_folder() {
        let folder = tempfile::tempdir().expect("folder");
        let analyzer = repository_analyzer();
        let root = FolderPath::new(folder.path().to_string_lossy()).expect("root");
        for (file, start) in ABAP_FILES {
            write(folder.path(), file, ABAP_SOURCE);
            let start = start.map(|start| RelativePath::new(start).expect("start"));
            let scan = facts((&analyzer, &root), (file, "abap"), (start.as_ref(), &[]));
            let check = facts((&analyzer, &root), (file, "abap"), (None, &[]));
            assert_eq!(check_names_of(&scan), names_of(&check), "{file}");
        }
    }
}
