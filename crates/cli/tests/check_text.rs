//! The closing lines of the text of `codeskimr check`.

#[cfg(test)]
mod cases {
    use codeskimr_application::conventions::{CheckReport, RuleSeverities, UncheckedLanguage};
    use codeskimr_cli::check_text;
    use codeskimr_codes::ErrorCode;
    use codeskimr_domain::LanguageId;
    use codeskimr_i18n::Messages;

    fn report(not_checked: Vec<ErrorCode>) -> CheckReport {
        CheckReport {
            files_checked: 3,
            findings: Vec::new(),
            known: Vec::new(),
            baseline_entries: 0,
            unchecked: Vec::new(),
            unmatched: Vec::new(),
            not_checked,
            not_checked_languages: Vec::new(),
            severities: RuleSeverities::default(),
        }
    }

    #[test]
    fn the_layer_rule_that_is_not_checked_points_to_the_rules_command() {
        let messages = Messages::load().unwrap();
        let text = check_text(
            &messages,
            "en",
            (&report(vec![ErrorCode::LayerViolation]), false),
        )
        .unwrap();
        assert!(text.contains("codeskimr rules"), "{text}");
        let german = check_text(
            &messages,
            "de",
            (&report(vec![ErrorCode::LayerViolation]), false),
        )
        .unwrap();
        assert!(german.contains("codeskimr rules"), "{german}");
    }

    #[test]
    fn other_rules_that_are_not_checked_get_no_such_pointer() {
        let messages = Messages::load().unwrap();
        let text = check_text(
            &messages,
            "en",
            (&report(vec![ErrorCode::LiteralFound]), false),
        )
        .unwrap();
        assert!(!text.contains("codeskimr rules"), "{text}");
    }
    #[test]
    fn a_rule_that_a_pack_does_not_report_names_its_languages_and_files() {
        let messages = Messages::load().unwrap();
        let mut unjudged = report(vec![ErrorCode::LiteralFound, ErrorCode::ComplexityTooHigh]);
        for (language, files) in [("dart", 12), ("r", 3)] {
            unjudged.not_checked_languages.push(UncheckedLanguage {
                code: ErrorCode::LiteralFound,
                language: LanguageId::new(language).unwrap(),
                files,
            });
        }
        let text = check_text(&messages, "en", (&unjudged, false)).unwrap();
        assert!(text.contains("CHK-101 (dart: 12, r: 3)"), "{text}");
        assert!(text.contains("In brackets"), "{text}");
        let plain = check_text(
            &messages,
            "en",
            (&report(vec![ErrorCode::LiteralFound]), false),
        );
        assert!(!plain.unwrap().contains("In brackets"));
    }
}
