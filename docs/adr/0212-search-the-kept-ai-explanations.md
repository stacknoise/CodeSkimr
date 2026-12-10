# 0212 – Search the kept AI explanations (answers move into the project database)

Status: proposed (the product owner chose "ADR, cache in the project database" on a decision card on 2026-12-10). Label `blueprint-change` and `security-sensitive` (it changes where text from the provider is stored and who can find it). It changes point 4 of ADR 0190 (storage) and adds a search source; it changes nothing in ADR 0187 point 8 (the checks before a send).

## Context

The kept answers of ADR 0190 live in one file `explain-ai-cache.json` in the data folder: at most 100 answers, each only with a key hash, the text and the model name. There is no symbol, path or project in it, so an answer cannot be found by what it says, and a hit would not know where to go. The quick search is a fuzzy SQL match over symbol and file names of the newest snapshot (no FTS); `search/typed_1` is already near its budget `search_keystroke_ms` (10 ms), which must not be loosened. With the output mode (explanation or pseudocode, see the thread on pseudocode) the number of answers per symbol grows.

## Decision

1. **Storage moves into the project database** (ADR 0095): a table `explain_answers` with project-local symbol key (qualified name and path), mode, level, language of the answer, model name, text digest of the symbol when it was asked, key hash, answer text and time. It still holds never the source text that was sent, never a key. A migration imports nothing from the old file; the old file is deleted when the first answer is written. This lifts the limit of 100 per file; the limit becomes 500 answers per project (oldest make room), 20 000 characters per answer as before.
2. **Index.** An FTS5 table over the answer text, in the same database, updated in the same transaction as the answer. It is a separate table: the name search and its statement stay as they are, so `search/typed_1` cannot slow down.
3. **Search.** A filter "Explanations" in the quick search (a switch like the other filters). Only with the filter on is the FTS table asked, and only after the usual pause of the input. A hit shows the symbol, the mode (explanation or pseudocode), a snippet and the chip "current" or "outdated". "Outdated" means the symbol text digest of the newest snapshot differs from the digest the answer was asked for; an outdated hit stays visible (it is marked, not hidden) and opens the symbol in the explorer with the answer. The command is the existing `search.query` with a new input field, so the console and REST get it too (principle "what the console can, the UI can").
4. **Rights and privacy.** Reading answers through search needs the right `explain_ai` (ADR 0190 point 6); a caller without it gets no answer hits and no error that tells that answers exist. MCP channels do not get it. The answers stay on the machine, are not part of exports, snapshots sent elsewhere or the MCP log. "Forget them" deletes the rows and the index of the project (and a command for all projects); removing a project removes its answers, which closes the gap that ADR 0190 point 4 named. Indexing adds no network access and no dependency (FTS5 is part of the bundled SQLite; the build flag is checked in the first package).
5. **Budgets.** A bench `search/explanations` (500 answers of 5 000 characters) with its own budget; the existing budgets stay. Measured on the typed-1 case with the filter off, the name search must not change.

## Consequences

- Packages: (1) migration, storage port and cache move with tests (security review); (2) FTS table, `search.query` field, bench; (3) UI filter, chips, texts de/en, manual and error codes if new.
- The cache key of ADR 0190 stays; the pseudocode thread decides the mode field first, so this ADR is built after it.
- The manual and `docs/explain.md` describe the filter and the deletion; the tab "AI explanation" keeps "Forget them".
- Risk: answers can quote code, so they are now in the database that a user may copy. The security review decides whether the table is excluded from the "copy project database" paths.
