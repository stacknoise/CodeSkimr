//! Mapping a pasted stack trace onto a snapshot (ADR 0311), over a fake index.

#[cfg(test)]
mod tests {
    use std::time::Duration;

    use codeskimr_application::error::CodedError;
    use codeskimr_application::ports::{
        CodeIndex, CodeSpan, FileHit, SearchHit, SymbolDetail, SymbolKey, TypeFocus,
    };
    use codeskimr_application::stack_trace::{TRACE_BUDGET, map_stack_trace};
    use codeskimr_application::stack_trace_report::trace_report;
    use codeskimr_codes::{Coded, ErrorCode};
    use codeskimr_domain::{
        CallForm, FileId, FrameStatus, LayerEdge, MappedTrace, MatchBasis, NamespaceGraph,
        Position, ProjectId, QualifiedName, RelativePath, Snapshot, SnapshotId, Span,
        StackLanguage, Symbol, SymbolId, SymbolKind, SymbolName, SymbolOrigin,
    };

    const SNAPSHOT: SnapshotId = SnapshotId::new(1);

    /// A file of the fake scan with its symbols.
    struct File {
        path: &'static str,
        symbols: Vec<Symbol>,
    }

    struct Index {
        files: Vec<File>,
    }

    #[allow(clippy::too_many_arguments)]
    fn symbol(
        id: u64,
        kind: SymbolKind,
        qualified: &str,
        first: u32,
        last: u32,
        signature: Option<&str>,
    ) -> Symbol {
        let at = |line| Position { line, column: 0 };
        let name = qualified.rsplit('.').next().unwrap_or(qualified);
        Symbol {
            is_test: false,
            is_entry: false,
            min_arguments: None,
            max_arguments: None,
            form: CallForm::Member,
            return_type: None,
            type_parameters: None,
            id: SymbolId::new(id),
            file: FileId::new(1),
            kind,
            name: SymbolName::new(name).unwrap(),
            qualified_name: QualifiedName::new(qualified).unwrap(),
            parent: None,
            visibility: None,
            is_static: false,
            span: Span::new(at(first), at(last)).unwrap(),
            signature: signature.map(str::to_owned),
            doc: None,
            origin: SymbolOrigin::Syntax,
        }
    }

    impl CodeIndex for Index {
        fn latest_snapshot(&self, _project: ProjectId) -> Result<Option<Snapshot>, CodedError> {
            Ok(None)
        }

        fn search(
            &self,
            _snapshot: SnapshotId,
            _query: &str,
            _limit: u32,
        ) -> Result<Vec<SearchHit>, CodedError> {
            Ok(vec![])
        }

        fn symbol(
            &self,
            _snapshot: SnapshotId,
            _key: &SymbolKey,
        ) -> Result<Option<SymbolDetail>, CodedError> {
            Ok(None)
        }

        fn search_files(
            &self,
            _snapshot: SnapshotId,
            _query: &str,
            _limit: u32,
        ) -> Result<Vec<FileHit>, CodedError> {
            Ok(vec![])
        }

        fn code_spans(
            &self,
            _snapshot: SnapshotId,
            _path: &RelativePath,
            _lines: (u32, u32),
        ) -> Result<Vec<CodeSpan>, CodedError> {
            Ok(vec![])
        }

        fn type_focus(
            &self,
            _snapshot: SnapshotId,
            _symbol: SymbolId,
        ) -> Result<Option<TypeFocus>, CodedError> {
            Ok(None)
        }

        fn layer_edges(&self, _snapshot: SnapshotId) -> Result<Vec<LayerEdge>, CodedError> {
            Ok(vec![])
        }

        fn namespace_graph(&self, _snapshot: SnapshotId) -> Result<NamespaceGraph, CodedError> {
            Err(CodedError::new(ErrorCode::UnexpectedInternalError))
        }

        fn file_symbols(
            &self,
            _: SnapshotId,
            path: &RelativePath,
        ) -> Result<Vec<Symbol>, CodedError> {
            Ok(self
                .files
                .iter()
                .find(|file| file.path == path.as_str())
                .map(|file| file.symbols.clone())
                .unwrap_or_default())
        }

        fn symbols_named(
            &self,
            _: SnapshotId,
            name: &QualifiedName,
            _: u32,
        ) -> Result<Vec<(Symbol, RelativePath)>, CodedError> {
            Ok(self
                .files
                .iter()
                .flat_map(|file| file.symbols.iter().map(move |symbol| (symbol, file.path)))
                .filter(|(symbol, _)| symbol.qualified_name == *name)
                .map(|(symbol, path)| (symbol.clone(), RelativePath::new(path).unwrap()))
                .collect())
        }

        fn files_ending_with(
            &self,
            _: SnapshotId,
            tail: &str,
            ignore_case: bool,
            limit: u32,
        ) -> Result<Vec<RelativePath>, CodedError> {
            let wanted = if ignore_case {
                tail.to_lowercase()
            } else {
                tail.to_owned()
            };
            Ok(self
                .files
                .iter()
                .filter(|file| {
                    let path = if ignore_case {
                        file.path.to_lowercase()
                    } else {
                        file.path.to_owned()
                    };
                    path.ends_with(&wanted)
                })
                .take(limit as usize)
                .map(|file| RelativePath::new(file.path).unwrap())
                .collect())
        }
    }

