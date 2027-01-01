//! The code of an item of a review, before and after (ADR 0291, working mode), over fake ports.

#[cfg(test)]
mod tests {
    use std::collections::HashMap;

    use codeskimr_application::error::CodedError;
    use codeskimr_application::ports::{
        CodeIndex, CodeSpan, Excerpt, FileHit, ScanEntry, SearchHit, SourceAtCommit, SourceRoot,
        SourceRoots, SymbolDetail, SymbolKey, TypeFocus,
    };
    use codeskimr_application::review::code::{CodeAnswer, CodeReads, Unavailable, code_diff};
    use codeskimr_codes::ErrorCode;
    use codeskimr_domain::{
        AnnotationTarget, BranchName, CommitHash, FileId, FolderPath, ItemTarget, LanguageId,
        LayerEdge, NamespaceGraph, Position, Project, ProjectId, ProjectName, ProjectSource,
        QualifiedName, RelativePath, ReviewScope, RowKind, ScanMode, ScanRefs, Snapshot,
        SnapshotId, Span, Symbol, SymbolId, SymbolKind, SymbolName, SymbolOrigin, Timestamp,
    };

    const BASE: SnapshotId = SnapshotId::new(1);
    const NEWEST: SnapshotId = SnapshotId::new(2);

    /// The scans and symbols: a symbol per snapshot, and the commit of a snapshot (none if absent).
    #[derive(Default)]
    struct Index {
        commits: HashMap<SnapshotId, String>,
        symbols: HashMap<SnapshotId, (String, u32, u32)>,
    }

    fn entry(snapshot: SnapshotId, commit: Option<&String>) -> ScanEntry {
        ScanEntry {
            scan: snapshot.get(),
            snapshot,
            created: Timestamp(0),
            commit: commit.map(|text| CommitHash::new(text.clone()).unwrap()),
            refs: ScanRefs::default(),
            release: None,
            base_scan: false,
            mode: ScanMode::Full,
            files: 1,
            symbols: 1,
            duration_ms: None,
            files_changed: None,
            program_version: None,
            origin: None,
            steps: Vec::new(),
            wrote: true,
        }
    }

    fn detail(path: &str, first: u32, last: u32) -> SymbolDetail {
        let at = |line| Position { line, column: 0 };
        SymbolDetail {
            symbol: Symbol {
                is_test: false,
                is_entry: false,
                min_arguments: None,
                max_arguments: None,
                form: codeskimr_domain::CallForm::Member,
                return_type: None,
                type_parameters: None,
                id: SymbolId::new(1),
                file: FileId::new(1),
                kind: SymbolKind::Method,
                name: SymbolName::new("Pay").unwrap(),
                qualified_name: QualifiedName::new("Shop.Cart.Pay").unwrap(),
                parent: None,
                visibility: None,
                is_static: false,
                span: Span::new(at(first), at(last)).unwrap(),
                signature: None,
                doc: None,
                origin: SymbolOrigin::Syntax,
            },
            path: RelativePath::new(path).unwrap(),
            language: LanguageId::new("typescript").unwrap(),
            members: Vec::new(),
            metrics: Vec::new(),
            same_name: 0,
        }
    }

    impl CodeIndex for Index {
        fn scan_history(&self, _: ProjectId) -> Result<Vec<ScanEntry>, CodedError> {
            Ok([BASE, NEWEST]
                .into_iter()
                .map(|snapshot| entry(snapshot, self.commits.get(&snapshot)))
                .collect())
        }

        fn latest_snapshot(&self, _: ProjectId) -> Result<Option<Snapshot>, CodedError> {
            Ok(None)
        }

        fn search(&self, _: SnapshotId, _: &str, _: u32) -> Result<Vec<SearchHit>, CodedError> {
            Ok(Vec::new())
        }

        fn symbol(
            &self,
            snapshot: SnapshotId,
            _: &SymbolKey,
        ) -> Result<Option<SymbolDetail>, CodedError> {
            Ok(self
                .symbols
                .get(&snapshot)
                .map(|(path, first, last)| detail(path, *first, *last)))
        }

        fn search_files(&self, _: SnapshotId, _: &str, _: u32) -> Result<Vec<FileHit>, CodedError> {
            Ok(Vec::new())
        }

        fn code_spans(
            &self,
            _: SnapshotId,
            _: &RelativePath,
            _: (u32, u32),
        ) -> Result<Vec<CodeSpan>, CodedError> {
            Ok(Vec::new())
        }

