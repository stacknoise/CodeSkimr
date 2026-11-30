//! The packages of a cargo workspace that the Rust pack finds (ADR 0136).

#[cfg(test)]
mod tests {
    use std::fs;
    use std::path::Path;
    use std::time::Duration;

    use codeskimr_application::ports::{FileAnalyzer, WorkspaceCrate};
    use codeskimr_domain::{FolderPath, RelativePath};
    use codeskimr_parsing::{LanguagePacks, TreeSitterAnalyzer};
    use tempfile::TempDir;

    fn analyzer() -> TreeSitterAnalyzer {
        let languages = Path::new(env!("CARGO_MANIFEST_DIR")).join("../../../languages");
        TreeSitterAnalyzer::new(
            LanguagePacks::load(&languages).expect("packs"),
            Duration::from_secs(10),
        )
    }

    fn write(root: &Path, path: &str, text: &str) {
        let at = root.join(path);
        fs::create_dir_all(at.parent().expect("folder")).expect("folder");
        fs::write(at, text).expect("file");
    }

    fn paths(list: &[&str]) -> Vec<RelativePath> {
        list.iter()
            .map(|path| RelativePath::new(*path).expect("path"))
            .collect()
    }

    fn found(root: &TempDir, files: &[&str]) -> Vec<WorkspaceCrate> {
        let folder = FolderPath::new(root.path().to_string_lossy()).expect("root");
        let mut crates = analyzer().workspace_crates(&folder, &paths(files));
        crates.sort_by(|a, b| a.name.cmp(&b.name));
        crates
    }

    fn manifest(name: &str, dependencies: &str) -> String {
        format!(
            "[package]\nname = \"{name}\"\nversion = \"1.0.0\"\n\n[dependencies]\n{dependencies}\n"
        )
    }

    #[test]
    fn a_package_is_named_as_code_writes_it_and_lists_the_packages_it_uses() {
        let root = TempDir::new().expect("root");
        write(
            root.path(),
            "crates/app/Cargo.toml",
            &manifest(
                "my-app",
                "my-core = { path = \"../core\" }\nserde = \"1\"\nold = { package = \"real-name\", version = \"1\" }",
            ),
        );
        write(
            root.path(),
            "crates/core/Cargo.toml",
            &manifest("my-core", ""),
        );
        let found = found(
            &root,
            &[
                "crates/app/src/main.rs",
                "crates/core/src/lib.rs",
                "crates/core/src/util.rs",
            ],
        );
        let names: Vec<&str> = found.iter().map(|c| c.name.as_str()).collect();
        assert_eq!(names, ["my_app", "my_core"]);
        assert_eq!(found[0].folder, "crates/app");
        assert_eq!(found[0].root_file.as_str(), "crates/app/src/main.rs");
        assert_eq!(found[0].uses, ["my_core", "real_name", "serde"]);
        assert_eq!(found[1].root_file.as_str(), "crates/core/src/lib.rs");
    }

    #[test]
    fn a_package_with_a_library_and_a_program_is_found_once_by_its_library() {
        let root = TempDir::new().expect("root");
        write(root.path(), "Cargo.toml", &manifest("both", ""));
        let found = found(&root, &["src/main.rs", "src/lib.rs"]);
        assert_eq!(found.len(), 1);
        assert_eq!(found[0].folder, "");
        assert_eq!(found[0].root_file.as_str(), "src/lib.rs");
    }

    #[test]
    fn a_folder_without_a_readable_manifest_or_a_name_is_no_package() {
        let root = TempDir::new().expect("root");
        write(
            root.path(),
            "virtual/Cargo.toml",
            "[workspace]\nmembers = []\n",
        );
        write(root.path(), "broken/Cargo.toml", "this is [not toml");
        let found = found(
            &root,
            &[
                "virtual/src/lib.rs",
                "broken/src/lib.rs",
                "missing/src/lib.rs",
                "x/not_src/lib.rs",
            ],
        );
        assert_eq!(found.len(), 0);
    }
}