    fn shop() -> Index {
        Index {
            files: vec![File {
                path: "src/Shop/OrderService.cs",
                symbols: vec![
                    symbol(1, SymbolKind::Class, "Shop.OrderService", 4, 60, None),
                    symbol(
                        2,
                        SymbolKind::Method,
                        "Shop.OrderService.Pay",
                        10,
                        20,
                        Some("void Pay(int amount)"),
                    ),
                    symbol(
                        3,
                        SymbolKind::Method,
                        "Shop.OrderService.Pay",
                        22,
                        30,
                        Some("void Pay(string code, int amount)"),
                    ),
                    symbol(
                        4,
                        SymbolKind::Method,
                        "Shop.OrderService.Find",
                        32,
                        40,
                        Some("Order Find(string sku)"),
                    ),
                ],
            }],
        }
    }

    fn map(index: &Index, text: &str) -> MappedTrace {
        map_stack_trace(
            index,
            SNAPSHOT,
            text,
            Some(StackLanguage::CSharp),
            TRACE_BUDGET,
        )
        .unwrap()
    }

    #[test]
    fn a_frame_with_file_and_line_is_sure_and_found_by_the_line() {
        let trace = map(
            &shop(),
            "   at Shop.OrderService.Find(String sku) in C:\\build\\src\\Shop\\OrderService.cs:line 35",
        );
        let frame = &trace.frames[0];
        assert_eq!(frame.status, FrameStatus::Sure);
        assert_eq!(frame.basis, Some(MatchBasis::Line));
        assert!(frame.line_in_symbol);
        assert_eq!(
            frame.symbol.as_ref().unwrap().name.as_str(),
            "Shop.OrderService.Find"
        );
    }

    #[test]
    fn the_line_tells_overloads_apart() {
        let trace = map(
            &shop(),
            "   at Shop.OrderService.Pay(String code, Int32 amount) in /b/Shop/OrderService.cs:line 25",
        );
        let frame = &trace.frames[0];
        assert_eq!(frame.status, FrameStatus::Sure);
        assert_eq!(frame.symbol.as_ref().unwrap().id, SymbolId::new(3));
    }

    #[test]
    fn a_file_that_differs_only_in_case_counts_when_it_is_the_only_one() {
        let trace = map(
            &shop(),
            "   at Shop.OrderService.Find(String sku) in c:\\b\\SHOP\\orderservice.cs:line 35",
        );
        assert_eq!(trace.frames[0].status, FrameStatus::Sure);
    }

    #[test]
    fn a_path_tail_that_cuts_a_name_in_two_does_not_match() {
        let trace = map(
            &shop(),
            "   at Shop.OrderService.Find(String sku) in /b/MyOrderService.cs:line 35",
        );
        assert_ne!(trace.frames[0].basis, Some(MatchBasis::Line));
    }

    #[test]
    fn a_changed_file_gives_a_probable_match_by_the_name() {
        let trace = map(
            &shop(),
            "   at Shop.OrderService.Find(String sku) in /b/Shop/OrderService.cs:line 12",
        );
        let frame = &trace.frames[0];
        assert_eq!(frame.status, FrameStatus::Probable);
        assert!(!frame.line_in_symbol);
        assert_eq!(
            frame.symbol.as_ref().unwrap().name.as_str(),
            "Shop.OrderService.Find"
        );
    }

    #[test]
    fn a_frame_without_location_is_found_by_its_unique_name() {
        let trace = map(&shop(), "   at Shop.OrderService.Find(String sku)");
        let frame = &trace.frames[0];
        assert_eq!(frame.status, FrameStatus::Sure);
        assert_eq!(frame.basis, Some(MatchBasis::Name));
    }

    #[test]
    fn overloads_are_narrowed_by_the_number_and_the_types_of_the_parameters() {
        let one = map(&shop(), "   at Shop.OrderService.Pay(Int32 amount)");
        assert_eq!(one.frames[0].symbol.as_ref().unwrap().id, SymbolId::new(2));
        let two = map(
            &shop(),
            "   at Shop.OrderService.Pay(String code, Int32 amount)",
        );
        assert_eq!(two.frames[0].symbol.as_ref().unwrap().id, SymbolId::new(3));
    }

    #[test]
    fn overloads_the_trace_cannot_tell_apart_are_a_choice() {
        let mut index = shop();
        index.files[0].symbols.push(symbol(
            5,
            SymbolKind::Method,
            "Shop.OrderService.Pay",
            42,
            50,
            Some("void Pay(long amount)"),
        ));
        let trace = map(&index, "   at Shop.OrderService.Pay(Object amount)");
        let frame = &trace.frames[0];
        assert_eq!(frame.status, FrameStatus::Choice);
        assert!(frame.symbol.is_none());
        assert_eq!(frame.candidates.len(), 2);
    }

