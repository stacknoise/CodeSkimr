//! The kept answers of the AI explanation in the file of their project: the `ExplainAnswerStore`
//! port (ADR 0212).

use codeskimr_application::error::CodedError;
use codeskimr_application::ports::{
    AiAnswer, AiOutput, AnswerHit, AnswerLanguage, AnswerQuery, AnswerToKeep, DetailLevel,
    EXPLAIN_ANSWER_MAX_CHARS, EXPLAIN_ANSWERS_MAX_PER_PROJECT, EXPLAIN_SEARCH_MAX_CHARS,
    EXPLAIN_SEARCH_MAX_HITS, EXPLAIN_SEARCH_MAX_WORDS, EXPLAIN_SEARCH_SNIPPET_WORDS,
    EXPLAIN_SNIPPET_CLOSE, EXPLAIN_SNIPPET_OPEN, ExplainAnswerStore, KeptAnswers, KeptExplanation,
};
use codeskimr_domain::{ProjectId, Timestamp};
use rusqlite::{OptionalExtension, Transaction, params};

use crate::codec::{column_int, small_from};
use crate::consts::{
    ANSWER_LANGUAGE_DE, ANSWER_LANGUAGE_EN, ANSWER_LEVEL_PRECISE, ANSWER_LEVEL_SIMPLE,
    ANSWER_OUTPUT_EXPLANATION, ANSWER_OUTPUT_PSEUDOCODE, FTS_QUOTE, FTS_QUOTE_DOUBLED,
    FTS_WORD_JOIN, HIT_COLUMN_DIGEST, HIT_COLUMN_KEPT, HIT_COLUMN_LANGUAGE, HIT_COLUMN_LEVEL,
    HIT_COLUMN_NAME, HIT_COLUMN_OUTPUT, HIT_COLUMN_PATH, HIT_COLUMN_SNIPPET, LIST_COLUMN_DIGEST,
    LIST_COLUMN_LANGUAGE, LIST_COLUMN_LEVEL, LIST_COLUMN_TEXT,
};
use crate::error::{StorageError, StorageResult};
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

/// The output a stored label names.
fn output_of(label: &str) -> StorageResult<AiOutput> {
    match label {
        ANSWER_OUTPUT_EXPLANATION => Ok(AiOutput::Explanation),
        ANSWER_OUTPUT_PSEUDOCODE => Ok(AiOutput::Pseudocode),
        _ => Err(StorageError::OutOfRange),
    }
}

/// The level a stored label names.
fn level_of(label: &str) -> StorageResult<DetailLevel> {
    match label {
        ANSWER_LEVEL_SIMPLE => Ok(DetailLevel::Simple),
        ANSWER_LEVEL_PRECISE => Ok(DetailLevel::Precise),
        _ => Err(StorageError::OutOfRange),
    }
}

/// The answer language a stored label names.
fn language_of(label: &str) -> StorageResult<AnswerLanguage> {
    match label {
        ANSWER_LANGUAGE_DE => Ok(AnswerLanguage::De),
        ANSWER_LANGUAGE_EN => Ok(AnswerLanguage::En),
        _ => Err(StorageError::OutOfRange),
    }
}

/// One row of a search: name, path, output, level, language, snippet, digest, time.
type HitRow = (String, String, String, String, String, String, String, i64);

/// Reads a row of the search.
fn read_hit_row(row: &rusqlite::Row<'_>) -> rusqlite::Result<HitRow> {
    Ok((
        row.get(HIT_COLUMN_NAME)?,
        row.get(HIT_COLUMN_PATH)?,
        row.get(HIT_COLUMN_OUTPUT)?,
        row.get(HIT_COLUMN_LEVEL)?,
        row.get(HIT_COLUMN_LANGUAGE)?,
        row.get(HIT_COLUMN_SNIPPET)?,
        row.get(HIT_COLUMN_DIGEST)?,
        row.get(HIT_COLUMN_KEPT)?,
    ))
}

/// Turns a row of the search into a hit.
fn hit_of(row: HitRow) -> StorageResult<AnswerHit> {
    let (qualified_name, path, output, level, language, snippet, text_digest, kept) = row;
    Ok(AnswerHit {
        qualified_name,
        path,
        output: output_of(&output)?,
        level: level_of(&level)?,
        language: language_of(&language)?,
        snippet,
        text_digest,
        kept_at: Timestamp(kept),
    })
}