        fn layer_edges(&self, _: SnapshotId) -> Result<Vec<LayerEdge>, CodedError> {
            Ok(Vec::new())
        }

        fn namespace_graph(&self, _: SnapshotId) -> Result<NamespaceGraph, CodedError> {
            Err(CodedError::new(ErrorCode::UnexpectedInternalError))
        }

        fn type_focus(&self, _: SnapshotId, _: SymbolId) -> Result<Option<TypeFocus>, CodedError> {
            Ok(None)
        }
    }

    /// The lines of a file at a commit, by commit and path.
    struct Commits(HashMap<(String, String), Vec<String>>);

    impl SourceAtCommit for Commits {
        fn excerpt_at(
            &self,
            at: (&FolderPath, &CommitHash),
            path: &RelativePath,
            range: (u32, u32),
            _: (u32, u64),
        ) -> Result<Excerpt, CodedError> {
            let key = (at.1.as_str().to_owned(), path.as_str().to_owned());
            let lines = self
                .0
                .get(&key)
                .ok_or_else(|| CodedError::new(ErrorCode::SourcePathNotFound))?;
            let skip = usize::try_from(range.0 - 1).unwrap();
            let take = usize::try_from(range.1 - range.0 + 1).unwrap();
            Ok(Excerpt {
                lines: lines.iter().skip(skip).take(take).cloned().collect(),
                truncated: false,
            })
        }
    }

    struct Roots;

    impl SourceRoots for Roots {
        fn root_of(&self, _: &Project) -> Option<SourceRoot> {
            let folder = FolderPath::new("/clone").unwrap();
            Some(SourceRoot {
                code: folder.clone(),
                files: folder,
            })
        }
    }

    fn project(git: bool) -> Project {
        let source = if git {
            ProjectSource::Git {
                url: "https://example.org/shop.git".parse().unwrap(),
                branch: BranchName::new("main").unwrap(),
                credential: None,
            }
        } else {
            ProjectSource::Folder(FolderPath::new("/shop").unwrap())
        };
        Project {
            id: ProjectId::new(7),
            name: ProjectName::new("shop").unwrap(),
            source,
            layers: Vec::new(),
        }
    }

    fn scope() -> ReviewScope {
        ReviewScope {
            base: BASE,
            targets: vec![NEWEST],
            base_label: None,
            target_label: None,
        }
    }

    fn pay() -> ItemTarget {
        ItemTarget::Symbol(AnnotationTarget {
            kind: SymbolKind::Method,
            name: QualifiedName::new("Shop.Cart.Pay").unwrap(),
            parameters: Vec::new(),
        })
    }

    fn lines(text: &[&str]) -> Vec<String> {
        text.iter().map(|line| (*line).to_owned()).collect()
    }

    /// A world where the symbol is at lines 1 to 3 in `a.ts` in both snapshots, with the commits
    /// `c1` and `c2`, and its middle line changed.
    fn world() -> (Index, Commits) {
        let mut index = Index::default();
        for (snapshot, commit) in [(BASE, "c1"), (NEWEST, "c2")] {
            index.commits.insert(snapshot, commit.repeat(20));
            index.symbols.insert(snapshot, ("a.ts".to_owned(), 0, 2));
        }
        let mut files = HashMap::new();
        files.insert(
            ("c1".repeat(20), "a.ts".to_owned()),
            lines(&["open", "old", "close"]),
        );
        files.insert(
            ("c2".repeat(20), "a.ts".to_owned()),
            lines(&["open", "new", "close"]),
        );
        (index, Commits(files))
    }

    fn run(index: &Index, commits: &Commits, git: bool) -> CodeAnswer {
        let reads = CodeReads {
            index,
            roots: &Roots,
            at: commits,
            states: &[],
        };
        code_diff(&reads, &project(git), &scope(), &pay()).unwrap()
    }

