# 0273 – The MCP log can keep the answers of new calls, on a switch that is off by default

Status: accepted (decision of the product owner of 2026-12-22, card "Was soll mit 'Antwort anzeigen' im MCP-Log passieren?": "Speichern per Schalter, Standard aus"). Changes ADR 0131, which says that answers are never stored.

## Context

The page "MCP-Log" has a button "Antwort anzeigen" that is always greyed out, because ADR 0131 keeps only the size and the main count of an answer. The product owner asked why the answer can be seen nowhere. An answer can hold source text (`get_symbol`, `find_usages` with code lines, `get_context`) and can be larger than the parameters, so keeping it changes what the log holds and where source text can end up.

## Options

1. Keep the rule (never store). The button stays grey. Rejected by the product owner.
2. Store every answer. The log grows with every call and holds source text without anyone having decided so. Rejected.
3. Store the answers of new calls only while a switch in the MCP settings is on, off by default. Chosen.

## Decision

Option 3.

- **The switch** is the new row `log_answers` of `mcp_state` (next to `enabled`, `stdio`, `http`, `level`), `false` until someone switches it on. Every process reads it with the rest of the state (cached for `MCP_SWITCH_CACHE`), so a change reaches a running client within a second. It is set by `mcp_log.settings_set` (right `manage`, field `log_answers`) and shown in the answer of `mcp_log.settings`. A project file cannot set it.
- **What is stored.** For a call that starts while the switch is on and the level is not `off`, the text the client receives (the text blocks of the answer, as the size counts them), after `redact` of the log, cut at `LOG_ANSWER_TEXT_MAX` (16 KiB), and a flag `response_cut` if it was cut. The size column keeps the full size. A call that started while the switch was off has no answer, also after the switch is turned on; calls that are already in the log never get one. Turning the switch off keeps the answers that were stored until retention or "Log leeren" removes them.
- **Retention.** Unchanged (`MCP_LOG_KEEP_DAYS`, `MCP_LOG_KEEP_COUNT`, `MCP_LOG_KEEP_BYTES`); the bytes of the answer count in the 64 MB limit, so the log cannot grow past it.
- **Who reads.** `mcp_log.list` and `mcp_log.export` carry no answer text, only `has_answer` per call, so a list of 1000 calls stays small. The new command `mcp_log.answer` (right `read_source`, input the id of the call) returns the stored text and `cut`. The page loads it when "Antwort anzeigen" is pressed in the dialog of a call and shows it as text, never as markup. The button is off with the reason as tooltip when the call has no answer (switch was off, or the call failed without a text); the reason names the switch.
- **The settings tab** "MCP einrichten" gets the switch "Antworten speichern" with a note that answers can contain source text and make the log larger. Switching it on asks once, like the level `params_full`.
- **Cut and redaction.** A cut text ends at the last line break before the limit; a text without a line break (compact JSON) loses the run of letters, digits and `_-+/=.:` at its end, so no half token stays that the redaction could not recognise. A replaced secret can make the text longer, so it is cut a second time after the redaction.
- **Who can read.** Everyone who may use `read_source` (every holder of the token, including agents that use the REST or console route) can read the stored answers with `mcp_log.answer`; the switch is therefore a decision about all of them, and the question before it is switched on says so. Answers leave the machine only if someone takes them.
- **Deleting.** "Log leeren" deletes the answers with the calls. Switching the switch off does not delete stored answers; they go with their calls at the limits of retention. The answers count in the 64 MB limit, so the log stays bounded.
- **Security.** Canary test: a secret in an answer appears nowhere in the table, in `mcp_log.list`, in the export or in the stored row. The new command carries the label `security-sensitive`.

## Consequences

- Blueprint 6.2 (column `response`, `response_cut` of `mcp_calls`, key `log_answers` of `mcp_state`) and 10.3 (command `mcp_log.answer`) change; label `blueprint-change`. Migration adds two columns, no data is touched.
- The sentence "answers are never stored" disappears from the page, the manual and ADR 0131 (addendum).
- Default behaviour is unchanged: with the switch off nothing new is kept.
