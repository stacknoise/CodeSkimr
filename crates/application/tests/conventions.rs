//! Tests of the convention check with fake ports.

#[cfg(test)]
mod tests {
    use std::sync::Arc;

    use codeskimr_application::cancel::CancelToken;
    use codeskimr_application::config::Conventions;
    use codeskimr_application::conventions::{
        BASELINE_FILE, Baseline, CheckReport, CheckRequest, ConventionChecker, Detail,
        StoredProject,
    };
    use codeskimr_application::error::CodedError;
    use codeskimr_application::ports::{
        AnalyzeRequest, DiscoveredFile, Excerpt, FileAnalyzer, FileDiscovery, FileFacts,
        ReferenceSite, ReferenceSites, SimilarHit, SimilarQuery, SimilarityIndex, SourceText,
        SymbolFingerprints,
    };
    use codeskimr_codes::{Coded, ErrorCode, Severity};
    use codeskimr_domain::{
        BodyCounts, ContentHash, FingerprintParams, FolderPath, LanguageId, Layer, LayerName, Loc,
        Permission, PermissionSet, Position, Principal, QualifiedName, RelativePath, SnapshotId,
        SourceFile, Span, Symbol, SymbolCounts, SymbolId, SymbolKind, SymbolName, TokenId, winnow,
    };

    /// What the fake analyser finds in a file: code lines and the seed of its token stream.
    struct Body {
        loc: u32,
        seed: u32,
        /// A second function with the same body inside the first one.
        inner: bool,
        /// Whether its functions are constructors, and whether their bodies are plain (ADR 0135).
        constructor: Option<bool>,
        /// Whether it is a function that is no constructor and whose body is a plain mapping
        /// (ADR 0160): one step, and a plain one.
        mapping: bool,
        /// Cognitive complexity and parameters of its functions; `None` is a pack that does not count.
        counted: Option<(u32, u32, u32)>,
    }

    /// Files by path; `broken` fails to analyse.
    struct Disk {
        files: Vec<(&'static str, Body)>,
        broken: Option<&'static str>,
    }

    fn model<T>(value: Result<T, codeskimr_domain::ModelError>) -> Result<T, CodedError> {
        value.map_err(|_| CodedError::new(ErrorCode::UnexpectedInternalError))
    }

    impl FileDiscovery for Disk {
        fn discover(
            &self,
            _: &FolderPath,
            _: &[SourceFile],
            _: &CancelToken,
        ) -> Result<Vec<DiscoveredFile>, CodedError> {
            self.files
                .iter()
                .map(|(path, _)| *path)
                .chain(self.broken)
                .map(|path| {
                    Ok(DiscoveredFile {
                        path: model(RelativePath::new(path))?,
                        language: model(LanguageId::new(language_of(path)))?,
                        content_hash: model(ContentHash::new("h"))?,
                        changed: true,
                    })
                })
                .collect()
        }
    }

    /// The language of a fake file: by its ending, `rust` for every other.
    fn language_of(path: &str) -> &'static str {
        match path.rsplit('.').next() {
            Some("dart") => "dart",
            Some("r") => "r",
            _ => "rust",
        }
    }

    fn function(
        request: &AnalyzeRequest<'_>,
        file: &SourceFile,
        lines: (u32, u32),
        constructor: bool,
    ) -> Result<Symbol, CodedError> {
        let start = Position {
            line: lines.0,
            column: 0,
        };
        let end = Position {
            line: lines.1,
            column: 0,
        };
        let path = request.file.path.as_str();
        Ok(Symbol {
            is_test: false,
            is_entry: false,
            min_arguments: None,
            max_arguments: None,
            form: codeskimr_domain::CallForm::Member,
            return_type: None,
            type_parameters: None,
            id: request.ids.symbol(),
            file: file.id,
            kind: if constructor {
                SymbolKind::Constructor
            } else {
                SymbolKind::Function
            },
            name: model(SymbolName::new("run"))?,
            qualified_name: model(QualifiedName::new(format!("{path}::run")))?,
            parent: None,
            visibility: None,
            is_static: false,
            span: model(Span::new(start, end))?,
            signature: None,
            doc: None,
            origin: codeskimr_domain::SymbolOrigin::Syntax,
        })
    }

    fn prints(body: &Body, symbol: &Symbol) -> Result<SymbolFingerprints, CodedError> {
        let tokens: Vec<TokenId> = (body.seed..body.seed + 40)
            .map(|n| TokenId::node_kind(&format!("kind{n}")))
            .collect();
        let params = model(FingerprintParams::new(3, 2))?;
        Ok(SymbolFingerprints {
            symbol: symbol.id,
            fingerprints: winnow(&tokens, params),
        })
    }

    /// A body without code lines is an empty file: no function at all.
    fn symbols_of(
        body: &Body,
        request: &AnalyzeRequest<'_>,
        file: &SourceFile,
    ) -> Result<Vec<Symbol>, CodedError> {
        let mut symbols = Vec::new();
        if body.loc > 0 {
            symbols.push(function(
                request,
                file,
                (4, 40),
                body.constructor.is_some(),
            )?);
        }
        if body.inner {
            symbols.push(function(request, file, (10, 12), false)?);
        }
        Ok(symbols)
    }

    fn counts_of(body: &Body, symbol: &Symbol) -> SymbolCounts {
        SymbolCounts {
            symbol: symbol.id,
            loc: Loc(body.loc),
            body: Some(BodyCounts {
                cognitive: body.counted.map(|(cognitive, _, _)| cognitive),
                parameters: body.counted.map(|(_, parameters, _)| parameters),
                literals: body.counted.map(|(_, _, literals)| literals),
                plain_body: body.constructor.or(body.mapping.then_some(true)),
                steps: u32::from(body.mapping),
                ..BodyCounts::default()
            }),
            counted: true,
        }
    }

    impl FileAnalyzer for Disk {
        fn analyze(&self, request: &AnalyzeRequest<'_>) -> Result<FileFacts, CodedError> {
            let path = request.file.path.as_str();
            if self.broken == Some(path) {
                return Err(CodedError::new(ErrorCode::ParseTimeout));
            }
            let (_, body) = self
                .files
                .iter()
                .find(|(name, _)| *name == path)
                .ok_or_else(|| CodedError::new(ErrorCode::UnexpectedInternalError))?;
            let file = SourceFile {
                loc: Loc(body.loc),
                path: request.file.path.clone(),
                id: request.ids.file(),
                content_hash: request.file.content_hash.clone(),
                snapshot: request.snapshot,
                language: request.file.language.clone(),
                syntax_problems: Vec::new(),
                legacy_text: false,
            };
            let symbols = symbols_of(body, request, &file)?;
            Ok(FileFacts {
                check_names: Vec::new(),
                fingerprints: symbols
                    .iter()
                    .map(|symbol| prints(body, symbol))
                    .collect::<Result<_, _>>()?,
                counts: symbols
                    .iter()
                    .map(|symbol| counts_of(body, symbol))
                    .collect(),
                symbols,
                pending: Vec::new(),
                hashes: Vec::new(),
                literal_sites: Vec::new(),
                file,
            })
        }

