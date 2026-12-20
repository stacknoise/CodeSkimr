//! The packs tell how a signature writes default values (ADR 0262).

#[cfg(test)]
mod tests {
    use std::fs;
    use std::path::{Path, PathBuf};

    use codeskimr_application::ports::{SignatureLanguages, SignatureRules};
    use codeskimr_parsing::PackSignatureLanguages;

    /// The folder with the language packs of the repository.
    fn languages() -> PathBuf {
        Path::new(env!("CARGO_MANIFEST_DIR")).join("../../../languages")
    }

    /// A folder with one pack whose `language.toml` holds `extra` after the id.
    fn pack_with(extra: &str) -> tempfile::TempDir {
        let dir = tempfile::tempdir().expect("temp dir");
        let pack = dir.path().join("demo");
        fs::create_dir(&pack).expect("pack dir");
        let text = format!(
            "id = \"demo\"\ngrammar = \"demo\"\nextensions = [\"d\"]\nseparator = \".\"\ntier = \"full\"\ncomment_nodes = [\"comment\"]\n{extra}"
        );
        fs::write(pack.join("language.toml"), text).expect("manifest");
        dir
    }

    fn rules_of(root: &Path, language: &str) -> SignatureRules {
        PackSignatureLanguages::new(root).rules(language)
    }

    #[test]
    fn the_shipped_packs_say_what_ruby_and_go_need() {
        let root = languages();
        let ruby = rules_of(&root, "ruby");
        assert!(ruby.colon_value);
        let go = rules_of(&root, "go");
        assert_eq!(go.stop_marks, [":="]);
        assert!(!go.colon_value);
        assert_eq!(go.start_marks, ["="]);
        assert_eq!(rules_of(&root, "csharp").start_marks, ["="]);
        assert!(!rules_of(&root, "python").colon_value);
        assert_eq!(
            rules_of(&root, "no-such-language"),
            SignatureRules::default()
        );
    }

    #[test]
    fn the_start_marks_come_from_the_arguments_table() {
        let dir = pack_with("[arguments]\ndefaults = [\" := \"]\n[signature]\ncolon = \"value\"\n");
        let rules = rules_of(dir.path(), "demo");
        assert_eq!(rules.start_marks, [":="]);
        assert!(rules.colon_value);
    }

    #[test]
    fn a_wrong_table_leaves_the_defaults() {
        let valid = pack_with("[signature]\ncolon = \"value\"\n");
        assert!(
            rules_of(valid.path(), "demo").colon_value,
            "the demo pack reads"
        );
        for extra in [
            "[signature]\ncolon = \"anything\"\n",
            "[signature]\nstop_marks = [\"\"]\n",
            "[signature]\nunknown = 1\n",
        ] {
            let dir = pack_with(extra);
            assert_eq!(
                rules_of(dir.path(), "demo"),
                SignatureRules::default(),
                "{extra}"
            );
        }
    }
}
