//! Tests of loading language packs.

#[cfg(test)]
mod tests {
    use std::fs;
    use std::path::{Path, PathBuf};

    use codeskimr_codes::{Coded, ErrorCode};
    use codeskimr_domain::LanguageId;
    use codeskimr_parsing::{LanguagePack, LanguagePacks, Tier};

    fn fixture_pack() -> PathBuf {
        Path::new(env!("CARGO_MANIFEST_DIR")).join("tests/fixtures/languages/rust")
    }

    fn scratch(name: &str) -> PathBuf {
        let dir = std::env::temp_dir()
            .join(format!("codeskimr-packs-{name}-{}", std::process::id()))
            .join("rust");
        fs::create_dir_all(&dir).expect("temp dir");
        for file in ["language.toml", "symbols.scm"] {
            fs::copy(fixture_pack().join(file), dir.join(file)).expect("copy");
        }
        dir
    }

    fn remove(dir: &Path) {
        fs::remove_dir_all(dir.parent().expect("parent")).ok();
    }

    fn assert_invalid(dir: &Path, name: &str) {
        let error = LanguagePack::load(dir).err().expect("invalid");
        assert_eq!(error.code(), ErrorCode::LanguagePackInvalid, "{name}");
        remove(dir);
    }

    #[test]
    fn loads_the_fixture_pack() {
        let pack = LanguagePack::load(&fixture_pack()).expect("loads");
        assert_eq!(pack.id().as_str(), "rust");
        assert_eq!(pack.tier(), Tier::Full);
        assert_eq!(pack.extensions(), ["rs"]);
    }

    #[test]
    fn rejects_unknown_kind_and_visibility_labels() {
        for (name, extra) in [
            ("kind", "\n[modifier_kinds]\nconst = \"nonsense\"\n"),
            (
                "parent",
                "\n[visibility.parent_defaults]\nnonsense = \"public\"\n",
            ),
        ] {
            let dir = scratch(name);
            let manifest = fs::read_to_string(dir.join("language.toml")).expect("read");
            fs::write(dir.join("language.toml"), format!("{manifest}{extra}")).expect("write");
            assert_invalid(&dir, name);
        }
    }

    fn from_rust(file: &str) -> String {
        format!("[queries]\nfrom = \"rust\"\nfiles = [\"{file}\"]\n")
    }

    /// A pack `derived` beside the copy of the fixture pack `rust`, with `queries` in its manifest.
    fn derived(name: &str, queries: &str, own_symbols: bool) -> PathBuf {
        let rust = scratch(name);
        let dir = rust.with_file_name("derived");
        fs::create_dir_all(&dir).expect("dir");
        let manifest = fs::read_to_string(rust.join("language.toml")).expect("read");
        let manifest = manifest.replace("id = \"rust\"", "id = \"derived\"");
        fs::write(dir.join("language.toml"), format!("{manifest}\n{queries}")).expect("write");
        if own_symbols {
            fs::copy(rust.join("symbols.scm"), dir.join("symbols.scm")).expect("copy");
        }
        dir
    }

    #[test]
    fn a_pack_takes_query_files_over_from_another_pack() {
        let queries = from_rust("symbols.scm");
        let dir = derived("take-over", &queries, false);
        let pack = LanguagePack::load(&dir).expect("loads without an own symbols.scm");
        assert_eq!(pack.id().as_str(), "derived");
        remove(&dir);
    }

    #[test]
    fn the_own_file_adds_to_the_taken_over_one() {
        let queries = from_rust("symbols.scm");
        let dir = derived("add-to", &queries, true);
        LanguagePack::load(&dir).expect("both texts compile together");
        remove(&dir);
    }

    #[test]
    fn both_texts_are_compiled_and_the_own_one_follows_the_base() {
        let queries = from_rust("symbols.scm");
        // A broken own file breaks the pack: it is part of the query.
        let dir = derived("own-broken", &queries, true);
        fs::write(dir.join("symbols.scm"), "(no_such_node) @symbol.function").expect("write");
        assert_invalid(&dir, "own file");
        // A broken file of the base breaks the pack that takes it over, even with a good own file.
        let dir = derived("base-broken", &queries, true);
        let base = dir.with_file_name("rust").join("symbols.scm");
        fs::write(base, "(no_such_node) @symbol.function").expect("write");
        assert_invalid(&dir, "base file");
    }

