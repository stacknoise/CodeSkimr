//! The kept answers of the AI explanation in the file of their project: the `ExplainAnswerStore`
//! port (ADR 0212).

use codeskimr_application::error::CodedError;
use codeskimr_application::ports::{
    AiAnswer, AiOutput, AnswerLanguage, AnswerToKeep, DetailLevel, EXPLAIN_ANSWER_MAX_CHARS,
    EXPLAIN_ANSWERS_MAX_PER_PROJECT, ExplainAnswerStore, KeptAnswers,
};
use codeskimr_domain::ProjectId;
use rusqlite::{OptionalExtension, params};

use crate::codec::{column_int, small_from};
use crate::consts::{
    ANSWER_LANGUAGE_DE, ANSWER_LANGUAGE_EN, ANSWER_LEVEL_PRECISE, ANSWER_LEVEL_SIMPLE,
    ANSWER_OUTPUT_EXPLANATION, ANSWER_OUTPUT_PSEUDOCODE,
};
use crate::sql;
use crate::store::ProjectDb;

/// The word a row names the output by.
const fn output_label(output: AiOutput) -> &'static str {
    match output {
        AiOutput::Explanation => ANSWER_OUTPUT_EXPLANATION,
        AiOutput::Pseudocode => ANSWER_OUTPUT_PSEUDOCODE,
    }
}

/// The word a row names the level by.
const fn level_label(level: DetailLevel) -> &'static str {
    match level {
        DetailLevel::Simple => ANSWER_LEVEL_SIMPLE,
        DetailLevel::Precise => ANSWER_LEVEL_PRECISE,
    }
}

/// The word a row names the language of the answer by.
const fn language_label(language: AnswerLanguage) -> &'static str {
    match language {
        AnswerLanguage::De => ANSWER_LANGUAGE_DE,
        AnswerLanguage::En => ANSWER_LANGUAGE_EN,
    }
}

impl ExplainAnswerStore for ProjectDb {
    fn kept_answer(&self, project: ProjectId, key: &str) -> Result<Option<AiAnswer>, CodedError> {
        self.read(|conn| {
            let row: Option<(String, String)> = conn
                .query_row(
                    sql::EXPLAIN_ANSWER_GET,
                    params![column_int(project.get())?, key],
                    |row| Ok((row.get(0)?, row.get(1)?)),
                )
                .optional()?;
            Ok(row.map(|(text, model)| AiAnswer {
                text,
                model,
                cut_off: false,
            }))
        })
        .map_err(CodedError::from)
    }

    fn keep_answer(&self, keep: &AnswerToKeep<'_>) -> Result<(), CodedError> {
        // A part of an answer is never kept: asking again may give the whole of it.
        if keep.answer.cut_off || keep.answer.text.chars().count() > EXPLAIN_ANSWER_MAX_CHARS {
            return Ok(());
        }
        self.write_erasing(|tx| {
            let project = column_int(keep.project.get())?;
            tx.execute(
                sql::EXPLAIN_ANSWER_UPSERT,
                params![
                    project,
                    keep.key,
                    keep.qualified_name,
                    keep.path,
                    keep.text_digest,
                    output_label(keep.output),
                    level_label(keep.level),
                    language_label(keep.language),
                    keep.answer.model,
                    keep.answer.text,
                    keep.now.0,
                ],
            )?;
            tx.execute(
                sql::EXPLAIN_ANSWER_TRIM,
                params![project, EXPLAIN_ANSWERS_MAX_PER_PROJECT],
            )?;
            Ok(())
        })
        .map_err(CodedError::from)
    }

    fn count_answers(&self, project: ProjectId) -> Result<u32, CodedError> {
        self.read(|conn| {
            let count: i64 = conn.query_row(
                sql::EXPLAIN_ANSWER_COUNT,
                params![column_int(project.get())?],
                |row| row.get(0),
            )?;
            small_from(count)
        })
        .map_err(CodedError::from)
    }

    fn forget_answers(&self, project: ProjectId) -> Result<(), CodedError> {
        self.write_erasing(|tx| {
            tx.execute(
                sql::EXPLAIN_ANSWER_DELETE_PROJECT,
                params![column_int(project.get())?],
            )?;
            Ok(())
        })
        .map_err(CodedError::from)
    }

    fn count_all_answers(&self) -> Result<KeptAnswers, CodedError> {
        self.read(|conn| {
            let count: i64 = conn.query_row(sql::EXPLAIN_ANSWER_COUNT_ALL, [], |row| row.get(0))?;
            Ok(KeptAnswers {
                answers: small_from(count)?,
                unreachable: 0,
            })
        })
        .map_err(CodedError::from)
    }

    fn forget_all_answers(&self) -> Result<u32, CodedError> {
        self.write_erasing(|tx| {
            tx.execute(sql::EXPLAIN_ANSWER_DELETE_ALL, [])?;
            Ok(0)
        })
        .map_err(CodedError::from)
    }
}
