//! The HTML export through the same path the server takes.

use std::num::NonZeroU32;

use codeskimr_storage::SqliteStore;
use serde_json::{Value, json};

use std::fs;

use codeskimr_codes::{Coded, ErrorCode};

use super::tests::Fixture;
use crate::principal;
use codeskimr_screens::export_page::{Embedded, page_from};

pub(super) const PAGE: &str = "<html><script id=\"codeskimr-data\" type=\"application/json\">__CODESKIMR_EXPORT_DATA__</script></html>";
const DATA_START: &str = "type=\"application/json\">";
const DATA_END: &str = "</script>";

impl Fixture {
    /// The data block of the page, read back as JSON.
    pub(super) fn data(&self, project: u64) -> Value {
        let out = self
            .call("export.html", json!({ "project": project }))
            .unwrap();
        let html = out["html"].as_str().unwrap();
        let start = html.find(DATA_START).unwrap() + DATA_START.len();
        let length = html[start..].find(DATA_END).unwrap();
        serde_json::from_str(&html[start..start + length]).unwrap()
    }
}

#[test]
fn the_export_is_offered_on_every_surface_that_lists_commands() {
    let fixture = Fixture::installed(Some(PAGE));
    let listed = fixture.api.list(&principal::resolve());
    let info = listed.iter().find(|c| c.id == "export.html").unwrap();
    assert!(info.read_only);
}

#[test]
fn the_page_holds_the_symbols_and_the_usages_of_the_scan() {
    let fixture = Fixture::installed(Some(PAGE));
    let project = fixture.scanned();
    let data = fixture.data(project);
    assert_eq!(data["format"], 1);
    // The first scan of a project is scan 1, not the raw id with the project number in it (#747).
    assert_eq!(data["scan_number"], 1);
    assert_eq!(data["project"]["name"], "app");
    let symbols = data["symbols"].as_object().unwrap();
    let names: Vec<_> = symbols
        .values()
        .map(|s| s["name"].as_str().unwrap())
        .collect();
    assert!(
        names.contains(&"Calculator") && names.contains(&"Add"),
        "{names:?}"
    );
    assert!(data["explanations"].as_object().unwrap().is_empty());
    let usages = data["usages"].as_object().unwrap();
    assert_eq!(usages.len(), symbols.len());
    let some = usages.values().next().unwrap();
    assert_eq!(some["answer"]["level2"], "unavailable");
    assert!(some["summary_without_tests"]["unchecked"].is_number());
}

#[test]
fn the_page_holds_no_source_text() {
    let fixture = Fixture::installed(Some(PAGE));
    let project = fixture.scanned();
    let out = fixture
        .call("export.html", json!({ "project": project }))
        .unwrap();
    let html = out["html"].as_str().unwrap();
    assert!(!html.contains("return a + b"));
    assert!(!html.contains(&fixture.root.path().to_string_lossy().into_owned()));
    assert_eq!(out["symbols"], 2);
}

#[test]
fn without_the_built_page_the_export_fails_with_its_code() {
    let fixture = Fixture::installed(None);
    let project = fixture.scanned();
    let result = fixture.call("export.html", json!({ "project": project }));
    assert_eq!(result, Err("EXP-201"));
}

#[test]
fn a_project_that_was_not_scanned_or_not_registered_is_refused() {
    let fixture = Fixture::installed(Some(PAGE));
    fixture.registered(1);
    assert_eq!(
        fixture.call("export.html", json!({ "project": 1 })),
        Err("MCP-203")
    );
    assert_eq!(
        fixture.call("export.html", json!({ "project": 99 })),
        Err("PRJ-201")
    );
}

const PAGE_NAME: &str = "export/export.html";
const PAGE_TEXT: &str = "<html>__CODESKIMR_EXPORT_DATA__</html>";
const EMBEDDED: Embedded = &[("index.html", b"x"), (PAGE_NAME, PAGE_TEXT.as_bytes())];

#[test]
fn without_a_ui_folder_the_page_comes_from_the_program() {
    assert_eq!(page_from(None, EMBEDDED).unwrap(), PAGE_TEXT);
    let error = page_from(None, &[("index.html", b"x")]).unwrap_err();
    assert_eq!(error.code(), ErrorCode::ExportBundleMissing);
}