    #[test]
    fn references_and_metrics_are_taken_over_like_symbols() {
        let queries = "[queries]\nfrom = \"rust\"\nfiles = [\"symbols.scm\", \"references.scm\"]\n";
        let dir = derived("references", queries, false);
        let base = dir.with_file_name("rust").join("references.scm");
        let loaded = LanguagePack::load(&dir).err().map(|e| e.to_string());
        assert_eq!(loaded, None);
        fs::write(base, "(no_such_node) @reference.call").expect("write");
        assert_invalid(&dir, "references of the base");
    }

    #[test]
    fn a_pack_without_its_own_symbols_file_and_without_queries_is_invalid() {
        let dir = derived("no-symbols", "", false);
        assert_invalid(&dir, "no symbols");
    }

    #[test]
    fn queries_that_break_the_rules_are_invalid() {
        for (name, queries) in [
            (
                "self",
                "[queries]\nfrom = \"derived\"\nfiles = [\"symbols.scm\"]\n",
            ),
            (
                "path",
                "[queries]\nfrom = \"../rust\"\nfiles = [\"symbols.scm\"]\n",
            ),
            (
                "missing",
                "[queries]\nfrom = \"nothing\"\nfiles = [\"symbols.scm\"]\n",
            ),
            (
                "file",
                "[queries]\nfrom = \"rust\"\nfiles = [\"highlights.scm\"]\n",
            ),
        ] {
            assert_invalid(&derived(name, queries, true), name);
        }
    }

    /// A shared folder `_common` beside the pack `derived`, holding `symbols.scm` with `text`.
    fn shared_folder(dir: &Path, text: &str) -> PathBuf {
        let shared = dir.with_file_name("_common");
        fs::create_dir_all(&shared).expect("dir");
        fs::write(shared.join("symbols.scm"), text).expect("write");
        shared
    }

    #[test]
    fn a_pack_takes_files_from_shared_folders_in_the_order_of_the_list() {
        let queries = "[queries]\nfrom = [\"_common\", \"rust\"]\nfiles = [\"symbols.scm\"]\n";
        let dir = derived("shared", queries, false);
        shared_folder(&dir, "(source_file) @symbol.module");
        LanguagePack::load(&dir).expect("both folders compile together");
        // A broken file of a shared folder breaks the pack that takes it.
        shared_folder(&dir, "(no_such_node) @symbol.function");
        assert_invalid(&dir, "shared folder");
    }

    #[test]
    fn a_shared_folder_that_is_not_there_makes_the_pack_invalid() {
        let queries = "[queries]\nfrom = \"_gone\"\nfiles = [\"symbols.scm\"]\n";
        assert_invalid(&derived("shared-gone", queries, true), "missing");
    }

    #[test]
    fn a_pack_cannot_take_files_from_a_pack_that_takes_files() {
        let queries = from_rust("symbols.scm");
        let dir = derived("chain", &queries, true);
        let rust = dir.with_file_name("rust");
        let manifest = fs::read_to_string(rust.join("language.toml")).expect("read");
        fs::write(
            rust.join("language.toml"),
            format!("{manifest}\n[queries]\nfrom = \"derived\"\nfiles = [\"metrics.scm\"]\n"),
        )
        .expect("write");
        assert_invalid(&dir, "chain");
    }

    #[test]
    fn test_patterns_tell_the_test_files_of_a_language() {
        let first = scratch("test-files");
        let dir = first.clone();
        let manifest = fs::read_to_string(dir.join("language.toml")).expect("read");
        let patterns = "test_patterns = [\"**/tests/**/*.rs\", \"**/*_test.rs\"]\n";
        fs::write(dir.join("language.toml"), format!("{patterns}{manifest}")).expect("write");
        let pack = LanguagePack::load(&dir).expect("loads");
        assert!(pack.is_test_file("crates/a/tests/it.rs"));
        assert!(pack.is_test_file("src/parser_test.rs"));
        assert!(!pack.is_test_file("src/parser.rs"));
        // `*` stays inside one folder name: a folder `test_helpers` holds no test file by its name.
        let dir = scratch("test-files-star");
        let manifest = fs::read_to_string(dir.join("language.toml")).expect("read");
        fs::write(
            dir.join("language.toml"),
            format!("test_patterns = [\"**/test_*.rs\"]\n{manifest}"),
        )
        .expect("write");
        let star = LanguagePack::load(&dir).expect("loads");
        assert!(star.is_test_file("src/test_parser.rs"));
        assert!(!star.is_test_file("src/test_helpers/real.rs"));
        remove(&dir);
        remove(&first);
    }

