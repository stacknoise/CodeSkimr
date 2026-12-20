//! The Markdown and the SARIF of `codeskimr check` (ADR 0159).

#[cfg(test)]
mod cases {
    use codeskimr_application::conventions::{
        CheckReport, Detail, Finding, Location, RuleSeverities,
    };
    use codeskimr_cli::{check_markdown, check_sarif};
    use codeskimr_codes::ErrorCode;
    use codeskimr_domain::{Position, QualifiedName, RelativePath, Span};
    use codeskimr_i18n::Messages;
    use serde_json::Value;

    fn location(path: &str, line: u32, name: &str) -> Location {
        let at = Position { line, column: 0 };
        Location {
            path: RelativePath::new(path).expect("path"),
            span: Span::new(at, at).expect("span"),
            symbol: QualifiedName::new(name).expect("name"),
        }
    }

    fn report(findings: Vec<Finding>, known: Vec<Finding>) -> CheckReport {
        CheckReport {
            files_checked: 4,
            findings,
            known,
            baseline_entries: 0,
            unchecked: Vec::new(),
            unmatched: Vec::new(),
            not_checked: Vec::new(),
            not_checked_languages: Vec::new(),
            severities: RuleSeverities::default(),
        }
    }

    fn too_long() -> Finding {
        Finding {
            code: ErrorCode::FunctionTooLong,
            location: location("src/a.rs", 9, "demo::Shop::total"),
            detail: Detail::TooLong {
                lines: 60,
                limit: 40,
            },
        }
    }

    fn literals() -> Finding {
        Finding {
            code: ErrorCode::LiteralFound,
            location: location("src/b.rs", 0, "demo::helper"),
            detail: Detail::Literals {
                count: 3,
                lines: vec![1, 1, 4],
            },
        }
    }

    fn with_warnings(mut report: CheckReport) -> CheckReport {
        report.severities = RuleSeverities::new(&["CHK-101".to_owned()], &["CHK-104".to_owned()]);
        report
    }