        /// Stands for the `test_patterns` of a language pack: `test_*.py` is a test file.
        fn is_test_file(&self, _language: &LanguageId, path: &RelativePath) -> bool {
            path.as_str().rsplit('/').next().is_some_and(|name| {
                name.starts_with("test_")
                    && std::path::Path::new(name)
                        .extension()
                        .is_some_and(|ext| ext.eq_ignore_ascii_case("py"))
            })
        }
    }

    fn limits() -> Conventions {
        Conventions {
            max_function_lines: 40,
            max_cognitive_complexity: 15,
            max_parameters: 5,
            max_constructor_parameters: 0,
            duplicate_similarity_percent: 85,
            duplicate_min_lines: 5,
            duplicate_max_owners: 50,
            test_folders: vec!["spec".to_owned()],
            test_patterns: Vec::new(),
            exempt_calls: Vec::new(),
            allowed_numbers: Vec::new(),
            allowed_strings: Vec::new(),
            disabled_rules: Vec::new(),
            warning_rules: Vec::new(),
            info_rules: Vec::new(),
        }
    }

    fn checker(disk: Disk) -> ConventionChecker {
        checker_with(disk, limits())
    }

    fn checker_with(disk: Disk, limits: Conventions) -> ConventionChecker {
        checker_noted(disk, limits, &Notes::default())
    }

    fn checker_noted(disk: Disk, limits: Conventions, notes: &Notes) -> ConventionChecker {
        let disk = Arc::new(disk);
        ConventionChecker::new(disk.clone(), disk, Arc::new(notes.clone()), limits)
    }

    /// The text above every declaration: a comment line `note`, optionally after a blank line.
    #[derive(Clone, Default)]
    struct Notes {
        note: Option<&'static str>,
        blank_between: bool,
        /// The text of the baseline file of the project; there is none if left out.
        baseline: Option<String>,
    }

    impl SourceText for Notes {
        fn excerpt(
            &self,
            _: &FolderPath,
            path: &RelativePath,
            (first, last): (u32, u32),
            _: (u32, u64),
        ) -> Result<Excerpt, CodedError> {
            if path.as_str() == BASELINE_FILE {
                return self.baseline.as_deref().map_or_else(
                    || Err(CodedError::new(ErrorCode::SourcePathNotFound)),
                    |text| {
                        Ok(Excerpt {
                            lines: text.lines().map(str::to_owned).collect(),
                            truncated: false,
                        })
                    },
                );
            }
            let lines = (first..=last)
                .map(|line| match (last - line, self.note) {
                    (1, Some(note)) if !self.blank_between => note.to_owned(),
                    (1, Some(_)) => String::new(),
                    (2, Some(note)) if self.blank_between => note.to_owned(),
                    _ => "let x = 1;".to_owned(),
                })
                .collect();
            Ok(Excerpt {
                lines,
                truncated: false,
            })
        }
    }

    const REASON: &str = "// codeskimr: allow CHK-102 maps the storage row into the model";

    /// The files `a.rs` and `b.rs` with the same body; its cognitive complexity is `cognitive`.
    fn twins(cognitive: u32) -> Disk {
        let body = || Body {
            loc: 9,
            seed: 0,
            inner: false,
            constructor: None,
            mapping: false,
            counted: Some((cognitive, 1, 0)),
        };
        Disk {
            files: vec![("a.rs", body()), ("b.rs", body())],
            broken: None,
        }
    }

    fn copies_with(cognitive: u32, notes: &Notes) -> usize {
        let checker = checker_noted(twins(cognitive), limits(), notes);
        let report = run(&checker, Principal::local_owner(), &[]).expect("checked");
        report.findings.len()
    }

    #[test]
    fn a_pure_mapping_function_with_a_reasoned_marker_is_not_a_copy() {
        let notes = Notes {
            note: Some(REASON),
            blank_between: false,
            ..Notes::default()
        };
        assert_eq!(copies_with(0, &notes), 0);
    }

    #[test]
    fn without_a_marker_or_a_reason_the_copy_is_reported() {
        let bare = "// codeskimr: allow CHK-102";
        let notes = |note| Notes {
            note,
            blank_between: false,
            ..Notes::default()
        };
        assert_eq!(copies_with(0, &notes(None)), 1);
        assert_eq!(copies_with(0, &notes(Some(bare))), 1);
    }

    #[test]
    fn a_marker_cut_off_by_a_blank_line_does_not_count() {
        let notes = Notes {
            note: Some(REASON),
            blank_between: true,
            ..Notes::default()
        };
        assert_eq!(copies_with(0, &notes), 1);
    }

    #[test]
    fn a_function_with_branches_cannot_be_excused() {
        let notes = Notes {
            note: Some(REASON),
            blank_between: false,
            ..Notes::default()
        };
        assert_eq!(copies_with(1, &notes), 1);
    }

    const WIRING: &str = "// codeskimr: allow CHK-106 wires the services of the program";

    /// One file whose only function takes nine parameters and has cognitive complexity `cognitive`.
    fn wide(cognitive: u32) -> Disk {
        let body = Body {
            loc: 9,
            seed: 0,
            inner: false,
            constructor: None,
            mapping: false,
            counted: Some((cognitive, 9, 0)),
        };
        Disk {
            files: vec![("a.rs", body)],
            broken: None,
        }
    }

    fn wide_codes(cognitive: u32, note: Option<&'static str>) -> Vec<ErrorCode> {
        let notes = Notes {
            note,
            blank_between: false,
            ..Notes::default()
        };
        let report = run(
            &checker_noted(wide(cognitive), limits(), &notes),
            Principal::local_owner(),
            &[],
        )
        .expect("checked");
        report.findings.iter().map(|f| f.code).collect()
    }

    #[test]
    fn a_wiring_function_with_a_reasoned_marker_may_take_many_parameters() {
        assert_eq!(wide_codes(0, None), [ErrorCode::TooManyParameters]);
        assert_eq!(wide_codes(0, Some(WIRING)), []);
        // the other marker excuses a copy, not a parameter list
        assert_eq!(wide_codes(0, Some(REASON)), [ErrorCode::TooManyParameters]);
        // a function with a branch is no wiring
        assert_eq!(wide_codes(1, Some(WIRING)), [ErrorCode::TooManyParameters]);
    }

    fn root() -> FolderPath {
        FolderPath::new("/work").expect("valid folder")
    }

    fn run(
        checker: &ConventionChecker,
        principal: Principal,
        paths: &[&str],
    ) -> Result<codeskimr_application::conventions::CheckReport, CodedError> {
        let paths: Vec<String> = paths.iter().map(|path| (*path).to_owned()).collect();
        checker.check(&CheckRequest {
            principal: &principal,
            root: &root(),
            baseline_root: None,
            paths: &paths,
            stored: None,
            cancel: None,
        })
    }

