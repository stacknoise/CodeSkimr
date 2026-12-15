# 0234 – Hints name the next call in the answers

Status: accepted (the product owner asked on 2026-12-15 for wave A of the concept `agenten-optimum-konzept.md`, idea 11).

## Context

An answer already says that it was cut (`notice` `MCP-501`), that usages are unchecked (`preliminary`), that files changed (`snapshot.stale`, ADR 0232) and how far level 2 reached (`reliability`, ADR 0233). An agent has to know what each of these means for its next call.

## Decision

1. **A field `hints`** in the answers of all reading tools (those that take `refresh`), only if there is something to say. Each hint is `{ kind, text }`: a stable `kind` for programs and a fixed English text (keys `mcp-hint-*`).
2. **The kinds**, derived only from what the answer itself says: `stale` (`snapshot.stale` is true: `rescan` or `refresh: "if_stale"`), `next_page` (`next_offset` is set: pass it as `offset`), `cut` (cut without a next page: narrow the question or raise `limit`), `level2` (a language of `reliability` is not `checked`, or `preliminary` without that block: ask a person to run level 2), `syntax_errors` (`reliability.syntax_error_files` above 0: call `find_syntax_errors`).
3. **Never an action of CodeSkimr.** A hint only names a call; it never starts a scan, and it never asks the agent to start level 2 (ADR 0232, concept idea 15).
4. **Data, not instructions**: the texts are fixed, hold no text of the code, and are advice like `notice`.

## Consequences

- No schema change, no setting, no error code; six text keys (English in both files, like the other MCP texts). The answers grow by up to five short entries.
- `docs/mcp.md` and the MCP page of the manual describe `hints`.