    #[test]
    fn a_broken_test_pattern_makes_the_pack_invalid() {
        let dir = scratch("broken-pattern");
        let manifest = fs::read_to_string(dir.join("language.toml")).expect("read");
        let patterns = "test_patterns = [\"**/[\"]\n";
        fs::write(dir.join("language.toml"), format!("{patterns}{manifest}")).expect("write");
        assert_invalid(&dir, "broken pattern");
    }

    #[test]
    fn rejects_unknown_manifest_keys() {
        let dir = scratch("keys");
        let manifest = fs::read_to_string(dir.join("language.toml")).expect("read");
        fs::write(
            dir.join("language.toml"),
            format!("{manifest}\nsurprise = 1\n"),
        )
        .expect("write");
        let error = LanguagePack::load(&dir).err().expect("invalid");
        assert_eq!(error.code(), ErrorCode::LanguagePackInvalid);
        remove(&dir);
    }

    #[test]
    fn rejects_queries_that_do_not_compile_or_use_unknown_captures() {
        for (name, query) in [
            ("syntax", "(unclosed"),
            ("capture", "(struct_item) @symbol.gizmo"),
        ] {
            let dir = scratch(name);
            fs::write(dir.join("symbols.scm"), query).expect("write");
            assert_invalid(&dir, name);
        }
    }

    #[test]
    fn rejects_manifests_with_an_unknown_grammar_or_a_foreign_id() {
        for (name, from, to) in [
            ("grammar", "grammar = \"rust\"", "grammar = \"klingon\""),
            ("id", "id = \"rust\"", "id = \"other\""),
        ] {
            let dir = scratch(name);
            let manifest = fs::read_to_string(dir.join("language.toml")).expect("read");
            fs::write(dir.join("language.toml"), manifest.replace(from, to)).expect("write");
            assert_invalid(&dir, name);
        }
    }

    #[test]
    fn finds_packs_by_language_and_reports_missing_ones() {
        let packs = LanguagePacks::load(fixture_pack().parent().expect("parent")).expect("loads");
        assert!(packs.get(&LanguageId::new("rust").expect("id")).is_ok());
        let missing = packs
            .get(&LanguageId::new("cobol").expect("id"))
            .err()
            .expect("missing");
        assert_eq!(missing.code(), ErrorCode::LanguagePackMissing);
    }

    #[test]
    fn requires_symbols_but_not_references() {
        let dir = scratch("files");
        assert!(
            LanguagePack::load(&dir).is_ok(),
            "references.scm is optional"
        );
        fs::remove_file(dir.join("symbols.scm")).expect("remove");
        assert_eq!(
            LanguagePack::load(&dir).err().expect("invalid").code(),
            ErrorCode::LanguagePackInvalid
        );
        remove(&dir);
    }

    #[test]
    fn accepts_manifest_files_and_test_patterns() {
        let dir = scratch("extra");
        let manifest = fs::read_to_string(dir.join("language.toml")).expect("read");
        let extra = "manifest_files = [\"Cargo.toml\"]\ntest_patterns = [\"tests/**\"]\n";
        fs::write(dir.join("language.toml"), format!("{extra}{manifest}")).expect("write");
        assert!(LanguagePack::load(&dir).is_ok());
        remove(&dir);
    }

    #[test]
    fn the_packs_that_deliver_the_facts_of_the_pattern_rules_say_so_themselves() {
        use codeskimr_application::ports::PatternLanguages;
        let root = Path::new(env!("CARGO_MANIFEST_DIR")).join("../../../languages");
        let judged = codeskimr_parsing::PackPatternLanguages::new(&root).judged();
        let expected = [
            "csharp",
            "java",
            "javascript",
            "kotlin",
            "python",
            "rust",
            "tsx",
            "typescript",
        ];
        assert_eq!(judged.into_iter().collect::<Vec<_>>(), expected);
    }

    #[test]
    fn only_the_packs_of_structurally_typed_languages_say_so() {
        use codeskimr_application::ports::PatternLanguages;
        let root = Path::new(env!("CARGO_MANIFEST_DIR")).join("../../../languages");
        let structural = codeskimr_parsing::PackPatternLanguages::new(&root).structural();
        let expected = ["python", "tsx", "typescript"];
        assert_eq!(structural.into_iter().collect::<Vec<_>>(), expected);
    }
}