    fn sample() -> Disk {
        Disk {
            files: vec![
                (
                    "src/a.rs",
                    Body {
                        loc: 12,
                        seed: 0,
                        inner: false,
                        constructor: None,
                        mapping: false,
                        counted: None,
                    },
                ),
                (
                    "src/b.rs",
                    Body {
                        loc: 90,
                        seed: 0,
                        inner: false,
                        constructor: None,
                        mapping: false,
                        counted: None,
                    },
                ),
                (
                    "tests/c.rs",
                    Body {
                        loc: 8,
                        seed: 500,
                        inner: false,
                        constructor: None,
                        mapping: false,
                        counted: None,
                    },
                ),
            ],
            broken: None,
        }
    }

    #[test]
    fn long_functions_and_copies_are_reported_in_path_order() {
        let report = run(&checker(sample()), Principal::local_owner(), &[]).expect("checked");
        assert_eq!(report.files_checked, 3);
        let codes: Vec<(&str, ErrorCode)> = report
            .findings
            .iter()
            .map(|finding| (finding.location.path.as_str(), finding.code))
            .collect();
        assert_eq!(
            codes,
            [
                ("src/b.rs", ErrorCode::DuplicateBlock),
                ("src/b.rs", ErrorCode::FunctionTooLong)
            ]
        );
        assert_eq!(
            report.findings[1].detail,
            Detail::TooLong {
                lines: 90,
                limit: 40
            }
        );
        let Detail::Duplicate {
            of,
            similarity_percent,
        } = &report.findings[0].detail
        else {
            panic!("a duplicate was expected");
        };
        assert_eq!(of.path.as_str(), "src/a.rs");
        assert_eq!(*similarity_percent, 100);
    }

    /// The sample files, checked with the baseline `text`.
    fn with_baseline(text: Option<String>) -> Result<CheckReport, CodedError> {
        let notes = Notes {
            baseline: text,
            ..Notes::default()
        };
        run(
            &checker_noted(sample(), limits(), &notes),
            Principal::local_owner(),
            &[],
        )
    }

    #[test]
    fn the_findings_of_the_baseline_are_known_and_new_ones_are_not() {
        let all = with_baseline(None).expect("checked");
        assert_eq!(all.findings.len(), 2);
        let long = all
            .findings
            .iter()
            .filter(|finding| finding.code == ErrorCode::FunctionTooLong)
            .cloned()
            .collect::<Vec<_>>();
        let text = Baseline::of(&long).render().expect("written");
        let report = with_baseline(Some(text)).expect("checked");
        assert_eq!(report.known, long);
        let new: Vec<ErrorCode> = report.findings.iter().map(|finding| finding.code).collect();
        assert_eq!(new, [ErrorCode::DuplicateBlock]);
    }

    #[test]
    fn a_baseline_that_holds_every_finding_leaves_a_clean_report() {
        let all = with_baseline(None).expect("checked");
        let text = Baseline::of(&all.findings).render().expect("written");
        let report = with_baseline(Some(text)).expect("checked");
        assert_eq!(report.findings, Vec::new());
        assert_eq!(report.known.len(), 2);
    }

    #[test]
    fn a_baseline_entry_hides_one_rule_at_one_symbol_only() {
        let all = with_baseline(None).expect("checked");
        let copy = all
            .findings
            .iter()
            .find(|finding| finding.code == ErrorCode::DuplicateBlock)
            .expect("a copy");
        let text = Baseline::of(std::slice::from_ref(copy))
            .render()
            .expect("written");
        let report = with_baseline(Some(text)).expect("checked");
        assert_eq!(report.known.len(), 1);
        assert_eq!(report.findings.len(), 1);
        assert_eq!(report.findings[0].code, ErrorCode::FunctionTooLong);
    }

    #[test]
    fn a_baseline_that_is_not_valid_fails_the_check() {
        for text in ["[[known]\nrule = ", "[[known]]\nrule = \"CHK-104\"\n"] {
            let error = with_baseline(Some(text.to_owned())).expect_err("refused");
            assert_eq!(error.code(), ErrorCode::ConfigParseFailed);
        }
    }

    #[test]
    fn the_baseline_is_rendered_sorted_and_reads_back() {
        let all = with_baseline(None).expect("checked");
        let baseline = Baseline::of(&all.findings);
        let again = Baseline::parse(&baseline.render().expect("written")).expect("read");
        assert_eq!(again, baseline);
        assert_eq!(baseline.len(), 2);
        assert_eq!(BASELINE_FILE, ".codeskimr-conventions-baseline.toml");
    }

    #[test]
    fn a_note_does_not_change_what_an_entry_hides_and_editing_never_adds_entries() {
        let all = with_baseline(None).expect("checked");
        let first = Baseline::of(&all.findings);
        let identity = first.entries()[0].identity();
        let noted = first
            .clone()
            .edited(&[], &[(identity.clone(), " ticket 7 ".to_owned())]);
        assert_eq!(noted.entries()[0].note.as_deref(), Some("ticket 7"));
        let text = noted.render().expect("written");
        let report = with_baseline(Some(text.clone())).expect("checked");
        assert_eq!(report.known.len(), 2);
        let again =
            Baseline::of(&all.findings).keeping_notes_of(&Baseline::parse(&text).expect("read"));
        assert_eq!(again, noted);
        let cleared = noted.edited(&[], &[(identity.clone(), String::new())]);
        assert_eq!(cleared.entries()[0].note, None);
        let ghost = ("CHK-999".to_owned(), "x".to_owned(), "y".to_owned());
        let removed = cleared.edited(&[identity], &[(ghost, "n".to_owned())]);
        assert_eq!(removed.len(), 1);
    }

    #[test]
    fn a_hostile_note_stays_text_and_adds_no_entry() {
        let all = with_baseline(None).expect("checked");
        let first = Baseline::of(&all.findings);
        let identity = first.entries()[0].identity();
        let hostile =
            "say \"hi\"\n[[known]]\nrule = \"CHK-999\"\npath = \"x\"\nsymbol = \"y\" # \\ \u{0}";
        let noted = first.edited(&[], &[(identity, hostile.to_owned())]);
        let again = Baseline::parse(&noted.render().expect("written")).expect("read");
        assert_eq!(again, noted);
        assert_eq!(again.len(), 2);
        assert_eq!(again.entries()[0].note.as_deref(), Some(hostile));
    }

    /// The codes of the findings for the sample files under `limits`.
    fn codes_with(limits: Conventions) -> Vec<ErrorCode> {
        let report = run(
            &checker_with(sample(), limits),
            Principal::local_owner(),
            &[],
        )
        .expect("checked");
        report.findings.iter().map(|f| f.code).collect()
    }

    #[test]
    fn small_functions_are_not_compared_for_duplicates() {
        let limits = Conventions {
            duplicate_min_lines: 100,
            ..limits()
        };
        assert_eq!(codes_with(limits), [ErrorCode::FunctionTooLong]);
    }

    #[test]
    fn a_fingerprint_shared_by_more_functions_than_the_limit_finds_no_copies() {
        let limits = Conventions {
            duplicate_max_owners: 1,
            ..limits()
        };
        assert_eq!(codes_with(limits), [ErrorCode::FunctionTooLong]);
    }

