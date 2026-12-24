//! Property tests of the parsers over all full-tier language packs (issue #1606).
//!
//! For random and mutated source text a parser must neither panic nor hang, and what it reports
//! must be consistent: unique symbol ids, parents that exist, spans inside the file, and the same
//! facts for the same text. The seeds are the test files of the packs under `languages/`.
//!
//! The run is deterministic (fixed seed, fixed number of cases) so that CI never shows a failure
//! that cannot be reproduced. `CODESKIMR_PROPTEST_CASES` raises the number of cases for a longer
//! search, `CODESKIMR_PROPTEST_SEED` changes the seed.

#[cfg(test)]
mod tests {
    use std::collections::HashSet;
    use std::fs;
    use std::path::{Path, PathBuf};
    use std::sync::OnceLock;
    use std::time::{Duration, Instant};

    use codeskimr_application::ids::IdSequence;
    use codeskimr_application::ports::{AnalyzeRequest, DiscoveredFile, FileAnalyzer, FileFacts};
    use codeskimr_codes::{Coded, ErrorCode};
    use codeskimr_domain::{ContentHash, FolderPath, LanguageId, RelativePath, SnapshotId};
    use codeskimr_parsing::{LanguagePacks, TreeSitterAnalyzer};
    use proptest::prelude::*;
    use proptest::test_runner::{Config, RngAlgorithm, TestRng, TestRunner};

    /// The packs of the full tier with the extension the test writes its files with.
    const FULL_PACKS: [(&str, &str); 12] = [
        ("c", "c"),
        ("cpp", "cpp"),
        ("csharp", "cs"),
        ("go", "go"),
        ("java", "java"),
        ("javascript", "js"),
        ("kotlin", "kt"),
        ("php", "php"),
        ("python", "py"),
        ("rust", "rs"),
        ("tsx", "tsx"),
        ("typescript", "ts"),
    ];
    const DEFAULT_CASES: u32 = 24;
    const DEFAULT_SEED: u8 = 7;
    const CASES_VARIABLE: &str = "CODESKIMR_PROPTEST_CASES";
    const SEED_VARIABLE: &str = "CODESKIMR_PROPTEST_SEED";
    const PARSE_TIMEOUT: Duration = Duration::from_secs(10);
    /// A file of this size must be analysed far faster than the parse timeout.
    const TIME_LIMIT: Duration = Duration::from_secs(8);
    /// A parser that has not answered after this long hangs.
    const HANG_LIMIT: Duration = Duration::from_secs(60);
    const MAX_SEED_BYTES: usize = 6000;
    const MAX_NOISE_CHARS: usize = 400;
    const MAX_EDITS: usize = 6;
    const FIRST_ID: u64 = 1;
    const HASH_TEXT: &str = "hash";
    const FILE_STEM: &str = "random_input";
    /// Characters that make the grammars of programming languages do something.
    const SYNTAX_CHARS: &str = "{}()[]<>;:,.=+-*/%&|!?@#$\\\"'`~^_ \t\n\r0123456789abcXYZ";
    /// Words that start declarations in many languages.
    const KEYWORDS: [&str; 24] = [
        "class ",
        "struct ",
        "fn ",
        "func ",
        "function ",
        "def ",
        "fun ",
        "interface ",
        "enum ",
        "namespace ",
        "package ",
        "import ",
        "use ",
        "impl ",
        "trait ",
        "public ",
        "static ",
        "return ",
        "if ",
        "else ",
        "for ",
        "while ",
        "/*",
        "//",
    ];

    fn repo_root() -> PathBuf {
        Path::new(env!("CARGO_MANIFEST_DIR")).join("../../..")
    }