    #[test]
    fn a_severity_sets_the_sarif_level_and_marks_the_markdown_and_orders_it() {
        let messages = Messages::load().unwrap();
        let shown = with_warnings(report(vec![literals(), too_long()], Vec::new()));
        let sarif = check_sarif(&messages, "en", (&shown, "1.0.0")).unwrap();
        assert!(
            sarif.contains(r#""ruleId":"CHK-101","level":"warning""#),
            "{sarif}"
        );
        assert!(
            sarif.contains(r#""ruleId":"CHK-104","level":"note""#),
            "{sarif}"
        );
        let plain = check_sarif(
            &messages,
            "en",
            (&report(vec![too_long()], Vec::new()), "1.0.0"),
        );
        assert!(plain.unwrap().contains(r#""level":"error""#));
        let markdown = check_markdown(&messages, "en", (&shown, "demo")).unwrap();
        assert!(markdown.contains("- **warning** · `CHK-101`"), "{markdown}");
        assert!(markdown.contains("- **note** · `CHK-104`"), "{markdown}");
    }

    #[test]
    fn only_errors_fail_a_check_and_strict_counts_warnings() {
        let shown = with_warnings(report(vec![literals(), too_long()], Vec::new()));
        assert!(!shown.fails(false));
        assert!(shown.fails(true));
        let only_note = with_warnings(report(vec![too_long()], Vec::new()));
        assert!(!only_note.fails(true));
        assert!(report(vec![too_long()], Vec::new()).fails(false));
    }

    #[test]
    fn the_markdown_has_a_head_and_one_line_per_finding() {
        let messages = Messages::load().unwrap();
        let text = check_markdown(
            &messages,
            "en",
            (&report(vec![too_long(), literals()], Vec::new()), "demo"),
        )
        .unwrap();
        let lines: Vec<&str> = text.lines().collect();
        assert_eq!(lines[0], "Convention check of demo: 2 findings in 4 files");
        assert!(
            lines[1].starts_with("- `CHK-104` · `src/a.rs:10` · total · "),
            "{text}"
        );
        assert!(lines[1].contains("60 lines, at most 40"), "{text}");
        assert!(
            lines[2].contains("`CHK-101` · `src/b.rs:1` · helper · 3 literals · Lines: 2, 2, 5"),
            "{text}"
        );
    }

    #[test]
    fn a_clean_report_says_so_and_the_known_findings_stay_out() {
        let messages = Messages::load().unwrap();
        let text = check_markdown(
            &messages,
            "en",
            (&report(Vec::new(), vec![too_long()]), "demo"),
        )
        .unwrap();
        assert_eq!(
            text,
            "Convention check of demo: 0 findings in 4 files\nNo findings."
        );
    }

    #[test]
    fn the_sarif_lists_rules_results_and_suppresses_the_known_ones() {
        let messages = Messages::load().unwrap();
        let text = check_sarif(
            &messages,
            "en",
            (&report(vec![too_long()], vec![literals()]), "1.2.3"),
        )
        .unwrap();
        let sarif: Value = serde_json::from_str(&text).unwrap();
        assert_eq!(sarif["version"], "2.1.0");
        let run = &sarif["runs"][0];
        assert_eq!(run["tool"]["driver"]["name"], "codeskimr");
        assert_eq!(run["tool"]["driver"]["version"], "1.2.3");
        let ids: Vec<&Value> = run["tool"]["driver"]["rules"]
            .as_array()
            .unwrap()
            .iter()
            .map(|rule| &rule["id"])
            .collect();
        assert_eq!(ids, ["CHK-101", "CHK-104"]);
        let first = &run["results"][0];
        assert_eq!(first["ruleId"], "CHK-104");
        let place = &first["locations"][0]["physicalLocation"];
        assert_eq!(place["artifactLocation"]["uri"], "src/a.rs");
        assert_eq!(place["artifactLocation"]["uriBaseId"], "%SRCROOT%");
        assert_eq!(place["region"]["startLine"], 10);
        assert!(first.get("suppressions").is_none());
        assert_eq!(run["results"][1]["suppressions"][0]["kind"], "external");
    }

    /// The text the button of the screen made before ADR 0159 (`copy.ts`), word for word.
    #[test]
    fn the_markdown_is_the_text_of_the_old_button() {
        let messages = Messages::load().unwrap();
        let run = Finding {
            code: ErrorCode::FunctionTooLong,
            location: location("src/a.rs", 9, "demo::run"),
            detail: Detail::TooLong {
                lines: 52,
                limit: 40,
            },
        };
        let text =
            check_markdown(&messages, "en", (&report(vec![run], Vec::new()), "app")).unwrap();
        assert_eq!(
            text,
            "Convention check of app: 1 findings in 4 files\n- `CHK-104` · `src/a.rs:10` · run · 52 lines, at most 40"
        );
    }

    #[test]
    fn a_path_is_percent_encoded_in_the_uri() {
        let messages = Messages::load().unwrap();
        let odd = Finding {
            code: ErrorCode::FunctionTooLong,
            location: location("src/my dir/ä#100%.rs", 0, "demo::run"),
            detail: Detail::TooLong {
                lines: 52,
                limit: 40,
            },
        };
        let text = check_sarif(&messages, "en", (&report(vec![odd], Vec::new()), "1")).unwrap();
        let sarif: Value = serde_json::from_str(&text).unwrap();
        let uri = &sarif["runs"][0]["results"][0]["locations"][0]["physicalLocation"]["artifactLocation"]
            ["uri"];
        assert_eq!(uri, "src/my%20dir/%C3%A4%23100%25.rs");
    }

    /// The members that SARIF 2.1.0 requires of the parts this output uses.
    #[test]
    fn the_sarif_has_the_members_the_schema_requires() {
        let messages = Messages::load().unwrap();
        let text = check_sarif(
            &messages,
            "en",
            (&report(vec![too_long()], Vec::new()), "1"),
        )
        .unwrap();
        let sarif: Value = serde_json::from_str(&text).unwrap();
        assert!(sarif["$schema"].as_str().unwrap().contains("sarif"));
        let run = &sarif["runs"][0];
        assert!(run["tool"]["driver"]["name"].is_string());
        for rule in run["tool"]["driver"]["rules"].as_array().unwrap() {
            assert!(rule["id"].is_string());
        }
        for result in run["results"].as_array().unwrap() {
            assert!(result["message"]["text"].is_string());
            assert!(result["ruleId"].is_string());
            let place = &result["locations"][0]["physicalLocation"];
            assert!(place["artifactLocation"]["uri"].is_string());
            assert!(place["region"]["startLine"].as_u64().unwrap() >= 1);
        }
    }
}
