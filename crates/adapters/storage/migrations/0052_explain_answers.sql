-- Schema version 50 (file number 0052, the numbers 0050 and 0051 belong to pull requests that follow): the kept answers of the AI explanation, one set per project (ADR 0212).
--
-- They moved here from the file `explain-ai-cache.json` of the data folder (ADR 0190). A row holds
-- the answer, where it belongs (qualified name and path of the symbol), what it is (output, level,
-- language, model) and the digest of the symbol text it was asked for. It never holds the source
-- text that was sent. The rows go with the project (cascade); the limits of 500 rows and 20 000
-- characters are enforced in the write.

CREATE TABLE explain_answers (
    id INTEGER PRIMARY KEY,
    project_id INTEGER NOT NULL REFERENCES projects (id) ON DELETE CASCADE,
    answer_key TEXT NOT NULL,
    qualified_name TEXT NOT NULL,
    path TEXT NOT NULL,
    text_digest TEXT NOT NULL,
    output TEXT NOT NULL CHECK (output IN ('explanation', 'pseudocode')),
    level TEXT NOT NULL CHECK (level IN ('simple', 'precise')),
    lang TEXT NOT NULL CHECK (lang IN ('de', 'en')),
    model TEXT NOT NULL,
    answer TEXT NOT NULL,
    created_at INTEGER NOT NULL,
    UNIQUE (project_id, answer_key)
);
