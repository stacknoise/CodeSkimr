//! The lines of the scan summary, including what level 2 did per language.

#[cfg(test)]
mod cases {
    use codeskimr_application::tools::{ToolView, ToolsView};
    use codeskimr_cli::{
        LeftOutLine, LeftOutView, Level2Line, Level2Reason, ScanSummary, StageLine, WarningLine,
        scan_finished, scan_json,
    };
    use codeskimr_i18n::Messages;

    fn summary(level2: Vec<Level2Line>) -> ScanSummary {
        ScanSummary {
            project: "demo".to_owned(),
            snapshot: 3,
            files: 10,
            symbols: 20,
            references: 30,
            seconds: 1.5,
            cpu_seconds: 4.25,
            pack_load_seconds: 0.5,
            stages: Vec::new(),
            level2,
            warnings: Vec::new(),
            left_out: LeftOutView::default(),
            tools: ToolsView::unchecked(),
        }
    }

    fn line(language: &str, stale: u64, reason: Option<Level2Reason>) -> Level2Line {
        Level2Line {
            language: language.to_owned(),
            files: 4,
            stale,
            outside_scan: 0,
            failed_workspaces: 0,
            build_folders: Vec::new(),
            reason,
        }
    }

    fn text(language: &str, level2: Vec<Level2Line>) -> Vec<String> {
        let messages = Messages::load().unwrap();
        let text = scan_finished(&messages, language, &summary(level2)).unwrap();
        text.lines().skip(2).map(str::to_owned).collect()
    }

    fn contains(lines: &[String], parts: &[&str]) -> bool {
        lines
            .iter()
            .any(|line| parts.iter().all(|part| line.contains(part)))
    }

    #[test]
    fn the_summary_names_the_scan_inside_the_project_not_the_raw_id() {
        // A snapshot id carries the project number above the counter (ADR 0095, #747).
        let mut raw = summary(Vec::new());
        raw.snapshot = (2 << 33) + 1;
        let messages = Messages::load().unwrap();
        let en = scan_finished(&messages, "en", &raw).unwrap();
        let de = scan_finished(&messages, "de", &raw).unwrap();
        assert!(en.contains("snapshot 1."), "{en}");
        assert!(de.contains("Snapshot 1."), "{de}");
    }

    #[test]
    fn a_language_with_too_little_material_is_skipped_with_a_hint_in_both_languages() {
        let little = vec![line("python", 0, Some(Level2Reason::TooLittleMaterial))];
        assert!(contains(
            &text("en", little.clone()),
            &["python", "skipped", "too few uses", "RES-305"]
        ));
        assert!(contains(
            &text("de", little),
            &[
                "python",
                "übersprungen",
                "zu wenige Verwendungen",
                "RES-305"
            ]
        ));
        assert_eq!(
            Level2Reason::TooLittleMaterial.code(),
            "too_little_material"
        );
    }

    #[test]
    fn without_level_two_the_summary_stays_two_lines() {
        assert_eq!(text("en", Vec::new()), Vec::<String>::new());
    }

    #[test]
    fn every_language_gets_a_line_in_both_languages() {
        let all = vec![
            line("csharp", 0, None),
            line("rust", 2, None),
            line("go", 0, Some(Level2Reason::NotConfirmed)),
            line("java", 0, Some(Level2Reason::Failed("RES-502".to_owned()))),
            line("python", 0, Some(Level2Reason::NoProjectFile)),
        ];
        let en = text("en", all.clone());
        assert!(contains(&en, &["Level 2", "csharp", "checked", "4 files"]));
        assert!(contains(&en, &["rust", "2 changed"]));
        assert!(contains(&en, &["go", "skipped", "confirmed"]));
        assert!(contains(&en, &["java", "skipped", "RES-502", "time"]));
        assert!(contains(&en, &["python", "skipped", "project file"]));
        let de = text("de", all);
        assert!(contains(
            &de,
            &["Stufe 2", "csharp", "geprüft", "4 Dateien"]
        ));
        assert!(contains(&de, &["go", "übersprungen", "bestätigt"]));
        assert!(contains(&de, &["java", "RES-502", "Zeitlimit"]));
        assert!(contains(&de, &["python", "übersprungen", "Projektdatei"]));
    }

