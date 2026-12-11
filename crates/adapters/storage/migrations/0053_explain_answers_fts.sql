-- Schema version 53 (file number 0053): the search index over the kept answers of the AI
-- explanation (ADR 0212).
--
-- A full-text index (FTS5) in the same file, next to the table, so the name search and its
-- statements are not touched. The rowid is the id of the answer. The words are the text of the
-- answer, split by the standard tokenizer with the diacritics removed and no stemming; the
-- language of the answer is kept beside the text to filter on, not indexed. The code keeps it in
-- step with the table in the same transaction.

CREATE VIRTUAL TABLE explain_answers_fts USING fts5 (
    answer,
    lang UNINDEXED,
    tokenize = 'unicode61 remove_diacritics 2'
);

INSERT INTO explain_answers_fts (rowid, answer, lang)
    SELECT id, answer, lang FROM explain_answers;
