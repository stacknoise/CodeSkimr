//! The packs mark the functions and methods that the runtime or a framework calls by name
//! (ADR 0151).

#[cfg(test)]
mod common;

#[cfg(test)]
mod tests {
    use std::path::Path;
    use std::time::Duration;

    use super::common::analyze_file;
    use codeskimr_application::ids::IdSequence;
    use codeskimr_domain::FolderPath;
    use codeskimr_parsing::{LanguagePacks, TreeSitterAnalyzer};

    const PYTHON: &str = "class Config:\n    def __post_init__(self):\n        pass\n\n    \
        def __str__(self):\n        return ''\n\n    def __mangled(self):\n        pass\n\n    \
        def orphan(self):\n        pass\n\n\
        async def async_setup_entry(hass, entry):\n    return True\n\n\
        async def async_step_user(self, user_input=None):\n    return None\n";

    const PHP: &str = "<?php\nclass Money {\n    public function __toString() { return ''; }\n    \
        public function orphan() {}\n}\n";

    /// The names of the symbols of `source` that the pack marked as entry points.
    fn entries(language: &str, file: &str, source: &str) -> Vec<String> {
        let languages = Path::new(env!("CARGO_MANIFEST_DIR")).join("../../../languages");
        let analyzer = TreeSitterAnalyzer::new(
            LanguagePacks::load(&languages).expect("packs"),
            Duration::from_secs(10),
        );
        let dir = tempfile::tempdir().expect("dir");
        std::fs::write(dir.path().join(file), source).expect("source");
        let root = FolderPath::new(dir.path().to_string_lossy()).expect("root");
        let facts = analyze_file(
            &analyzer,
            &IdSequence::starting_at(1),
            &root,
            file,
            language,
        );
        let mut names: Vec<String> = facts
            .symbols
            .iter()
            .filter(|symbol| symbol.is_entry)
            .map(|symbol| symbol.name.to_string())
            .collect();
        names.sort();
        names
    }

    #[test]
    fn python_marks_dunders_and_framework_entry_points() {
        assert_eq!(
            entries("python", "config.py", PYTHON),
            [
                "__post_init__",
                "__str__",
                "async_setup_entry",
                "async_step_user"
            ]
        );
    }

    #[test]
    fn php_marks_the_magic_methods() {
        assert_eq!(entries("php", "money.php", PHP), ["__toString"]);
    }

    #[test]
    fn a_pack_without_the_table_marks_nothing() {
        let source = "export class A {\n  __proto__() {}\n  async_step_x() {}\n}\n";
        assert_eq!(entries("typescript", "a.ts", source), Vec::<String>::new());
    }
}
