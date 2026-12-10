//! The closing lines of the text of `codeskimr check`.

#[cfg(test)]
mod cases {
    use codeskimr_application::conventions::{CheckReport, RuleSeverities};
    use codeskimr_cli::check_text;
    use codeskimr_codes::ErrorCode;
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
}
