//! Which packs let a member of a receiver of unknown type go by what its file reaches (ADR 0309).

#[cfg(test)]
mod tests {
    use std::path::Path;
    use std::time::Duration;

    use codeskimr_application::ports::FileAnalyzer;
    use codeskimr_domain::LanguageId;
    use codeskimr_parsing::{LanguagePacks, TreeSitterAnalyzer};

    fn by_reach(language: &str) -> bool {
        let languages = Path::new(env!("CARGO_MANIFEST_DIR")).join("../../../languages");
        let analyzer = TreeSitterAnalyzer::new(
            LanguagePacks::load(&languages).expect("packs"),
            Duration::from_secs(10),
        );
        analyzer.members_by_reach(&LanguageId::new(language).expect("language"))
    }

    #[test]
    fn typescript_python_and_java_go_by_reach() {
        for language in ["typescript", "python", "java"] {
            assert!(by_reach(language), "{language}");
        }
    }

    #[test]
    fn the_other_packs_keep_every_candidate() {
        for language in [
            "rust",
            "csharp",
            "tsx",
            "javascript",
            "go",
            "kotlin",
            "abap",
        ] {
            assert!(!by_reach(language), "{language}");
        }
    }
}