    fn constructors(plain: bool, parameters: u32) -> Disk {
        let body = || Body {
            loc: 9,
            seed: 0,
            inner: false,
            constructor: Some(plain),
            mapping: false,
            counted: Some((0, parameters, 0)),
        };
        Disk {
            files: vec![("src/a.rs", body()), ("src/b.rs", body())],
            broken: None,
        }
    }

    fn codes_of(disk: Disk) -> Vec<ErrorCode> {
        let report = run(&checker(disk), Principal::local_owner(), &[]).expect("checked");
        report.findings.iter().map(|finding| finding.code).collect()
    }

    #[test]
    fn constructors_that_only_hand_on_their_parameters_are_no_copies_and_may_take_many() {
        assert_eq!(codes_of(constructors(true, 9)), []);
    }

    #[test]
    fn constructors_that_do_more_are_still_copies_and_still_count_their_parameters() {
        assert_eq!(
            codes_of(constructors(false, 9)),
            [
                ErrorCode::TooManyParameters,
                ErrorCode::DuplicateBlock,
                ErrorCode::TooManyParameters
            ]
        );
    }

    fn constructor_codes_with(limit: u32) -> Vec<ErrorCode> {
        let mut own = limits();
        own.max_constructor_parameters = limit;
        let report = run(
            &checker_with(constructors(false, 9), own),
            Principal::local_owner(),
            &[],
        )
        .expect("checked");
        report.findings.iter().map(|finding| finding.code).collect()
    }

    #[test]
    fn constructors_have_their_own_parameter_limit_and_zero_means_the_general_one() {
        // 0: the general limit of 5 holds, 9 parameters are too many
        assert!(constructor_codes_with(0).contains(&ErrorCode::TooManyParameters));
        // a looser limit for constructors lets 9 parameters pass
        assert!(!constructor_codes_with(10).contains(&ErrorCode::TooManyParameters));
        // a limit below the count reports them
        assert!(constructor_codes_with(8).contains(&ErrorCode::TooManyParameters));
    }

    #[test]
    fn the_own_constructor_limit_does_not_loosen_the_limit_of_other_functions() {
        let mut own = limits();
        own.max_constructor_parameters = 20;
        let report = run(
            &checker_with(counted(1, 6, 0), own),
            Principal::local_owner(),
            &[],
        )
        .expect("checked");
        let codes: Vec<ErrorCode> = report.findings.iter().map(|finding| finding.code).collect();
        assert_eq!(codes, [ErrorCode::TooManyParameters]);
    }

    #[test]
    fn a_plain_body_does_not_excuse_a_function_that_is_no_constructor() {
        let mut disk = constructors(true, 9);
        for (_, body) in &mut disk.files {
            body.constructor = None;
        }
        assert_eq!(codes_of(disk).len(), 3);
    }

    fn mappings(cognitive: u32, plain: bool) -> Disk {
        mappings_taking(cognitive, plain, 0)
    }

    fn mappings_taking(cognitive: u32, plain: bool, parameters: u32) -> Disk {
        let body = || Body {
            loc: 9,
            seed: 0,
            inner: false,
            constructor: None,
            mapping: plain,
            counted: Some((cognitive, parameters, 0)),
        };
        Disk {
            files: vec![("src/a.rs", body()), ("src/b.rs", body())],
            broken: None,
        }
    }

    #[test]
    fn a_plain_mapping_is_no_copy_of_logic() {
        assert_eq!(codes_of(mappings(0, true)), []);
    }

    #[test]
    fn a_plain_mapping_with_too_many_parameters_is_still_reported() {
        // unlike a plain constructor (ADR 0135), a mapping only loses CHK-102 (ADR 0160)
        assert_eq!(
            codes_of(mappings_taking(0, true, 9)),
            [ErrorCode::TooManyParameters, ErrorCode::TooManyParameters]
        );
    }

    #[test]
    fn a_function_with_a_decision_or_with_a_body_that_works_is_still_a_copy() {
        let copy = [ErrorCode::DuplicateBlock];
        assert_eq!(codes_of(mappings(0, false)), copy);
        assert_eq!(codes_of(mappings(2, true)), copy);
    }

    fn counted(cognitive: u32, parameters: u32, literals: u32) -> Disk {
        Disk {
            files: vec![(
                "src/a.rs",
                Body {
                    loc: 12,
                    seed: 0,
                    inner: false,
                    constructor: None,
                    mapping: false,
                    counted: Some((cognitive, parameters, literals)),
                },
            )],
            broken: None,
        }
    }

    #[test]
    fn the_report_carries_the_severity_of_each_rule() {
        let mut gentle = limits();
        gentle.warning_rules = vec!["CHK-106".to_owned()];
        gentle.info_rules = vec!["CHK-101".to_owned()];
        let report = run(
            &checker_with(counted(16, 6, 3), gentle),
            Principal::local_owner(),
            &[],
        )
        .expect("checked");
        let severity = |code| report.severities.of(code);
        assert_eq!(severity(ErrorCode::TooManyParameters), Severity::Warning);
        assert_eq!(severity(ErrorCode::LiteralFound), Severity::Info);
        assert_eq!(severity(ErrorCode::ComplexityTooHigh), Severity::Error);
        assert!(report.fails(false), "the complexity finding is an error");
    }

    #[test]
    fn a_rule_that_is_switched_off_reports_nothing() {
        let mut off = limits();
        off.disabled_rules = vec!["CHK-105".to_owned(), "CHK-103".to_owned()];
        let report = run(
            &checker_with(counted(16, 6, 3), off),
            Principal::local_owner(),
            &[],
        )
        .expect("checked");
        let reported = report.findings.iter().map(|finding| finding.code);
        assert!(reported.eq([ErrorCode::LiteralFound, ErrorCode::TooManyParameters]));
        assert_eq!(
            report.not_checked,
            [ErrorCode::LayerViolation, ErrorCode::ComplexityTooHigh],
            "a switched-off rule is listed, so a clean report does not read as all rules met"
        );
    }

    #[test]
    fn a_function_above_the_cognitive_limit_or_the_parameter_limit_is_reported() {
        let report =
            run(&checker(counted(16, 6, 3)), Principal::local_owner(), &[]).expect("checked");
        let codes: Vec<ErrorCode> = report.findings.iter().map(|finding| finding.code).collect();
        assert_eq!(
            codes,
            [
                ErrorCode::LiteralFound,
                ErrorCode::ComplexityTooHigh,
                ErrorCode::TooManyParameters
            ]
        );
        assert_eq!(
            report.findings[0].detail,
            Detail::Literals {
                count: 3,
                lines: Vec::new()
            }
        );
        assert_eq!(
            report.findings[1].detail,
            Detail::Over {
                value: 16,
                limit: 15
            }
        );
        assert_eq!(
            report.findings[2].detail,
            Detail::Over { value: 6, limit: 5 }
        );
        assert_eq!(
            report.not_checked,
            [ErrorCode::LayerViolation],
            "a language that reports all three is checked for all three"
        );
        assert_eq!(report.not_checked_languages.len(), 0);
    }

