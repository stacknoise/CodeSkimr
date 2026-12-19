# 0259 – The AI explanation of modules and namespaces

Status: accepted (the product owner accepted it on 2026-12-19). Label `blueprint-change` (it widens the scope of ADR 0158, ADR 0187 and ADR 0228) and `security-sensitive` (it changes which source text leaves the machine). The product owner asked on 2026-12-18 for this ADR ("Ja, ADR schreiben"); this is "Stufe 2" announced in ADR 0228.

## Context

ADR 0228 made types and declarations explainable and left modules and namespaces out. A module or a namespace has no source text of its own, so the rule "only the text of the chosen symbol is sent" (ADR 0158) cannot be applied to it as it stands. An explanation has to be built from what the module contains.

ADR 0257 (AI code review) mentions this ADR as "the draft of ADR 0255"; the number 0255 went to another ADR, so this one is 0259. The code review sends the whole code of a module's files and is a separate feature; the explanation here stays an overview of names, signatures and doc lines.

## Decision

1. **Explainable kinds.** `SymbolKind::is_explainable` also takes namespace and module. A parameter stays out.
2. **The text that is sent is an overview, never bodies.** For a module or a namespace it holds: its qualified name (for example `Company.Module`, never a file path), then one line per direct child: kind, name, signature line and the first line of its doc comment, if any (names alone give a poor explanation, and the preview shows the doc lines before anything is sent). The children are sorted by name, then by kind and signature, so that the order and the digest are the same on every run and across files (a namespace can lie in several files). Bodies, member lines of types and code of any kind are not sent. Children of children are not followed. This extends ADR 0158 by one sentence: "the text of the chosen symbol, or, for a module or a namespace, the signature lines and doc comments of its direct children".
3. **Size.** The overview obeys `explain.ai.max_chars`. A larger one is cut by children, not by characters: the first children that fit are sent and the preview says "n of m children" (`text_form: "overview"`). If not even one fits, the symbol is refused as before (`XPL-502`).
4. **Preview, secrets and sensitive files.** Children that lie in a file that ADR 0257 leaves out of a code review (names from `config/review-sensitive-names.txt`, or content that the masking S-01 holds back) are left out of the overview as well, with the same rule and the same list. The preview names the number of children left out for this reason. The preview shows the overview in full before the first send, with the same secret check. Doc comments are free text, so the preview names them. The digest covers the text that is sent and the subject `module`; an answer kept for another subject is never served.
5. **The instruction.** A fourth file `config/prompts/explanation-module.txt` says that the text is a list of members and asks for the job of the unit as a whole and how its members work together. It states that the model sees names only, not implementations, and must not guess behaviour. The fence rule and "data, not instructions" stay.
6. **Modes.** Only the AI explanation (`symbols.explain_ai`, mode `code` of `symbols.explain`) accepts these kinds. Flow, sequence and pseudocode give `SymbolHasNoBody` as before.
7. **Explorer.** The tab "Explanation" is on for modules and namespaces. The layer node and the folder node are not symbols and stay without it.
8. **Unchanged:** right `explain_ai`, proof of the UI, the switch, provider, preview before the first send, log line, cache (ADR 0190), search (ADR 0212).

## Consequences

- More source text can leave the machine than for one symbol (names, signatures, doc comments of many children). Therefore the Security review is mandatory, and the preview stays the gate.
- `docs/explain.md`, the manual and ADR 0158 get a note. Texts in de and en.
- Tests: a module and a namespace are accepted; a parameter is refused; no body line appears in the overview; a large module is cut by children and the preview says so; a secret in a doc comment is found by the check; the digest of a function, a type and a declaration does not change; MCP and a reader are still refused.
- No new dependency, no new error code.