#[test]
fn an_existing_ui_folder_wins_over_the_program() {
    let dir = tempfile::tempdir().unwrap();
    let folder = dir.path().join("export");
    fs::create_dir_all(&folder).unwrap();
    fs::write(folder.join("export.html"), "from the folder").unwrap();
    assert_eq!(
        page_from(Some(dir.path()), EMBEDDED).unwrap(),
        "from the folder"
    );
    let empty = tempfile::tempdir().unwrap();
    assert!(page_from(Some(empty.path()), EMBEDDED).is_err());
}

#[test]
fn the_hits_name_their_places_by_id_and_the_walk_is_direct_only() {
    let fixture = Fixture::installed(Some(PAGE));
    let caller = "namespace Demo;\n\npublic class Use\n{\n    public int Run(Calculator c) { return c.Add(1, 2); }\n}\n";
    std::fs::write(fixture.root.path().join("app/Use.cs"), caller).unwrap();
    let project = fixture.scanned();
    let data = fixture.data(project);
    let places = data["places"].as_object().unwrap();
    let hits: Vec<_> = data["usages"]
        .as_object()
        .unwrap()
        .values()
        .flat_map(|u| ["incoming", "outgoing"].map(|way| u["answer"][way]["hits"].clone()))
        .filter_map(|hits| hits.as_array().cloned())
        .flatten()
        .collect();
    assert!(!hits.is_empty(), "the scan has references");
    for hit in &hits {
        assert_eq!(hit["depth"], 1);
        for end in ["from", "to"] {
            let id = hit[end].as_u64().expect("a place is named by its id");
            assert!(places.contains_key(&id.to_string()));
        }
    }
}

const CALLER: &str = "namespace Demo;\n\npublic class Use\n{\n    public int Run(Calculator c) { return c.Add(1, 2); }\n}\n";

#[test]
fn the_count_without_tests_is_the_one_of_the_full_usages_answer() {
    let fixture = Fixture::installed(Some(PAGE));
    std::fs::write(fixture.root.path().join("app/Use.cs"), CALLER).unwrap();
    let project = fixture.scanned();
    let data = fixture.data(project);
    let usages = data["usages"].as_object().unwrap();
    assert!(!usages.is_empty());
    for (id, entry) in usages {
        let symbol: u64 = id.parse().unwrap();
        let full = fixture
            .call(
                "usages.query",
                json!({ "project": project, "symbol": symbol, "way": "both", "depth": 1, "include_tests": false }),
            )
            .unwrap();
        assert_eq!(
            entry["summary_without_tests"], full["summary"],
            "symbol {id}"
        );
    }
}

#[test]
fn a_project_with_more_references_than_the_limit_is_refused() {
    let fixture = Fixture::installed_with(Some(PAGE), Some("[export]\nmax_references = 1\n"));
    std::fs::write(fixture.root.path().join("app/Use.cs"), CALLER).unwrap();
    let project = fixture.scanned();
    assert_eq!(
        fixture.call("export.html", json!({ "project": project })),
        Err("EXP-502")
    );
}

#[test]
fn a_second_export_of_the_same_project_is_refused_until_the_first_ends() {
    let fixture = Fixture::installed(Some(PAGE));
    let store = std::sync::Arc::new(
        SqliteStore::open(&fixture.locations.database(), NonZeroU32::MIN).unwrap(),
    );
    let config = crate::config_files::load(
        &fixture.locations,
        &codeskimr_cli::GlobalOptions::default(),
        None,
    )
    .unwrap();
    let export = super::export_command(&store, &config, &fixture.locations);
    let first = export.begin(1).unwrap();
    assert_eq!(
        export.begin(1).err().unwrap().code(),
        ErrorCode::ExportRunning
    );
    assert!(export.begin(2).is_ok(), "another project is not held up");
    drop(first);
    assert!(export.begin(1).is_ok());
}

/// The explanation texts of the export when several symbols share one name (#1811).
mod explanations {

    use std::cell::RefCell;
    use std::sync::Arc;