    #[test]
    fn a_function_at_the_limits_is_clean() {
        let report =
            run(&checker(counted(15, 5, 0)), Principal::local_owner(), &[]).expect("checked");
        assert_eq!(report.findings.len(), 0);
    }

    fn literal_report(path: &'static str) -> usize {
        let disk = Disk {
            files: vec![(
                path,
                Body {
                    loc: 12,
                    seed: 0,
                    inner: false,
                    constructor: None,
                    mapping: false,
                    counted: Some((0, 0, 3)),
                },
            )],
            broken: None,
        };
        let report = run(&checker(disk), Principal::local_owner(), &[]).expect("checked");
        report
            .findings
            .iter()
            .filter(|finding| finding.code == ErrorCode::LiteralFound)
            .count()
    }

    #[test]
    fn literals_in_the_tools_folder_are_allowed_but_not_elsewhere() {
        assert_eq!(literal_report("tools/measure.py"), 0);
        assert_eq!(literal_report("src/tools/measure.py"), 1);
        assert_eq!(literal_report("src/measure.py"), 1);
    }

    #[test]
    fn test_files_of_a_language_are_not_checked_but_the_same_code_elsewhere_is() {
        assert_eq!(literal_report("src/test_measure.py"), 0);
        assert_eq!(literal_report("src/measure_test.py"), 1);
        assert_eq!(literal_report("src/measure.py"), 1);
    }

    #[test]
    fn files_in_test_folders_are_not_checked() {
        let limits = Conventions {
            test_folders: vec!["src".to_owned()],
            test_patterns: Vec::new(),
            exempt_calls: Vec::new(),
            allowed_numbers: Vec::new(),
            allowed_strings: Vec::new(),
            disabled_rules: Vec::new(),
            warning_rules: Vec::new(),
            info_rules: Vec::new(),
            ..limits()
        };
        let report = run(
            &checker_with(sample(), limits),
            Principal::local_owner(),
            &[],
        )
        .expect("checked");
        assert_eq!(report.files_checked, 1);
        assert_eq!(report.findings.len(), 0);
    }

    #[test]
    fn files_matching_a_test_pattern_are_not_checked() {
        let limits = |pattern: &str| Conventions {
            test_patterns: vec![pattern.to_owned()],
            exempt_calls: Vec::new(),
            allowed_numbers: Vec::new(),
            allowed_strings: Vec::new(),
            ..limits()
        };
        let checked = |pattern: &str| {
            run(
                &checker_with(sample(), limits(pattern)),
                Principal::local_owner(),
                &[],
            )
            .expect("checked")
            .files_checked
        };
        assert_eq!(checked("**/*.rs"), 0);
        assert_eq!(checked("**/*.testing.ts"), 3);
        // a pattern without `**/` is anchored at the project root
        assert_eq!(checked("*.rs"), 3);
        assert_eq!(checked("src/*.rs"), 1);
    }

    #[test]
    fn only_the_named_paths_are_checked() {
        let checker = checker(sample());
        let owner = Principal::local_owner();
        for (paths, files) in [
            (&["src"][..], 2),
            (&["./src/a.rs"][..], 1),
            (&["."][..], 3),
            (&["./"][..], 3),
            (&["src\\b.rs", "tests/"][..], 2),
            (&["src/a"][..], 0),
            (&["../etc/passwd"][..], 0),
        ] {
            let report = run(&checker, owner, paths).expect("checked");
            assert_eq!(report.files_checked, files, "{paths:?}");
        }
    }

    #[test]
    fn a_file_that_cannot_be_analysed_is_listed_not_fatal() {
        let disk = Disk {
            broken: Some("src/z.rs"),
            ..sample()
        };
        let report = run(&checker(disk), Principal::local_owner(), &[]).expect("checked");
        assert_eq!(report.files_checked, 3);
        assert_eq!(report.unchecked.len(), 1);
        assert_eq!(report.unchecked[0].code, ErrorCode::ParseTimeout);
    }

    #[test]
    fn the_report_names_the_rules_it_does_not_check() {
        let report = run(&checker(sample()), Principal::local_owner(), &[]).expect("checked");
        assert_eq!(
            report.not_checked,
            [
                ErrorCode::LayerViolation,
                ErrorCode::ComplexityTooHigh,
                ErrorCode::TooManyParameters,
                ErrorCode::LiteralFound
            ]
        );
    }

    #[test]
    fn the_report_names_the_languages_and_files_that_a_pack_leaves_unjudged() {
        let report = run(&checker(sample()), Principal::local_owner(), &[]).expect("checked");
        let rows: Vec<(&str, &str, u32)> = report
            .not_checked_languages
            .iter()
            .map(|row| (row.code.id(), row.language.as_str(), row.files))
            .collect();
        assert_eq!(
            rows,
            [
                ("CHK-101", "rust", 3),
                ("CHK-105", "rust", 3),
                ("CHK-106", "rust", 3)
            ]
        );
    }

    fn plain(inner: bool) -> Body {
        Body {
            loc: 12,
            seed: 0,
            inner,
            constructor: None,
            mapping: false,
            counted: None,
        }
    }

    #[test]
    fn several_languages_are_named_in_order_and_a_file_counts_once() {
        let disk = Disk {
            files: vec![
                ("src/z.r", plain(false)),
                ("src/a.dart", plain(true)),
                ("src/b.dart", plain(false)),
            ],
            broken: None,
        };
        let report = run(&checker(disk), Principal::local_owner(), &[]).expect("checked");
        let rows: Vec<(&str, &str, u32)> = report
            .not_checked_languages
            .iter()
            .map(|row| (row.code.id(), row.language.as_str(), row.files))
            .collect();
        assert_eq!(
            rows,
            [
                ("CHK-101", "dart", 2),
                ("CHK-101", "r", 1),
                ("CHK-105", "dart", 2),
                ("CHK-105", "r", 1),
                ("CHK-106", "dart", 2),
                ("CHK-106", "r", 1),
            ],
            "a.dart has two functions and still counts as one file"
        );
    }

    #[test]
    fn reading_source_needs_the_permission() {
        let reader = Principal::limited(PermissionSet::none().with(Permission::Read));
        let error = run(&checker(sample()), reader, &[]).expect_err("denied");
        assert_eq!(error.code(), ErrorCode::PermissionDenied);
    }