    fn with_stage_times() -> ScanSummary {
        let stage = |stage: &str, seconds: f64| StageLine {
            stage: stage.to_owned(),
            seconds,
        };
        ScanSummary {
            stages: vec![stage("discover", 15.254_321), stage("resolve", 120.0)],
            ..summary(Vec::new())
        }
    }

    #[test]
    fn the_time_of_each_stage_is_a_line_in_both_languages_and_in_json() {
        let messages = Messages::load().unwrap();
        let en = scan_finished(&messages, "en", &with_stage_times()).unwrap();
        assert!(
            en.contains("Steps: Find files 15.25 s, Resolve dependencies 120 s."),
            "{en}"
        );
        let de = scan_finished(&messages, "de", &with_stage_times()).unwrap();
        assert!(
            de.contains("Schritte: Dateien finden 15.25 s, Abhängigkeiten auflösen 120 s."),
            "{de}"
        );
        let json = scan_json(&with_stage_times(), (&messages, "en")).unwrap();
        assert!(
            json.contains(r#""stages":[{"seconds":15.25,"stage":"discover"},{"seconds":120.0,"stage":"resolve"}]"#),
            "{json}"
        );
    }

    #[test]
    fn json_carries_the_reason_as_code_params_and_text() {
        let messages = Messages::load().unwrap();
        let skipped = line("go", 0, Some(Level2Reason::NotConfirmed));
        let reason_in = |language: &str, line: &Level2Line| -> serde_json::Value {
            let json = scan_json(&summary(vec![line.clone()]), (&messages, language)).unwrap();
            let value: serde_json::Value = serde_json::from_str(&json).unwrap();
            value["level2"][0]["reason"].clone()
        };
        let english = reason_in("en", &skipped);
        let german = reason_in("de", &skipped);
        assert_eq!(english["code"], "not_confirmed");
        assert_eq!(english["params"], serde_json::json!({}));
        assert_ne!(english["text"].as_str().unwrap(), "");
        assert!(
            skipped
                .render(&messages, "en")
                .unwrap()
                .contains(english["text"].as_str().unwrap())
        );
        assert!(
            skipped
                .render(&messages, "de")
                .unwrap()
                .contains(german["text"].as_str().unwrap())
        );
        assert_ne!(english["text"], german["text"]);
        let failed = line("go", 0, Some(Level2Reason::Failed("IDX-501".to_owned())));
        let reason = reason_in("de", &failed);
        assert_eq!(reason["code"], "failed");
        assert_eq!(reason["params"], serde_json::json!({ "code": "IDX-501" }));
        assert!(
            failed
                .render(&messages, "de")
                .unwrap()
                .contains(reason["text"].as_str().unwrap())
        );
    }

    #[test]
    fn failed_workspaces_get_their_own_line_in_both_languages() {
        let failed = Level2Line {
            failed_workspaces: 2,
            build_folders: Vec::new(),
            ..line("rust", 0, None)
        };
        let en = text("en", vec![failed.clone()]);
        assert!(contains(
            &en,
            &["Level 2", "rust", "2 workspaces did not run through"]
        ));
        let de = text("de", vec![failed.clone()]);
        assert!(contains(&de, &["Stufe 2", "rust", "2 Workspaces"]));
        assert_eq!(text("en", vec![line("rust", 0, None)]).len(), 1);
        let one = Level2Line {
            failed_workspaces: 1,
            build_folders: Vec::new(),
            ..line("rust", 0, None)
        };
        assert!(contains(
            &text("en", vec![one.clone()]),
            &["1 workspace did not run through and stays"]
        ));
        assert!(contains(
            &text("de", vec![one]),
            &["1 Workspace ist nicht durchgelaufen"]
        ));
        let json = scan_json(&summary(vec![failed]), (&Messages::load().unwrap(), "en")).unwrap();
        assert!(json.contains("\"failed_workspaces\":2"), "{json}");
    }

    #[test]
    fn the_folders_the_build_tool_writes_into_are_named_in_both_languages() {
        let built = Level2Line {
            build_folders: vec!["obj".to_owned(), "bin".to_owned()],
            ..line("csharp", 0, None)
        };
        let en = text("en", vec![built.clone()]);
        assert!(contains(&en, &["build tool", "csharp", "obj, bin"]));
        let de = text("de", vec![built.clone()]);
        assert!(contains(&de, &["Build-Werkzeug", "csharp", "obj, bin"]));
        // A language without such folders gets no extra line.
        assert_eq!(text("en", vec![line("rust", 0, None)]).len(), 1);
        let json = scan_json(&summary(vec![built]), (&Messages::load().unwrap(), "en")).unwrap();
        assert!(
            json.contains("\"build_folders\":[\"obj\",\"bin\"]"),
            "{json}"
        );
    }

    #[test]
    fn uses_in_skipped_folders_get_their_own_line_in_both_languages() {
        let outside = Level2Line {
            outside_scan: 80,
            ..line("rust", 0, None)
        };
        let en = text("en", vec![outside.clone()]);
        assert!(contains(&en, &["Level 2", "rust", "checked"]));
        assert!(contains(&en, &["skips", "not counted", "80"]));
        let de = text("de", vec![outside.clone()]);
        assert!(contains(&de, &["Stufe 2", "rust", "überspringt", "80"]));
        // Nothing outside the scan: no extra line.
        assert_eq!(text("en", vec![line("rust", 0, None)]).len(), 1);
        let json = scan_json(&summary(vec![outside]), (&Messages::load().unwrap(), "en")).unwrap();
        assert!(json.contains("\"outside_scan\":80"), "{json}");
    }

    #[test]
    fn json_reports_the_cpu_time_next_to_the_wall_time() {
        let json = scan_json(&summary(Vec::new()), (&Messages::load().unwrap(), "en")).unwrap();
        assert!(json.contains("\"cpu_seconds\":4.25"), "{json}");
    }

    #[test]
    fn json_reports_the_pack_load_time_apart_from_the_scan_time() {
        let json = scan_json(&summary(Vec::new()), (&Messages::load().unwrap(), "en")).unwrap();
        assert!(json.contains("\"pack_load_seconds\":0.5"), "{json}");
    }

    fn warning_line(
        code: &str,
        count: u64,
        share_per_mille: Option<u32>,
        names: &[&str],
    ) -> WarningLine {
        WarningLine {
            code: code.to_owned(),
            count,
            share_per_mille,
            names: names.iter().map(|name| (*name).to_owned()).collect(),
        }
    }

    #[test]
    fn a_warning_is_one_line_with_its_count_in_both_languages() {
        let messages = Messages::load().unwrap();
        let mut with = summary(Vec::new());
        with.warnings = vec![
            warning_line("RES-301", 12, None, &[]),
            warning_line("PRS-101", 3, None, &[]),
        ];
        let en = scan_finished(&messages, "en", &with).unwrap();
        assert!(en.contains("RES-301: 12 places"), "{en}");
        assert!(
            en.contains("PRS-101: 3 files could not be analysed"),
            "{en}"
        );
        let de = scan_finished(&messages, "de", &with).unwrap();
        assert!(de.contains("RES-301: 12 Stellen"), "{de}");
        assert!(
            de.contains("PRS-101: 3 Dateien konnten nicht analysiert"),
            "{de}"
        );
        assert!(
            scan_json(&with, (&Messages::load().unwrap(), "en"))
                .unwrap()
                .contains("\"RES-301\"")
        );
    }

    #[test]
    fn the_ambiguity_warning_names_the_share_and_the_most_ambiguous_names() {
        let messages = Messages::load().unwrap();
        let mut with = summary(Vec::new());
        with.warnings = vec![warning_line("RES-301", 12, Some(37), &["Get", "Name"])];
        let en = scan_finished(&messages, "en", &with).unwrap();
        assert!(en.contains("3.7 % of all places"), "{en}");
        assert!(en.contains("Most often: Get, Name."), "{en}");
        let de = scan_finished(&messages, "de", &with).unwrap();
        assert!(de.contains("3,7 % aller Stellen"), "{de}");
        assert!(de.contains("Am häufigsten: Get, Name."), "{de}");
        // Without names the line still gives the share.
        with.warnings[0].names.clear();
        let nameless = scan_finished(&messages, "en", &with).unwrap();
        assert!(nameless.contains("3.7 % of all places"), "{nameless}");
        assert!(!nameless.contains("Most often"), "{nameless}");
        with.warnings[0].names = vec!["Get".to_owned(), "Name".to_owned()];
        let json: serde_json::Value =
            serde_json::from_str(&scan_json(&with, (&Messages::load().unwrap(), "en")).unwrap())
                .unwrap();
        assert_eq!(json["warnings"][0]["share_per_mille"], 37);
        assert_eq!(
            json["warnings"][0]["names"],
            serde_json::json!(["Get", "Name"])
        );
    }

    /// A summary with one file missing, one kept as the previous scan saw it, and three more.
    fn with_files_left_out() -> ScanSummary {
        let line = |path: &str, code: &str, kept| LeftOutLine {
            path: path.to_owned(),
            code: code.to_owned(),
            kept,
        };
        let mut with = summary(Vec::new());
        with.warnings = vec![WarningLine {
            code: "PRS-101".to_owned(),
            count: 1,
            share_per_mille: None,
            names: Vec::new(),
        }];
        with.left_out = LeftOutView {
            files: vec![
                line("src/alt.cs", "PRS-101", false),
                line("src/gross.cs", "PRS-501", true),
            ],
            more: 3,
        };
        with
    }

    #[test]
    fn the_files_left_out_are_named_and_the_others_counted_in_both_languages() {
        let messages = Messages::load().unwrap();
        let with = with_files_left_out();
        let en = scan_finished(&messages, "en", &with).unwrap();
        for part in [
            "PRS-101: one file could not be analysed",
            "  src/alt.cs (PRS-101): missing in the result",
            "  src/gross.cs (PRS-501): shown as the previous snapshot saw it",
            "  and 3 more files",
        ] {
            assert!(en.contains(part), "{part}: {en}");
        }
        let de = scan_finished(&messages, "de", &with).unwrap();
        for part in [
            "PRS-101: Eine Datei konnte nicht analysiert",
            "  src/alt.cs (PRS-101): fehlt im Ergebnis",
            "  src/gross.cs (PRS-501): Eintrag aus dem vorigen Snapshot bleibt",
            "  und 3 weitere Dateien",
        ] {
            assert!(de.contains(part), "{part}: {de}");
        }
        let json = scan_json(&with, (&Messages::load().unwrap(), "en")).unwrap();
        assert!(json.contains("\"path\":\"src/alt.cs\""), "{json}");
        assert!(json.contains("\"more\":3"), "{json}");
    }

    fn crashed(found: Option<&str>) -> ScanSummary {
        let mut with = summary(Vec::new());
        with.tools = ToolsView {
            checked_at: Some(1),
            languages: Vec::new(),
            tools: vec![ToolView {
                tool: "scip-dotnet".to_owned(),
                role: "indexer",
                state: "not_runnable",
                languages: vec!["csharp".to_owned()],
                found: found.map(str::to_owned),
                required: None,
                path: None,
                purpose_key: "tool-scip-dotnet-purpose".to_owned(),
                install_key: "tool-scip-dotnet-install".to_owned(),
            }],
        };
        with
    }

    #[test]
    fn a_tool_that_does_not_start_is_named_with_its_error_in_both_languages() {
        let messages = Messages::load().unwrap();
        let with = crashed(Some("SyntaxError: boom"));
        let en = scan_finished(&messages, "en", &with).unwrap();
        assert!(en.contains("does not start"), "{en}");
        assert!(en.contains("SyntaxError: boom"), "{en}");
        let de = scan_finished(&messages, "de", &with).unwrap();
        assert!(de.contains("startet aber nicht"), "{de}");
        assert!(de.contains("SyntaxError: boom"), "{de}");
    }

    #[test]
    fn a_tool_that_does_not_start_and_said_nothing_has_no_dangling_colon_or_placeholder() {
        let messages = Messages::load().unwrap();
        let en = scan_finished(&messages, "en", &crashed(None)).unwrap();
        assert!(en.contains("it printed no error"), "{en}");
        assert!(!en.contains("– ?"), "{en}");
    }
}
