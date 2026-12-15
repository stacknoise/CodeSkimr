# 0233 – Usage answers say how far they can be trusted

Status: accepted (the product owner asked on 2026-12-15 for wave A of the concept `agenten-optimum-konzept.md`, idea 6, which follows his principle "recall before speed, checked and guessed always apart").

## Context

An agent that reads "no usage found" from `find_usages` may delete code or build on a wrong picture. Whether that is safe depends on things the answer does not name: whether level 2 ran for the language of the code, whether files read with syntax errors can hide usages, and that strings, reflection and other repositories are never seen. Today the answer only marks single usages as `verified` or not.

## Decision

1. **A block `reliability` in the answers of `find_usages`, `impact_of_change` and `find_unused`**, built from what the scan already stored (the report of the last scan, the files with syntax errors); nothing new is computed or stored.
2. **`reliability.languages`**: one entry per language of the project with `language`, `files` and `level2`: `checked` (an indexer produced the references), `partly` (files changed meanwhile or a workspace failed), `outdated` (files changed after the run), `skipped`, `failed`, `not_run` (level 1 only: best guesses that can miss usages) or `no_indexer` (no tool exists for the language, as far as the last tool check of the project knows: level 1 is all there is, and no run can change that).
3. **`reliability.syntax_error_files`**: how many files of the project the parser read with syntax errors; `find_syntax_errors` lists them.
4. **`reliability.empty_note`**: only if `find_usages` or `impact_of_change` found nothing: a fixed text (key `mcp-reliability-empty`) that says "no usage found" is not proof, names the three causes above, and that a person starts level 2, never the agent (idea 15 of the concept stays rejected).
5. **Data, never instructions.** The block holds language ids, numbers and a fixed text; no path and no text of the code.

## Consequences

- No schema change, no new setting, no new error code; one new text key (`mcp-reliability-empty`, English in both files like the other MCP texts). The answers grow by a few lines per language.
- The answers of `find_usages`, `impact_of_change` and `find_unused` change; `docs/mcp.md` and the MCP page of the manual describe the block.
- Not part of it: other tools, the language of the symbol only (all languages of the project are listed), the tier of a pack.