    #[test]
    fn a_frame_of_the_framework_is_outside_and_an_unknown_name_is_not_found() {
        let trace = map(
            &shop(),
            "   at System.Linq.Enumerable.First[TSource](IEnumerable`1 source)\n   at Shop.OrderService.Missing(Int32 x)",
        );
        assert_eq!(trace.frames[0].status, FrameStatus::Outside);
        assert_eq!(trace.frames[1].status, FrameStatus::NotFound);
    }

    #[test]
    fn a_bridge_method_with_the_line_of_its_class_is_probable() {
        let index = Index {
            files: vec![File {
                path: "src/shop/Cart.java",
                symbols: vec![
                    symbol(1, SymbolKind::Class, "shop.Cart", 3, 30, None),
                    symbol(
                        2,
                        SymbolKind::Method,
                        "shop.Cart.compareTo",
                        10,
                        14,
                        Some("int compareTo(Cart other)"),
                    ),
                ],
            }],
        };
        let text = "java.lang.IllegalStateException: boom\n\tat shop.Cart.compareTo(Cart.java:5)";
        let trace = map_stack_trace(
            &index,
            SNAPSHOT,
            text,
            Some(StackLanguage::Java),
            TRACE_BUDGET,
        )
        .unwrap();
        let frame = &trace.frames[0];
        assert_eq!(frame.status, FrameStatus::Probable);
        assert_eq!(frame.basis, Some(MatchBasis::Bridge));
    }

    #[test]
    fn text_that_is_no_trace_and_text_without_frames_fail_with_their_codes() {
        let code = |text: &str, language| {
            map_stack_trace(&shop(), SNAPSHOT, text, language, TRACE_BUDGET)
                .err()
                .map(|error| error.code())
        };
        assert_eq!(
            code("hello world", None),
            Some(ErrorCode::StackTraceLanguageUnknown)
        );
        assert_eq!(
            code("System.Exception: boom", Some(StackLanguage::CSharp)),
            Some(ErrorCode::StackTraceWithoutFrames)
        );
    }

    #[test]
    fn an_used_up_budget_fails_with_its_code() {
        let result = map_stack_trace(
            &shop(),
            SNAPSHOT,
            "   at Shop.OrderService.Find(String sku)",
            Some(StackLanguage::CSharp),
            Duration::ZERO,
        );
        assert_eq!(
            result.err().map(|error| error.code()),
            Some(ErrorCode::StackTraceBudgetExceeded)
        );
    }

    #[test]
    fn the_debug_output_of_a_result_holds_nothing_of_the_pasted_text() {
        let text =
            "   at Marker.Owner.MarkerMember(MarkerType marker) in /marker/Path/Marker.cs:line 3";
        let trace = map(&shop(), text);
        let printed = format!("{trace:?}");
        assert!(!printed.to_lowercase().contains("marker"));
    }

    #[test]
    fn the_debug_output_of_a_report_holds_no_name_of_the_pasted_text() {
        let text =
            "   at Marker.Owner.MarkerMember(MarkerType marker) in /marker/Path/Marker.cs:line 3";
        let report =
            codeskimr_application::stack_trace_report::report_of(SNAPSHOT, &map(&shop(), text));
        assert_eq!(report.frames[0].name, "Marker.Owner.MarkerMember");
        assert!(!format!("{report:?}").to_lowercase().contains("marker"));
    }

    #[test]
    fn a_tail_that_many_files_end_with_is_ambiguous_and_leaves_the_name_to_decide() {
        let paths: Vec<&'static str> = (0..60)
            .map(|number| &*Box::leak(format!("part{number}/OrderService.cs").into_boxed_str()))
            .collect();
        let index = Index {
            files: paths
                .into_iter()
                .map(|path| File {
                    path,
                    symbols: vec![symbol(1, SymbolKind::Method, "Shop.Other.Run", 1, 9, None)],
                })
                .collect(),
        };
        let trace = map(
            &index,
            "   at Shop.OrderService.Find(String sku) in OrderService.cs:line 3",
        );
        assert_eq!(trace.frames[0].status, FrameStatus::NotFound);
    }

    #[test]
    fn the_report_names_status_basis_lines_and_symbol_of_each_frame() {
        let report = trace_report(
            &shop(),
            SNAPSHOT,
            "   at Shop.OrderService.Find(String sku) in /b/Shop/OrderService.cs:line 35",
            Some(StackLanguage::CSharp),
            TRACE_BUDGET,
        )
        .unwrap();
        assert_eq!(report.language, "csharp");
        let frame = &report.frames[0];
        assert_eq!(
            (frame.status.as_str(), frame.basis.as_deref()),
            ("sure", Some("line"))
        );
        let symbol = frame.symbol.as_ref().unwrap();
        assert_eq!((symbol.first_line, symbol.last_line), (33, 41));
        assert_eq!(symbol.path, "src/Shop/OrderService.cs");
    }
}