/// What the user typed as a match expression of the index: every word a quoted phrase, so that no
/// operator, column filter or `NEAR` can be written. Only the first characters and words count.
/// `None` if there is no word.
fn phrases(text: &str) -> Option<String> {
    let cut: String = text.chars().take(EXPLAIN_SEARCH_MAX_CHARS).collect();
    let words: Vec<String> = cut
        .split_whitespace()
        .take(EXPLAIN_SEARCH_MAX_WORDS)
        .map(|word| {
            let doubled = word.replace(FTS_QUOTE, FTS_QUOTE_DOUBLED);
            format!("{FTS_QUOTE}{doubled}{FTS_QUOTE}")
        })
        .collect();
    (!words.is_empty()).then(|| words.join(FTS_WORD_JOIN))
}

/// The text of an answer without the characters that mark a hit in a snippet, so that an answer
/// cannot fake a mark.
fn without_marks(text: &str) -> String {
    text.replace([EXPLAIN_SNIPPET_OPEN, EXPLAIN_SNIPPET_CLOSE], FTS_WORD_JOIN)
}

/// Puts the text of the answer that was just written into the index.
fn index_answer(tx: &Transaction<'_>, keep: &AnswerToKeep<'_>, text: &str) -> StorageResult<()> {
    let id: Option<i64> = tx
        .query_row(
            sql::EXPLAIN_ANSWER_ID,
            params![column_int(keep.project.get())?, keep.key],
            |row| row.get(0),
        )
        .optional()?;
    if let Some(id) = id {
        tx.execute(
            sql::EXPLAIN_FTS_INSERT,
            params![id, text, language_label(keep.language)],
        )?;
    }
    Ok(())
}

/// Brings the index in step with the table after answers were replaced or deleted, and merges its
/// segments, so that the text of an answer that is gone does not stay in a segment.
fn tidy_index(tx: &Transaction<'_>) -> StorageResult<()> {
    tx.execute(sql::EXPLAIN_FTS_DELETE_ORPHANS, [])?;
    tx.execute(sql::EXPLAIN_FTS_OPTIMIZE, [])?;
    Ok(())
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
        let text = without_marks(&keep.answer.text);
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
                    text,
                    keep.now.0,
                ],
            )?;
            tx.execute(
                sql::EXPLAIN_ANSWER_TRIM,
                params![project, EXPLAIN_ANSWERS_MAX_PER_PROJECT],
            )?;
            index_answer(tx, keep, &text)?;
            tidy_index(tx)
        })
        .map_err(CodedError::from)
    }

    fn search_answers(&self, query: &AnswerQuery<'_>) -> Result<Vec<AnswerHit>, CodedError> {
        let Some(matching) = phrases(query.text) else {
            return Ok(Vec::new());
        };
        let marks = (
            EXPLAIN_SNIPPET_OPEN.to_string(),
            EXPLAIN_SNIPPET_CLOSE.to_string(),
        );
        self.read(|conn| {
            let mut statement = conn.prepare_cached(sql::EXPLAIN_ANSWER_SEARCH)?;
            let rows = statement.query_map(
                params![
                    matching,
                    column_int(query.project.get())?,
                    language_label(query.language),
                    marks.0,
                    marks.1,
                    EXPLAIN_SEARCH_SNIPPET_WORDS,
                    EXPLAIN_SEARCH_MAX_HITS,
                ],
                read_hit_row,
            )?;
            rows.map(|row| hit_of(row?)).collect()
        })
        .map_err(CodedError::from)
    }

    fn kept_explanations(&self, project: ProjectId) -> Result<Vec<KeptExplanation>, CodedError> {
        self.read(|conn| {
            let mut statement = conn.prepare_cached(sql::EXPLAIN_ANSWER_LIST)?;
            let rows = statement.query_map(
                params![
                    column_int(project.get())?,
                    output_label(AiOutput::Explanation)
                ],
                |row| {
                    Ok((
                        row.get::<_, String>(HIT_COLUMN_NAME)?,
                        row.get::<_, String>(HIT_COLUMN_PATH)?,
                        row.get::<_, String>(LIST_COLUMN_LEVEL)?,
                        row.get::<_, String>(LIST_COLUMN_LANGUAGE)?,
                        row.get::<_, String>(LIST_COLUMN_DIGEST)?,
                        row.get::<_, String>(LIST_COLUMN_TEXT)?,
                    ))
                },
            )?;
            rows.map(|row| {
                let (qualified_name, path, level, language, text_digest, text) = row?;
                Ok(KeptExplanation {
                    qualified_name,
                    path,
                    level: level_of(&level)?,
                    language: language_of(&language)?,
                    text_digest,
                    text,
                })
            })
            .collect()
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
            tidy_index(tx)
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
            tidy_index(tx)?;
            Ok(0)
        })
        .map_err(CodedError::from)
    }
}
