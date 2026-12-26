//! How far an answer about usages can be trusted (ADR 0233): the state of level 2 for every
//! language of the project, the files the parser read with syntax errors, and a note that an empty
//! answer is no proof of absence.

use codeskimr_application::ports::{LanguageLine, LanguageOutcome, ScanReport};
use codeskimr_application::tools::ToolsView;
use codeskimr_codes::i18n::MCP_RELIABILITY_EMPTY;
use codeskimr_domain::{LanguageId, ProjectId, Timestamp};
use serde::Serialize;

use super::Tools;
use crate::consts::{
    LEVEL2_CHECKED, LEVEL2_FAILED, LEVEL2_NO_INDEXER, LEVEL2_NOT_RUN, LEVEL2_OUTDATED,
    LEVEL2_PARTLY, LEVEL2_SKIPPED,
};
use crate::error::McpError;

/// What level 2 did for one language of the project.
#[derive(Debug, Serialize)]
pub(super) struct LanguageReliability {
    language: String,
    files: u32,
    /// `checked` (an indexer of the language's own tooling produced the references), `partly`
    /// (some files changed meanwhile or a workspace failed), `outdated` (files changed after the
    /// run), `skipped`, `failed` or `not_run` (level 1 only: best guesses that may miss usages), or
    /// `no_indexer` (no tool exists for the language: level 1 is all there is, no gap to close).
    level2: &'static str,
}

/// The block `reliability` of the answers about usages.
#[derive(Debug, Serialize)]
pub(super) struct Reliability {
    languages: Vec<LanguageReliability>,
    /// Files of the project that the parser read with syntax errors; their symbols and usages can
    /// be incomplete. `find_syntax_errors` lists them.
    syntax_error_files: u64,
    /// Why "nothing found" is not "nothing there"; only with an empty answer.
    #[serde(skip_serializing_if = "Option::is_none")]
    empty_note: Option<String>,
}

/// The state of level 2 for one language, from its line of the report. `changed_at` is when a
/// scan last found files changed. `indexer` says whether a tool is named that could check the
/// language, `None` if that is not known: a language without one can never be checked, so it is
/// no gap.
pub(super) fn level2_state(
    line: Option<&LanguageLine>,
    changed_at: Timestamp,
    indexer: Option<bool>,
) -> &'static str {
    let Some(line) = line else {
        return if indexer == Some(false) {
            LEVEL2_NO_INDEXER
        } else {
            LEVEL2_NOT_RUN
        };
    };
    match line.outcome {
        LanguageOutcome::Failed(_) => LEVEL2_FAILED,
        LanguageOutcome::Skipped(_) => LEVEL2_SKIPPED,
        LanguageOutcome::Checked {
            stale,
            failed_workspaces,
            ..
        } if stale > 0 || failed_workspaces > 0 => LEVEL2_PARTLY,
        LanguageOutcome::Checked { .. } if line.at.is_some_and(|at| at < changed_at) => {
            LEVEL2_OUTDATED
        }
        LanguageOutcome::Checked { .. } => LEVEL2_CHECKED,
    }
}

fn line_of<'a>(report: Option<&'a ScanReport>, language: &str) -> Option<&'a LanguageLine> {
    report?
        .level2
        .as_ref()?
        .languages
        .iter()
        .find(|line| line.language.as_str() == language)
}

impl Tools {
    /// How far an answer about usages of `project` can be trusted. `empty` is true if the answer
    /// found nothing: it then carries the note. `language` is the language of the symbol the
    /// answer is about: only its state is listed, as the other languages say nothing about this
    /// answer (issue 2375); `None` lists all languages of the project.
    ///
    /// # Errors
    /// The code of a failing port.
    pub(super) fn reliability(
        &self,
        project: ProjectId,
        (empty, language): (bool, Option<&LanguageId>),
    ) -> Result<Reliability, McpError> {
        let report = self.reports().report(project)?;
        let changed_at = report
            .as_ref()
            .map_or(Timestamp(0), |found| found.last.changed_at);
        let with_indexer: Option<Vec<String>> = self.tool_check().stored(project)?.map(|stored| {
            ToolsView::of(&stored)
                .languages
                .into_iter()
                .map(|readiness| readiness.language)
                .collect()
        });
        let shares = self.catalog().languages(project)?;
        let only = language.filter(|wanted| shares.iter().any(|share| &share.language == *wanted));
        let languages = shares
            .iter()
            .filter(|share| only.is_none_or(|wanted| &share.language == wanted))
            .map(|share| LanguageReliability {
                language: share.language.to_string(),
                files: share.files,
                level2: level2_state(
                    line_of(report.as_ref(), share.language.as_str()),
                    changed_at,
                    with_indexer
                        .as_ref()
                        .map(|named| named.iter().any(|name| name == share.language.as_str())),
                ),
            })
            .collect();
        Ok(Reliability {
            languages,
            syntax_error_files: self.catalog().syntax_error_files(project)?.len() as u64,
            empty_note: empty.then(|| self.text(MCP_RELIABILITY_EMPTY)),
        })
    }
}

#[cfg(test)]
mod tests {
    use codeskimr_domain::{LanguageId, SkipReason};

    use super::*;

    fn line(outcome: LanguageOutcome, at: Option<i64>) -> LanguageLine {
        LanguageLine {
            language: LanguageId::new("go").unwrap(),
            outcome,
            at: at.map(Timestamp),
        }
    }

    const CHECKED: LanguageOutcome = LanguageOutcome::Checked {
        files: 3,
        stale: 0,
        failed_workspaces: 0,
    };

    #[test]
    fn a_language_without_a_line_was_never_checked() {
        assert_eq!(level2_state(None, Timestamp(5), None), LEVEL2_NOT_RUN);
    }

    #[test]
    fn a_language_no_tool_can_check_is_no_gap() {
        assert_eq!(
            level2_state(None, Timestamp(5), Some(false)),
            LEVEL2_NO_INDEXER
        );
        assert_eq!(level2_state(None, Timestamp(5), Some(true)), LEVEL2_NOT_RUN);
    }

    #[test]
    fn a_clean_run_after_the_last_change_is_checked() {
        assert_eq!(
            level2_state(Some(&line(CHECKED, Some(9))), Timestamp(5), None),
            LEVEL2_CHECKED
        );
    }

    #[test]
    fn a_run_before_the_last_change_is_outdated() {
        assert_eq!(
            level2_state(Some(&line(CHECKED, Some(3))), Timestamp(5), None),
            LEVEL2_OUTDATED
        );
    }

    #[test]
    fn stale_files_or_a_failed_workspace_make_a_run_partly() {
        let partly = LanguageOutcome::Checked {
            files: 3,
            stale: 1,
            failed_workspaces: 0,
        };
        assert_eq!(
            level2_state(Some(&line(partly, Some(9))), Timestamp(5), None),
            LEVEL2_PARTLY
        );
    }

    #[test]
    fn a_skipped_language_is_skipped() {
        let skipped = LanguageOutcome::Skipped(SkipReason::NotConfirmed);
        assert_eq!(
            level2_state(Some(&line(skipped, None)), Timestamp(5), None),
            LEVEL2_SKIPPED
        );
    }
}
