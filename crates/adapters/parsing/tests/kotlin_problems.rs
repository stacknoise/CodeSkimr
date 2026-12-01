//! The syntax problems of a Kotlin file are told with the text of the file, not with the text
//! that was prepared for the parser (ADR 0137).

#[cfg(test)]
mod common;

#[cfg(test)]
mod tests {
    use std::fs;
    use std::path::{Path, PathBuf};
    use std::time::Duration;

    use super::common::analyze_file;
    use codeskimr_application::ids::IdSequence;
    use codeskimr_domain::FolderPath;
    use codeskimr_parsing::{LanguagePacks, TreeSitterAnalyzer};

    const PARSE_TIMEOUT: Duration = Duration::from_secs(10);

    fn languages_folder() -> PathBuf {
        Path::new(env!("CARGO_MANIFEST_DIR")).join("../../../languages")
    }

    #[test]
    fn a_problem_on_a_line_with_an_annotated_function_type_keeps_the_annotation() {
        let packs = LanguagePacks::load(&languages_folder()).expect("language packs load");
        let analyzer = TreeSitterAnalyzer::new(packs, PARSE_TIMEOUT);
        let folder =
            std::env::temp_dir().join(format!("codeskimr-kotlin-problems-{}", std::process::id()));
        fs::create_dir_all(&folder).expect("folder");
        let line = "fun broken(a: @Slot () -> Unit, b: Int {";
        fs::write(folder.join("Broken.kt"), format!("{line}\n")).expect("file");
        let root = FolderPath::new(folder.to_string_lossy()).expect("root");
        let facts = analyze_file(
            &analyzer,
            &IdSequence::starting_at(1),
            &root,
            "Broken.kt",
            "kotlin",
        );
        fs::remove_dir_all(&folder).ok();
        let problems = &facts.file.syntax_problems;
        assert!(problems.iter().any(|problem| problem.snippet == line));
    }
}
