//! Names that start with the name of the package (ADR 0287), on a small invented workspace and a
//! copy of the Rust pack that has the key switched on.

#[cfg(test)]
mod common;

#[cfg(test)]
mod tests {
    use std::fs;
    use std::path::{Path, PathBuf};
    use std::time::Duration;

    use super::common::repository_analyzer;
    use codeskimr_application::ids::IdSequence;
    use codeskimr_application::ports::{
        AnalyzeRequest, DiscoveredFile, FileAnalyzer, WorkspaceCrate,
    };
    use codeskimr_domain::{ContentHash, FolderPath, LanguageId, RelativePath, SnapshotId};
    use codeskimr_parsing::{LanguagePacks, TreeSitterAnalyzer};

    const SWITCH_ON: &str = "name_to = \"_\"\nnames_from_package = true";
    const SWITCH_OFF: &str = "name_to = \"_\"";

    /// Writes the text to `file` below `root`; the folders of the file are made first.
    fn write(root: &Path, file: &str, text: &str) {
        let target = root.join(file);
        let folder = target.parent().unwrap_or(root);
        fs::create_dir_all(folder)
            .and_then(|()| fs::write(&target, text))
            .expect("written");
    }

    /// Copies the folder `from` to `to`, folder by folder.
    fn copy(from: &Path, to: &Path) {
        let mut open = vec![PathBuf::new()];
        while let Some(inside) = open.pop() {
            fs::create_dir_all(to.join(&inside)).expect("folder");
            for entry in fs::read_dir(from.join(&inside)).expect("read").flatten() {
                let below = inside.join(entry.file_name());
                if entry.path().is_dir() {
                    open.push(below);
                } else {
                    fs::copy(entry.path(), to.join(&below)).expect("copy");
                }
            }
        }
    }

    /// An analyzer whose Rust pack has the key `names_from_package` taken out.
    fn plain_analyzer(work: &Path) -> TreeSitterAnalyzer {
        let languages = work.join("languages");
        copy(
            &Path::new(env!("CARGO_MANIFEST_DIR")).join("../../../languages"),
            &languages,
        );
        let manifest = languages.join("rust/language.toml");
        let text = fs::read_to_string(&manifest).expect("manifest");
        assert!(text.contains(SWITCH_ON));
        fs::write(&manifest, text.replace(SWITCH_ON, SWITCH_OFF)).expect("write");
        TreeSitterAnalyzer::new(
            LanguagePacks::load(&languages).expect("packs"),
            Duration::from_secs(10),
        )
    }

    fn project(root: &Path) {
        write(
            root,
            "crates/domain/Cargo.toml",
            "[package]\nname = \"demo-domain\"\n",
        );
        write(root, "crates/domain/src/lib.rs", "pub mod access;\n");
        write(
            root,
            "crates/domain/src/access.rs",
            "pub struct Permission;\n#[cfg(test)]\nmod tests {\n    fn holds() {}\n}\n",
        );
        write(root, "crates/domain/tests/glob.rs", "struct Case;\n");
        write(root, "loose/free.rs", "struct Free;\n");
    }

    /// The project on disk with its analyzer, its root and the packages the scan finds.
    fn found(
        analyzer: impl FnOnce(&Path) -> TreeSitterAnalyzer,
    ) -> (
        tempfile::TempDir,
        TreeSitterAnalyzer,
        FolderPath,
        Vec<WorkspaceCrate>,
    ) {
        let folder = tempfile::tempdir().expect("folder");
        project(folder.path());
        let analyzer = analyzer(folder.path());
        let root = FolderPath::new(folder.path().to_string_lossy()).expect("root");
        let packages = analyzer.naming_packages(&root);
        (folder, analyzer, root, packages)
    }

    fn qualified(
        analyzer: &TreeSitterAnalyzer,
        root: &FolderPath,
        packages: &[WorkspaceCrate],
        file: &str,
    ) -> Vec<String> {
        let discovered = DiscoveredFile {
            path: RelativePath::new(file).expect("path"),
            language: LanguageId::new("rust").expect("language"),
            content_hash: ContentHash::new("hash").expect("hash"),
            changed: true,
        };
        let ids = IdSequence::starting_at(1);
        let facts = analyzer
            .analyze(&AnalyzeRequest {
                root,
                snapshot: SnapshotId::new(1),
                file: &discovered,
                ids: &ids,
                starting_folder: None,
                packages,
            })
            .expect("analyzes");
        facts
            .symbols
            .iter()
            .map(|symbol| symbol.qualified_name.to_string())
            .collect()
    }

    #[test]
    fn the_names_in_a_file_of_a_package_start_with_the_name_of_the_package() {
        let (_folder, analyzer, root, packages) = found(|_| repository_analyzer());
        assert_eq!(packages.len(), 1);
        assert_eq!(packages[0].name, "demo_domain");
        assert_eq!(packages[0].folder, "crates/domain");

        let names = qualified(&analyzer, &root, &packages, "crates/domain/src/access.rs");
        assert!(names.contains(&"crates::domain::src::access".to_owned()));
        assert!(names.contains(&"demo_domain::access::Permission".to_owned()));
        assert!(names.contains(&"demo_domain::access::tests::holds".to_owned()));
        let root_names = qualified(&analyzer, &root, &packages, "crates/domain/src/lib.rs");
        assert!(root_names.contains(&"demo_domain::access".to_owned()));
        let outside = qualified(&analyzer, &root, &packages, "crates/domain/tests/glob.rs");
        assert!(outside.contains(&"demo_domain::tests::glob::Case".to_owned()));
    }

    #[test]
    fn a_file_outside_every_package_keeps_the_names_of_its_folders() {
        let (_folder, analyzer, root, packages) = found(|_| repository_analyzer());
        let names = qualified(&analyzer, &root, &packages, "loose/free.rs");
        assert!(names.contains(&"loose::free::Free".to_owned()));
    }

    #[test]
    fn without_the_key_nothing_changes() {
        let (_folder, analyzer, root, packages) = found(plain_analyzer);
        assert_eq!(packages.len(), 0);
        let names = qualified(&analyzer, &root, &[], "crates/domain/src/access.rs");
        assert!(names.contains(&"crates::domain::access::Permission".to_owned()));
    }

    #[test]
    fn the_naming_rules_say_that_the_pack_names_after_packages() {
        let folder = tempfile::tempdir().expect("folder");
        let without = plain_analyzer(folder.path()).naming_rules();
        assert_ne!(repository_analyzer().naming_rules(), without);
    }
}
