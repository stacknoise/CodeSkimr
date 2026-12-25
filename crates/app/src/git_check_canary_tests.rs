//! The canary suite S-02 for the reports of `codeskimr check` (ADR 0263, point 12 b and j): the
//! Markdown and the SARIF report of a project whose stored Git history holds a canary name,
//! address and token show none of them and not the subject of the commit.

use codeskimr_cli::{CheckArgs, CheckFormat, GlobalOptions, check_markdown, check_sarif};
use codeskimr_i18n::Messages;

use crate::check;
use crate::git_canary_tests::HIDDEN;
use crate::git_console_canary_tests::with_history;

const PROJECT_NAME: &str = "canary-project";
const VERSION: &str = "0.0.0";
const LANGUAGES: [&str; 2] = ["en", "de"];

fn assert_reports_are_clean(names_in_exports: bool) {
    let world = with_history(names_in_exports);
    let args = CheckArgs {
        paths: Vec::new(),
        format: CheckFormat::Sarif,
        update_baseline: false,
        include_known: true,
        strict: false,
    };
    let checked = check::run(
        &args,
        &GlobalOptions::default(),
        world.locations(),
        &world.folder,
    )
    .unwrap();
    assert!(checked.report.files_checked > 0, "nothing was checked");
    let messages = Messages::load().unwrap();
    for language in LANGUAGES {
        let markdown =
            check_markdown(&messages, language, (&checked.report, PROJECT_NAME)).unwrap();
        let sarif = check_sarif(&messages, language, (&checked.report, VERSION)).unwrap();
        assert!(
            markdown.contains(PROJECT_NAME),
            "an empty report proves nothing"
        );
        assert!(sarif.contains("sarif"), "an empty report proves nothing");
        for hidden in HIDDEN {
            assert!(!markdown.contains(hidden), "{hidden} in {markdown}");
            assert!(!sarif.contains(hidden), "{hidden} in {sarif}");
        }
    }
}

#[test]
fn the_reports_show_no_git_history_without_names_in_the_exports() {
    assert_reports_are_clean(false);
}

#[test]
fn the_reports_show_no_git_history_with_names_in_the_exports() {
    assert_reports_are_clean(true);
}