    use codeskimr_application::error::CodedError;
    use codeskimr_application::ports::{
        AiAnswer, AiOutput, AnswerHit, AnswerLanguage, AnswerQuery, AnswerToKeep, DetailLevel,
        ExplainAnswerStore, KeptAnswers, KeptExplanation,
    };
    use codeskimr_codes::ErrorCode;
    use codeskimr_domain::{Principal, ProjectId};
    use codeskimr_screens::explain_search::{AnswerTarget, SymbolFreshness, SymbolNow};
    use codeskimr_screens::export_explanations::ExplanationParts;

    use crate::principal;

    const NAME: &str = "Shop.Calculator.Add";
    const DIGEST: &str = "digest-of-the-text";

    struct Kept(Vec<KeptExplanation>);

    impl ExplainAnswerStore for Kept {
        fn kept_answer(&self, _: ProjectId, _: &str) -> Result<Option<AiAnswer>, CodedError> {
            Ok(None)
        }
        fn keep_answer(&self, _: &AnswerToKeep<'_>) -> Result<(), CodedError> {
            Ok(())
        }
        fn search_answers(&self, _: &AnswerQuery<'_>) -> Result<Vec<AnswerHit>, CodedError> {
            Ok(Vec::new())
        }
        fn kept_explanations(&self, _: ProjectId) -> Result<Vec<KeptExplanation>, CodedError> {
            Ok(self.0.clone())
        }
        fn count_answers(&self, _: ProjectId) -> Result<u32, CodedError> {
            Ok(0)
        }
        fn forget_answers(&self, _: ProjectId) -> Result<(), CodedError> {
            Ok(())
        }
        fn count_all_answers(&self) -> Result<KeptAnswers, CodedError> {
            Ok(KeptAnswers::default())
        }
        fn forget_all_answers(&self) -> Result<u32, CodedError> {
            Ok(0)
        }
    }

    /// The name resolves to the one symbol `id`, whatever overload the answer was asked for.
    struct Resolves {
        id: u64,
    }

    impl SymbolFreshness for Resolves {
        fn now(&self, _: Principal, _: ProjectId, _: &str, _: AiOutput) -> Option<SymbolNow> {
            Some(SymbolNow {
                digest: Some(DIGEST.to_owned()),
                target: AnswerTarget {
                    id: self.id,
                    parent: None,
                    kind: "method",
                },
            })
        }
    }

    fn kept(text: &str) -> KeptExplanation {
        KeptExplanation {
            qualified_name: NAME.to_owned(),
            path: "src/calculator.cs".to_owned(),
            level: DetailLevel::Simple,
            language: AnswerLanguage::En,
            text_digest: DIGEST.to_owned(),
            text: text.to_owned(),
        }
    }

    /// What the export collects when the name of the page belongs to symbol 7 and the name resolves
    /// to `resolved`; also the progress that was reported.
    fn collected(resolved: u64) -> (usize, Vec<(usize, usize)>) {
        let parts = ExplanationParts {
            answers: Arc::new(Kept(vec![kept("first"), kept("second")])),
            fresh: Arc::new(Resolves { id: resolved }),
        };
        let names = [(NAME, 7_u64)];
        let steps = RefCell::new(Vec::new());
        let found = parts
            .collect(
                (principal::resolve(), ProjectId::new(1)),
                names,
                &|done, total| {
                    steps.borrow_mut().push((done, total));
                    Ok(())
                },
            )
            .unwrap();
        (found.get(&7).map_or(0, Vec::len), steps.into_inner())
    }

    #[test]
    fn an_answer_goes_to_the_symbol_that_the_name_resolves_to() {
        assert_eq!(collected(7).0, 2);
    }

    #[test]
    fn an_answer_of_another_overload_is_left_out_not_given_to_the_wrong_symbol() {
        assert_eq!(collected(8).0, 0);
    }

    #[test]
    fn every_checked_answer_is_reported_as_progress() {
        assert_eq!(collected(7).1, [(0, 2), (1, 2)]);
    }

    #[test]
    fn a_stop_from_the_progress_ends_the_collection() {
        let parts = ExplanationParts {
            answers: Arc::new(Kept(vec![kept("first")])),
            fresh: Arc::new(Resolves { id: 7 }),
        };
        let names = [(NAME, 7_u64)];
        let result = parts.collect((principal::resolve(), ProjectId::new(1)), names, &|_, _| {
            Err(CodedError::new(ErrorCode::JobCancelled))
        });
        assert!(result.is_err());
    }
}