    fn only(files: Vec<(&'static str, Body)>) -> ConventionChecker {
        checker(Disk {
            files,
            broken: None,
        })
    }

    #[test]
    fn every_copy_names_the_first_original_and_reports_once() {
        let copy = || Body {
            loc: 5,
            seed: 0,
            inner: false,
            constructor: None,
            mapping: false,
            counted: None,
        };
        let checker = only(vec![("a.rs", copy()), ("b.rs", copy()), ("c.rs", copy())]);
        let report = run(&checker, Principal::local_owner(), &[]).expect("checked");
        let found: Vec<(&str, &str)> = report
            .findings
            .iter()
            .filter_map(|finding| match &finding.detail {
                Detail::Duplicate { of, .. } => {
                    Some((finding.location.path.as_str(), of.path.as_str()))
                }
                Detail::TooLong { .. }
                | Detail::Over { .. }
                | Detail::Literals { .. }
                | Detail::Layering { .. } => None,
            })
            .collect();
        assert_eq!(found, [("b.rs", "a.rs"), ("c.rs", "a.rs")]);
    }

    /// A stored project that answers every query with the same hits.
    struct Stored(Vec<SimilarHit>);

    impl SimilarityIndex for Stored {
        fn fingerprints_of(
            &self,
            _: SnapshotId,
            _: SymbolId,
        ) -> Result<Option<codeskimr_domain::Fingerprints>, CodedError> {
            Ok(None)
        }

        fn similar(
            &self,
            _: SnapshotId,
            _: &SimilarQuery<'_>,
        ) -> Result<Vec<SimilarHit>, CodedError> {
            Ok(self.0.clone())
        }
    }

    /// A stored project without references.
    struct NoReferences;

    impl ReferenceSites for NoReferences {
        fn references_from(
            &self,
            _: SnapshotId,
            _: &[RelativePath],
        ) -> Result<Vec<ReferenceSite>, CodedError> {
            Ok(Vec::new())
        }
    }

    fn hit(path: &str, percent: u32) -> SimilarHit {
        SimilarHit {
            symbol: SymbolId::new(9),
            qualified_name: QualifiedName::new(format!("{path}::run")).expect("name"),
            kind: SymbolKind::Function,
            path: RelativePath::new(path).expect("path"),
            span: Span::new(
                Position { line: 0, column: 0 },
                Position { line: 1, column: 0 },
            )
            .expect("span"),
            percent,
        }
    }

    fn duplicates_against(
        stored: &Stored,
        files: Vec<(&'static str, Body)>,
    ) -> Vec<(String, String)> {
        let checker = only(files);
        let request = CheckRequest {
            principal: &Principal::local_owner(),
            root: &root(),
            baseline_root: None,
            paths: &[],
            stored: Some(StoredProject {
                index: stored,
                references: &NoReferences,
                layers: &[],
                snapshot: SnapshotId::new(1),
            }),
            cancel: None,
        };
        let report = checker.check(&request).expect("checked");
        report
            .findings
            .iter()
            .filter_map(|finding| match &finding.detail {
                Detail::Duplicate { of, .. } => Some((
                    finding.location.path.as_str().to_owned(),
                    of.path.as_str().to_owned(),
                )),
                Detail::TooLong { .. }
                | Detail::Over { .. }
                | Detail::Literals { .. }
                | Detail::Layering { .. } => None,
            })
            .collect()
    }

    fn short(seed: u32) -> Body {
        Body {
            loc: 5,
            seed,
            inner: false,
            constructor: None,
            mapping: false,
            counted: None,
        }
    }

    #[test]
    fn a_copy_of_stored_code_outside_the_checked_files_is_found() {
        let stored = Stored(vec![hit("old/x.rs", 91)]);
        let found = duplicates_against(&stored, vec![("a.rs", short(0))]);
        assert_eq!(found, [("a.rs".to_owned(), "old/x.rs".to_owned())]);
    }

    /// How many copies of stored code are reported for one mapping function under `notes`.
    fn stored_copies_with(notes: &Notes) -> usize {
        let disk = Disk {
            files: vec![(
                "a.rs",
                Body {
                    loc: 9,
                    seed: 0,
                    inner: false,
                    constructor: None,
                    mapping: false,
                    counted: Some((0, 1, 0)),
                },
            )],
            broken: None,
        };
        let stored = Stored(vec![hit("old/x.rs", 91)]);
        let request = CheckRequest {
            principal: &Principal::local_owner(),
            root: &root(),
            baseline_root: None,
            paths: &[],
            stored: Some(StoredProject {
                index: &stored,
                references: &NoReferences,
                layers: &[],
                snapshot: SnapshotId::new(1),
            }),
            cancel: None,
        };
        let report = checker_noted(disk, limits(), notes)
            .check(&request)
            .expect("checked");
        report.findings.len()
    }

    #[test]
    fn a_marked_mapping_function_is_no_copy_of_stored_code_either() {
        let marked = Notes {
            note: Some(REASON),
            blank_between: false,
            ..Notes::default()
        };
        assert_eq!(stored_copies_with(&Notes::default()), 1);
        assert_eq!(stored_copies_with(&marked), 0);
    }

    #[test]
    fn stored_versions_of_checked_files_and_tests_are_no_originals() {
        // The first hit is the older version of the file itself, the second one lies in a test
        // folder; the third one counts.
        let stored = Stored(vec![
            hit("a.rs", 100),
            hit("spec/t.rs", 99),
            hit("lib/y.rs", 90),
        ]);
        let found = duplicates_against(&stored, vec![("a.rs", short(0))]);
        assert_eq!(found, [("a.rs".to_owned(), "lib/y.rs".to_owned())]);
        let none = duplicates_against(&Stored(vec![hit("a.rs", 100)]), vec![("a.rs", short(0))]);
        assert_eq!(none, []);
    }

    /// A stored project that lists its files with fingerprints and counts the queries it gets.
    struct Listed {
        files: Vec<&'static str>,
        asked: std::sync::atomic::AtomicUsize,
    }

    impl SimilarityIndex for Listed {
        fn fingerprints_of(
            &self,
            _: SnapshotId,
            _: SymbolId,
        ) -> Result<Option<codeskimr_domain::Fingerprints>, CodedError> {
            Ok(None)
        }

        fn similar(
            &self,
            _: SnapshotId,
            _: &SimilarQuery<'_>,
        ) -> Result<Vec<SimilarHit>, CodedError> {
            self.asked.fetch_add(1, std::sync::atomic::Ordering::SeqCst);
            Ok(vec![hit("old/x.rs", 91)])
        }

        fn fingerprinted_files(
            &self,
            _: SnapshotId,
        ) -> Result<Option<Vec<(RelativePath, LanguageId)>>, CodedError> {
            let language = LanguageId::new("rust").expect("language");
            Ok(Some(
                self.files
                    .iter()
                    .map(|path| (RelativePath::new(*path).expect("path"), language.clone()))
                    .collect(),
            ))
        }
    }

    /// How many queries the checker asks the index for one short function in `a.rs`.
    fn queries_with(files: Vec<&'static str>) -> usize {
        let stored = Listed {
            files,
            asked: std::sync::atomic::AtomicUsize::new(0),
        };
        let request = CheckRequest {
            principal: &Principal::local_owner(),
            root: &root(),
            baseline_root: None,
            paths: &[],
            stored: Some(StoredProject {
                index: &stored,
                references: &NoReferences,
                layers: &[],
                snapshot: SnapshotId::new(1),
            }),
            cancel: None,
        };
        only(vec![("a.rs", short(0))])
            .check(&request)
            .expect("checked");
        stored.asked.load(std::sync::atomic::Ordering::SeqCst)
    }

    #[test]
    fn nothing_is_asked_when_every_stored_file_is_checked_or_a_test() {
        // The older version of a.rs is checked now, the other one lies in a test folder.
        assert_eq!(queries_with(vec!["a.rs", "spec/t.rs"]), 0);
        // A stored file outside the check can hold an original: the function is asked for.
        assert_eq!(queries_with(vec!["a.rs", "lib/y.rs"]), 1);
    }

    #[test]
    fn the_stored_version_of_a_checked_file_without_functions_is_no_original() {
        // A function moved from empty-now.rs to a.rs: the stored copy lies in a checked file.
        let stored = Stored(vec![hit("gone.rs", 100)]);
        let found = duplicates_against(
            &stored,
            vec![
                ("a.rs", short(0)),
                (
                    "gone.rs",
                    Body {
                        loc: 0,
                        seed: 0,
                        inner: false,
                        constructor: None,
                        mapping: false,
                        counted: None,
                    },
                ),
            ],
        );
        assert_eq!(found, []);
    }

    #[test]
    fn a_copy_inside_the_checked_files_is_not_reported_twice() {
        let stored = Stored(vec![hit("old/x.rs", 91)]);
        let found = duplicates_against(&stored, vec![("a.rs", short(0)), ("b.rs", short(0))]);
        // b.rs copies a.rs (checked files first); a.rs copies the stored function.
        assert_eq!(
            found,
            [
                ("a.rs".to_owned(), "old/x.rs".to_owned()),
                ("b.rs".to_owned(), "a.rs".to_owned())
            ]
        );
    }

    #[test]
    fn a_function_and_one_inside_it_are_no_duplicates() {
        let nested = Body {
            loc: 5,
            seed: 0,
            inner: true,
            constructor: None,
            mapping: false,
            counted: None,
        };
        let report =
            run(&only(vec![("a.rs", nested)]), Principal::local_owner(), &[]).expect("checked");
        assert!(report.findings.is_empty(), "{:?}", report.findings);
    }

    #[test]
    fn a_path_that_selects_nothing_is_reported_and_a_name_prefix_is_no_match() {
        let checker = only(vec![
            (
                "src/a.rs",
                Body {
                    loc: 5,
                    seed: 0,
                    inner: false,
                    constructor: None,
                    mapping: false,
                    counted: None,
                },
            ),
            (
                "src/ab.rs",
                Body {
                    loc: 5,
                    seed: 9,
                    inner: false,
                    constructor: None,
                    mapping: false,
                    counted: None,
                },
            ),
        ]);
        let report =
            run(&checker, Principal::local_owner(), &["src/a", "src/ab.rs"]).expect("checked");
        assert_eq!(report.unmatched, ["src/a"]);
        assert_eq!(report.files_checked, 1);
    }

    /// Stored references: the pairs `(from, to)`, all of them in the file that is asked for.
    struct References(
        Vec<(&'static str, &'static str)>,
        codeskimr_domain::NamespaceGraph,
    );

    impl ReferenceSites for References {
        fn references_from(
            &self,
            _: SnapshotId,
            files: &[RelativePath],
        ) -> Result<Vec<ReferenceSite>, CodedError> {
            let span = Span::new(
                Position { line: 2, column: 0 },
                Position { line: 4, column: 1 },
            )
            .expect("span");
            let name = |text: &str| QualifiedName::new(text).expect("name");
            Ok(files
                .iter()
                .flat_map(|path| {
                    self.0.iter().map(move |(from, to)| ReferenceSite {
                        path: path.clone(),
                        from: name(from),
                        span,
                        to: name(to),
                    })
                })
                .collect())
        }

        fn namespaces(
            &self,
            _: SnapshotId,
        ) -> Result<codeskimr_domain::NamespaceGraph, CodedError> {
            Ok(self.1.clone())
        }
    }

    fn layer(name: &str, namespace: &str, may_use: Option<&[&str]>) -> Layer {
        Layer {
            name: LayerName::new(name).expect("layer"),
            namespaces: vec![QualifiedName::new(namespace).expect("namespace")],
            may_use: may_use.map(|names| {
                names
                    .iter()
                    .map(|target| LayerName::new(*target).expect("layer"))
                    .collect()
            }),
            level: None,
        }
    }

    fn layered(layers: &[Layer], pairs: Vec<(&'static str, &'static str)>) -> CheckReport {
        layered_in(layers, pairs, codeskimr_domain::NamespaceGraph::default())
    }

    fn layered_in(
        layers: &[Layer],
        pairs: Vec<(&'static str, &'static str)>,
        graph: codeskimr_domain::NamespaceGraph,
    ) -> CheckReport {
        let references = References(pairs, graph);
        let stored = Stored(Vec::new());
        let request = CheckRequest {
            principal: &Principal::local_owner(),
            root: &root(),
            baseline_root: None,
            paths: &[],
            stored: Some(StoredProject {
                index: &stored,
                references: &references,
                layers,
                snapshot: SnapshotId::new(1),
            }),
            cancel: None,
        };
        only(vec![("a.rs", short(0))])
            .check(&request)
            .expect("checked")
    }

    fn three_layers() -> Vec<Layer> {
        vec![
            layer("Domain", "app.domain", None),
            layer("Application", "app.application", Some(&["Domain"])),
            layer("Web", "app.web", Some(&["Application"])),
        ]
    }

    fn layer_findings(report: &CheckReport) -> Vec<(&str, &Detail)> {
        report
            .findings
            .iter()
            .filter(|finding| finding.code == ErrorCode::LayerViolation)
            .map(|finding| (finding.location.symbol.as_str(), &finding.detail))
            .collect()
    }

    #[test]
    fn a_function_that_uses_a_forbidden_layer_is_reported_once_per_layer() {
        let report = layered(
            &three_layers(),
            vec![
                ("app.web.Page.show", "app.domain.Order"),
                ("app.web.Page.show", "app.domain.Customer"),
                ("app.web.Page.show", "app.application.Service.place"),
                ("app.web.Page.show", "app.web.Page.render"),
                ("app.web.Page.show", "elsewhere.Thing"),
                ("app.application.Service.place", "app.domain.Order"),
            ],
        );
        let expected = Detail::Layering {
            from_layer: "Web".to_owned(),
            to_layer: "Domain".to_owned(),
            count: 2,
            lines: vec![2, 2],
        };
        assert_eq!(layer_findings(&report), [("app.web.Page.show", &expected)]);
        assert!(!report.not_checked.contains(&ErrorCode::LayerViolation));
    }

    #[test]
    fn layers_without_limits_leave_the_layer_rule_unchecked() {
        let free = [
            layer("Domain", "app.domain", None),
            layer("Web", "app.web", None),
        ];
        let report = layered(&free, vec![("app.web.Page.show", "app.domain.Order")]);
        assert_eq!(layer_findings(&report), []);
        assert!(report.not_checked.contains(&ErrorCode::LayerViolation));
    }

    #[test]
    fn a_layer_that_lists_the_root_judges_the_symbols_outside_every_namespace() {
        use codeskimr_domain::{NamespaceGraph, NamespaceNode};
        let node =
            |name: &str| NamespaceNode::counted(QualifiedName::new(name).expect("name"), 1, 1);
        let graph = NamespaceGraph {
            namespaces: vec![node("(root)"), node("app.domain")],
            edges: Vec::new(),
        };
        let layers = [
            layer("Loose", "(root)", Some(&[])),
            layer("Domain", "app.domain", None),
        ];
        let pairs = vec![("Loose.run", "app.domain.Order")];
        let report = layered_in(&layers, pairs.clone(), graph);
        let expected = Detail::Layering {
            from_layer: "Loose".to_owned(),
            to_layer: "Domain".to_owned(),
            count: 1,
            lines: vec![2],
        };
        assert_eq!(layer_findings(&report), [("Loose.run", &expected)]);
        assert_eq!(layer_findings(&layered(&layers, pairs)), []);
    }

    #[test]
    fn without_a_stored_project_the_layer_rule_is_not_checked() {
        let report = run(&checker(sample()), Principal::local_owner(), &[]).expect("checked");
        assert!(report.not_checked.contains(&ErrorCode::LayerViolation));
    }

    const MANY_FILES: u32 = 120;

    /// `MANY_FILES` long functions in files that the disk lists in reverse order, and a broken file.
    fn many_files() -> Disk {
        let mut files: Vec<(&'static str, Body)> = (0..MANY_FILES)
            .map(|number| {
                let path: &'static str = Box::leak(format!("src/f{number:03}.rs").into_boxed_str());
                let body = Body {
                    loc: 60 + number,
                    seed: number,
                    inner: false,
                    constructor: None,
                    mapping: false,
                    counted: Some((1, 1, 0)),
                };
                (path, body)
            })
            .collect();
        files.reverse();
        Disk {
            files,
            broken: Some("src/broken.rs"),
        }
    }

    type Seen = (Vec<(String, ErrorCode)>, Vec<(String, ErrorCode)>);

    /// The findings and the unchecked files of a report, as paths and codes in report order.
    fn seen(disk: Disk) -> Seen {
        let report = run(&checker(disk), Principal::local_owner(), &[]).expect("checked");
        let pair = |path: &RelativePath, code| (path.as_str().to_owned(), code);
        let found = report
            .findings
            .iter()
            .map(|finding| pair(&finding.location.path, finding.code))
            .collect();
        let unchecked = report
            .unchecked
            .iter()
            .map(|file| pair(&file.path, file.code))
            .collect();
        (found, unchecked)
    }

    /// The files are analysed on several threads: the report must not depend on which thread was
    /// faster (the order of the findings and of the unchecked files).
    #[test]
    fn many_files_give_the_same_report_every_time_whichever_thread_is_faster() {
        let first = seen(many_files());
        assert!(first.0.len() >= MANY_FILES as usize);
        assert!(first.0.windows(2).all(|pair| pair[0].0 <= pair[1].0));
        assert_eq!(first.1.len(), 1);
        assert_eq!(first.1[0].0, "src/broken.rs");
        for _ in 0..5 {
            assert_eq!(seen(many_files()), first);
        }
    }

    /// An analyser that panics on one file and gives the other files to a `Disk`.
    struct Panicking(Arc<Disk>);

    impl FileAnalyzer for Panicking {
        fn analyze(&self, request: &AnalyzeRequest<'_>) -> Result<FileFacts, CodedError> {
            assert_ne!(request.file.path.as_str(), "src/f007.rs", "a worker panics");
            self.0.analyze(request)
        }
    }

    /// A worker that panics must not make the results of other files slip onto the wrong path:
    /// every file is either checked or listed as unchecked, with an internal failure for the ones
    /// the worker did not finish.
    #[test]
    fn a_worker_that_panics_leaves_every_file_checked_or_unchecked() {
        let disk = Arc::new(many_files());
        let checker = ConventionChecker::new(
            disk.clone(),
            Arc::new(Panicking(disk)),
            Arc::new(Notes::default()),
            limits(),
        );
        let report = run(&checker, Principal::local_owner(), &[]).expect("checked");
        let lost = |file: &&codeskimr_application::conventions::Unchecked| {
            file.code == ErrorCode::UnexpectedInternalError
        };
        let internal: Vec<&str> = report
            .unchecked
            .iter()
            .filter(lost)
            .map(|file| file.path.as_str())
            .collect();
        assert!(internal.contains(&"src/f007.rs"));
        let files = MANY_FILES + 1;
        assert_eq!(
            report.files_checked as usize + report.unchecked.len(),
            files as usize
        );
        for finding in &report.findings {
            assert!(!internal.contains(&finding.location.path.as_str()));
        }
    }

    /// An analyser that raises the token of the check at its first file and counts its calls.
    struct Cancelling {
        disk: Arc<Disk>,
        token: CancelToken,
        calls: std::sync::atomic::AtomicUsize,
    }

    impl FileAnalyzer for Cancelling {
        fn analyze(&self, request: &AnalyzeRequest<'_>) -> Result<FileFacts, CodedError> {
            self.calls
                .fetch_add(1, std::sync::atomic::Ordering::Relaxed);
            self.token.cancel();
            self.disk.analyze(request)
        }
    }

    /// A cancel of the scan stops the check between two files: it fails with `ScanCancelled` and
    /// the workers leave most of the files alone (issue #2406).
    #[test]
    fn a_raised_token_stops_the_check_before_the_remaining_files() {
        let disk = Arc::new(many_files());
        let token = CancelToken::new();
        let analyzer = Arc::new(Cancelling {
            disk: disk.clone(),
            token: token.clone(),
            calls: std::sync::atomic::AtomicUsize::new(0),
        });
        let checker =
            ConventionChecker::new(disk, analyzer.clone(), Arc::new(Notes::default()), limits());
        let result = checker.check(&CheckRequest {
            principal: &Principal::local_owner(),
            root: &root(),
            baseline_root: None,
            paths: &[],
            stored: None,
            cancel: Some(&token),
        });
        let error = result.expect_err("cancelled");
        assert_eq!(error.code(), ErrorCode::ScanCancelled);
        let calls = analyzer.calls.load(std::sync::atomic::Ordering::Relaxed);
        assert!(calls < MANY_FILES as usize, "{calls} files analysed");
    }

    /// A token that is raised before the check starts: no file is analysed at all.
    #[test]
    fn a_token_raised_before_the_check_analyses_no_file() {
        let disk = Arc::new(many_files());
        let token = CancelToken::new();
        token.cancel();
        let analyzer = Arc::new(Cancelling {
            disk: disk.clone(),
            token: token.clone(),
            calls: std::sync::atomic::AtomicUsize::new(0),
        });
        let checker =
            ConventionChecker::new(disk, analyzer.clone(), Arc::new(Notes::default()), limits());
        let result = checker.check(&CheckRequest {
            principal: &Principal::local_owner(),
            root: &root(),
            baseline_root: None,
            paths: &[],
            stored: None,
            cancel: Some(&token),
        });
        assert_eq!(
            result.expect_err("cancelled").code(),
            ErrorCode::ScanCancelled
        );
        assert_eq!(analyzer.calls.load(std::sync::atomic::Ordering::Relaxed), 0);
    }
}