    #[test]
    fn the_commits_of_the_states_of_a_work_are_found_when_the_history_has_none() {
        let (index, commits) = world();
        let bare = Index {
            symbols: index.symbols.clone(),
            ..Index::default()
        };
        let states: Vec<ScanEntry> = [BASE, NEWEST]
            .into_iter()
            .map(|snapshot| entry(snapshot, index.commits.get(&snapshot)))
            .collect();
        let reads = CodeReads {
            index: &bare,
            roots: &Roots,
            at: &commits,
            states: &states,
        };
        let shown = code_diff(&reads, &project(true), &scope(), &pay()).unwrap();
        assert!(matches!(shown, CodeAnswer::Diff(_)));
        assert_eq!(
            run(&bare, &commits, true),
            CodeAnswer::Unavailable(Unavailable::NoCommit),
            "without the states there is no commit"
        );
    }

    #[test]
    fn the_code_is_read_at_both_commits_and_compared() {
        let (index, commits) = world();
        let CodeAnswer::Diff(shown) = run(&index, &commits, true) else {
            panic!("a diff was expected");
        };
        assert_eq!(shown.old.unwrap().lines, ["open", "old", "close"]);
        assert_eq!(shown.new.unwrap().first_line, 1);
        let kinds: Vec<RowKind> = shown.diff.rows.iter().map(|row| row.kind).collect();
        assert_eq!(kinds, [RowKind::Equal, RowKind::Changed, RowKind::Equal]);
    }

    /// The line the reader hands out for the old commit, before it fails for the new one.
    const CANARY: &str = "CanaryLine6b1d";

    /// A reader that hands out a canary line at the base and fails with its code at the newest
    /// commit: the failure must not carry the text that was read before it.
    struct Failing(ErrorCode);

    impl SourceAtCommit for Failing {
        fn excerpt_at(
            &self,
            at: (&FolderPath, &CommitHash),
            _: &RelativePath,
            _: (u32, u32),
            _: (u32, u64),
        ) -> Result<Excerpt, CodedError> {
            if at.1.as_str().starts_with("c2") {
                return Err(CodedError::new(self.0));
            }
            Ok(Excerpt {
                lines: lines(&[CANARY]),
                truncated: false,
            })
        }
    }

    #[test]
    fn a_failure_of_the_reader_reaches_the_caller_by_its_code_and_holds_no_line() {
        let (index, _) = world();
        for code in [
            ErrorCode::SourceTooLarge,
            ErrorCode::UnexpectedInternalError,
        ] {
            let failing = Failing(code);
            let reads = CodeReads {
                index: &index,
                roots: &Roots,
                at: &failing,
                states: &[],
            };
            let error = code_diff(&reads, &project(true), &scope(), &pay()).unwrap_err();
            assert_eq!(codeskimr_codes::Coded::code(&error), code);
            let said = format!("{error} {error:?}");
            assert!(!said.contains(CANARY), "{said}");
        }
    }

    #[test]
    fn a_very_long_line_is_cut_at_a_character_and_the_side_says_so() {
        let (index, mut commits) = world();
        // Each "é" is two bytes, so the limit falls inside one when the cut is naive.
        let long = "é".repeat(2_000);
        commits.0.insert(
            ("c2".repeat(20), "a.ts".to_owned()),
            vec!["open".to_owned(), long, "close".to_owned()],
        );
        let CodeAnswer::Diff(shown) = run(&index, &commits, true) else {
            panic!("a diff was expected");
        };
        let new = shown.new.unwrap();
        assert!(new.truncated);
        assert!(new.lines[1].len() <= 1_000);
        assert!(new.lines[1].chars().all(|each| each == 'é'));
        assert!(!shown.old.unwrap().truncated);
    }

    #[test]
    fn a_new_symbol_has_no_old_side_and_every_line_is_added() {
        let (mut index, commits) = world();
        index.symbols.remove(&BASE);
        let CodeAnswer::Diff(shown) = run(&index, &commits, true) else {
            panic!("a diff was expected");
        };
        assert!(shown.old.is_none());
        assert!(shown.diff.rows.iter().all(|row| row.kind == RowKind::Added));
    }

    #[test]
    fn what_cannot_be_read_again_says_why() {
        let (mut index, commits) = world();
        assert!(matches!(
            run(&index, &commits, false),
            CodeAnswer::Unavailable(Unavailable::NotGit)
        ));
        index.commits.remove(&BASE);
        assert!(matches!(
            run(&index, &commits, true),
            CodeAnswer::Unavailable(Unavailable::NoCommit)
        ));
        let (mut index, commits) = world();
        index.symbols.clear();
        assert!(matches!(
            run(&index, &commits, true),
            CodeAnswer::Unavailable(Unavailable::NoCode)
        ));
    }
}