    fn analyzer() -> &'static TreeSitterAnalyzer {
        static ANALYZER: OnceLock<TreeSitterAnalyzer> = OnceLock::new();
        ANALYZER.get_or_init(|| {
            let packs = LanguagePacks::load(&repo_root().join("languages")).expect("packs load");
            TreeSitterAnalyzer::new(packs, PARSE_TIMEOUT)
        })
    }

    fn env_number(name: &str, default: u32) -> u32 {
        std::env::var(name)
            .ok()
            .and_then(|value| value.parse().ok())
            .unwrap_or(default)
    }

    fn runner() -> TestRunner {
        let config = Config {
            cases: env_number(CASES_VARIABLE, DEFAULT_CASES),
            failure_persistence: None,
            ..Config::default()
        };
        let seed = u8::try_from(env_number(SEED_VARIABLE, u32::from(DEFAULT_SEED))).unwrap_or(0);
        let rng = TestRng::from_seed(RngAlgorithm::ChaCha, &[seed; 32]);
        TestRunner::new_with_rng(config, rng)
    }

    /// The test files of the pack that the pack's own tests use as input.
    fn seeds(pack: &str, extension: &str) -> Vec<String> {
        let folder = repo_root().join("languages").join(pack).join("tests");
        let mut texts: Vec<String> = fs::read_dir(folder)
            .into_iter()
            .flatten()
            .filter_map(Result::ok)
            .map(|entry| entry.path())
            .filter(|path| path.extension().is_some_and(|e| e == extension))
            .filter_map(|path| fs::read_to_string(path).ok())
            .filter(|text| text.len() <= MAX_SEED_BYTES)
            .collect();
        texts.sort();
        texts
    }

    /// One change of a text. Positions are fractions so that they fit any text.
    #[derive(Debug, Clone)]
    enum Edit {
        Cut(u16, u16),
        Copy(u16, u16, u16),
        Insert(u16, String),
        Truncate(u16),
    }

    fn edit() -> impl Strategy<Value = Edit> {
        let junk = prop_oneof![
            proptest::sample::select(KEYWORDS.to_vec()).prop_map(str::to_owned),
            proptest::string::string_regex("[{}()\\[\\];:<>=\"'`/*\\\\@#$ \n]{1,6}")
                .expect("regex"),
            any::<char>().prop_map(String::from),
        ];
        prop_oneof![
            (any::<u16>(), any::<u16>()).prop_map(|(a, b)| Edit::Cut(a, b)),
            (any::<u16>(), any::<u16>(), any::<u16>()).prop_map(|(a, b, c)| Edit::Copy(a, b, c)),
            (any::<u16>(), junk).prop_map(|(a, s)| Edit::Insert(a, s)),
            any::<u16>().prop_map(Edit::Truncate),
        ]
    }

    /// The byte offset of a char boundary that the fraction `at` of 65536 selects.
    fn boundary(text: &str, at: u16) -> usize {
        let mut offset = text.len() * usize::from(at) / (usize::from(u16::MAX) + 1);
        while !text.is_char_boundary(offset) {
            offset -= 1;
        }
        offset
    }

    fn apply(text: &mut String, edit: &Edit) {
        match edit {
            Edit::Cut(a, b) => {
                let (from, to) = ordered(text, *a, *b);
                text.replace_range(from..to, "");
            }
            Edit::Copy(a, b, c) => {
                let (from, to) = ordered(text, *a, *b);
                let piece = text.get(from..to).unwrap_or_default().to_owned();
                text.insert_str(boundary(text, *c), &piece);
            }
            Edit::Insert(a, junk) => text.insert_str(boundary(text, *a), junk),
            Edit::Truncate(a) => text.truncate(boundary(text, *a)),
        }
    }

    fn ordered(text: &str, a: u16, b: u16) -> (usize, usize) {
        let (a, b) = (boundary(text, a), boundary(text, b));
        (a.min(b), a.max(b))
    }

    /// A seed text after some edits.
    fn mutated(seeds: Vec<String>) -> impl Strategy<Value = String> {
        let count = seeds.len().max(1);
        (0..count, proptest::collection::vec(edit(), 1..=MAX_EDITS)).prop_map(
            move |(index, edits)| {
                let mut text = seeds.get(index).cloned().unwrap_or_default();
                for one in &edits {
                    apply(&mut text, one);
                }
                text
            },
        )
    }

    /// Text built from syntax characters and keywords, without any seed.
    fn soup() -> impl Strategy<Value = String> {
        let piece = prop_oneof![
            proptest::sample::select(KEYWORDS.to_vec()).prop_map(str::to_owned),
            proptest::sample::select(SYNTAX_CHARS.chars().collect::<Vec<_>>())
                .prop_map(String::from),
            proptest::string::string_regex("[A-Za-z_][A-Za-z0-9_]{0,8}").expect("regex"),
        ];
        proptest::collection::vec(piece, 0..MAX_NOISE_CHARS).prop_map(|pieces| pieces.concat())
    }

    /// Any text at all, including unusual unicode.
    fn anything() -> impl Strategy<Value = String> {
        proptest::collection::vec(any::<char>(), 0..MAX_NOISE_CHARS)
            .prop_map(|chars| chars.into_iter().collect())
    }

    /// Any bytes, mostly no valid UTF-8.
    fn bytes() -> impl Strategy<Value = Vec<u8>> {
        proptest::collection::vec(any::<u8>(), 0..MAX_NOISE_CHARS)
    }

    fn discovered(name: &str, language: &str) -> DiscoveredFile {
        DiscoveredFile {
            changed: true,
            language: LanguageId::new(language).expect("language"),
            content_hash: ContentHash::new(HASH_TEXT).expect("hash"),
            path: RelativePath::new(name).expect("path"),
        }
    }

    fn analyze(
        folder: &Path,
        language: &str,
        extension: &str,
        content: &[u8],
    ) -> Result<FileFacts, ErrorCode> {
        let name = format!("{FILE_STEM}.{extension}");
        fs::write(folder.join(&name), content).expect("write");
        let file = discovered(&name, language);
        let ids = IdSequence::starting_at(FIRST_ID);
        let root = FolderPath::new(folder.to_string_lossy()).expect("root");
        let request = AnalyzeRequest {
            starting_folder: None,
            packages: &[],
            ids: &ids,
            file: &file,
            snapshot: SnapshotId::new(FIRST_ID),
            root: &root,
        };
        analyzer().analyze(&request).map_err(|error| error.code())
    }

    /// What every result of a parser must satisfy; the message names the broken rule.
    fn check_consistent(facts: &FileFacts, content: &[u8]) -> Result<(), String> {
        let lines = content.split(|byte| *byte == b'\n').count();
        let ids: HashSet<_> = facts.symbols.iter().map(|symbol| symbol.id).collect();
        if ids.len() != facts.symbols.len() {
            return Err("two symbols share an id".to_owned());
        }
        for symbol in &facts.symbols {
            if symbol.parent.is_some_and(|parent| !ids.contains(&parent)) {
                return Err(format!(
                    "{}: the parent is no symbol",
                    symbol.qualified_name
                ));
            }
            let end = usize::try_from(symbol.span.end().line).unwrap_or(usize::MAX);
            if end > lines {
                return Err(format!(
                    "{}: ends on line {end} of {lines}",
                    symbol.qualified_name
                ));
            }
        }
        for reference in &facts.pending {
            if !ids.contains(&reference.from) {
                return Err(format!("{}: the reference has no symbol", reference.target));
            }
        }
        Ok(())
    }

    /// `analyze` on its own thread: a parser that never returns fails the test instead of CI.
    fn analyze_guarded(
        folder: &Path,
        language: &str,
        extension: &str,
        content: &[u8],
    ) -> Result<Result<FileFacts, ErrorCode>, String> {
        let (sender, receiver) = std::sync::mpsc::channel();
        let (folder, language, extension, content) = (
            folder.to_path_buf(),
            language.to_owned(),
            extension.to_owned(),
            content.to_vec(),
        );
        std::thread::spawn(move || {
            sender
                .send(analyze(&folder, &language, &extension, &content))
                .ok();
        });
        receiver
            .recv_timeout(HANG_LIMIT)
            .map_err(|_| format!("no result after {HANG_LIMIT:?}"))
    }

    /// Checks one text: no hang, only `PRS` errors, consistent and repeatable facts.
    fn check_text(
        folder: &Path,
        language: &str,
        extension: &str,
        content: &[u8],
    ) -> Result<(), String> {
        let started = Instant::now();
        let first = analyze_guarded(folder, language, extension, content)?;
        if started.elapsed() > TIME_LIMIT {
            return Err(format!("took {:?}", started.elapsed()));
        }
        let second = analyze_guarded(folder, language, extension, content)?;
        match (&first, &second) {
            (Ok(one), Ok(two)) if one != two => Err("two runs give different facts".to_owned()),
            (Ok(_), Err(code)) | (Err(code), Ok(_)) => Err(format!("one run fails with {code:?}")),
            (Err(code), _) if *code == ErrorCode::ParseTimeout => Err("parse timeout".to_owned()),
            (Ok(facts), _) => check_consistent(facts, content),
            (Err(_), _) => Ok(()),
        }
    }

    fn run<S>(pack: &str, extension: &str, strategy: &S, to_bytes: fn(&S::Value) -> Vec<u8>)
    where
        S: Strategy,
    {
        let folder = tempfile::tempdir().expect("temp dir");
        let result = runner().run(strategy, |value| {
            let content = to_bytes(&value);
            check_text(folder.path(), pack, extension, &content)
                .map_err(|reason| TestCaseError::fail(format!("{pack}: {reason}")))
        });
        if let Err(failure) = result {
            panic!("{failure}");
        }
    }

    #[test]
    fn the_unchanged_seeds_pass_the_same_checks() {
        let folder = tempfile::tempdir().expect("temp dir");
        for (pack, extension) in FULL_PACKS {
            let texts = seeds(pack, extension);
            assert!(!texts.is_empty(), "{pack}: no seed files");
            for text in texts {
                let checked = check_text(folder.path(), pack, extension, text.as_bytes());
                assert_eq!(checked, Ok(()), "{pack}");
                let facts = analyze(folder.path(), pack, extension, text.as_bytes());
                assert!(
                    facts.is_ok_and(|f| !f.symbols.is_empty()),
                    "{pack}: no symbols"
                );
            }
        }
    }

    #[test]
    fn mutated_pack_tests_keep_every_parser_consistent() {
        for (pack, extension) in FULL_PACKS {
            let strategy = mutated(seeds(pack, extension));
            run(pack, extension, &strategy, |text: &String| {
                text.clone().into_bytes()
            });
        }
    }

    #[test]
    fn syntax_soup_keeps_every_parser_consistent() {
        for (pack, extension) in FULL_PACKS {
            run(pack, extension, &soup(), |text: &String| {
                text.clone().into_bytes()
            });
        }
    }

    #[test]
    fn arbitrary_text_keeps_every_parser_consistent() {
        for (pack, extension) in FULL_PACKS {
            run(pack, extension, &anything(), |text: &String| {
                text.clone().into_bytes()
            });
        }
    }

    #[test]
    fn arbitrary_bytes_never_crash_a_parser() {
        for (pack, extension) in FULL_PACKS {
            run(pack, extension, &bytes(), |data: &Vec<u8>| data.clone());
        }
    }
}
