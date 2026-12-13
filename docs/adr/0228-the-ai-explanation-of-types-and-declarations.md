# 0228 – The AI explanation of types and declarations

Status: accepted (the product owner accepted it on 2026-12-13). Label `blueprint-change` (it widens the scope of ADR 0158 and ADR 0187) and `security-sensitive` (it changes which source text leaves the machine). The product owner asked on 2026-12-13 to start with this step ("Stufe 1"); modules and namespaces are not part of it.

## Context

The AI explanation of ADR 0158 and ADR 0187 works for a function, a method and a constructor only. The test is `SymbolKind::is_callable` in `symbols.explain`, which the AI command shares, and `CALLABLE_KINDS` in the explorer. The reason was the scope of ADR 0158 ("explain code": a body with a flow), and the instruction to the model says "one function, method or constructor". The rest of the machinery does not depend on that: the right, the proof of the UI, the preview with the digest, the check for secrets, the size limit and the kept answers (ADR 0190, ADR 0212) work on the text of one symbol.

## Decision

1. **Explainable kinds.** Besides function, method and constructor, the AI explanation takes every type (class, interface, trait, record, struct, enum, union) and every declaration without a body: property, field, constant, event, enum member and type alias. `SymbolKind::is_explainable` names them. A namespace, a module and a parameter stay out (a module and a namespace have no text of their own; see "Not in this step").
2. **Two commands, one gate each.** `symbols.explain` in the mode `code` and `symbols.explain_ai` accept an explainable kind. The mode `flow` of `symbols.explain`, the sequence and the output `pseudocode` still need a callable symbol and give `SymbolHasNoBody` otherwise: a type or a field has no flow and no steps to write as pseudocode.
3. **The text that is sent.** For a callable symbol and a declaration it is the text of the symbol, as before. For a type it is the text of the type if it is not longer than `explain.ai.max_chars`; otherwise it is an **outline**: the first line of the type and the first line of every direct member, in the order of the file, with their indentation. Nothing else of the bodies is sent. The outline holds names and signature lines, but the first line of a member can also be an annotation or an attribute with a value (for example a configuration key); the check for secrets is pattern based, so the preview shows the outline in full before anything is sent. A type just below the limit goes out whole, with all bodies, and the preview says so. If the outline is longer than the limit, the symbol is refused as before (`XPL-502`, never cut). The preview names the outline (`text_form: "outline"`), so the user sees before sending that the bodies are left out, and the digest covers the text that is sent.
4. **The instruction depends on the subject.** Three files under `config/prompts/` (`explanation.txt` for a body, `explanation-type.txt` for a type, `explanation-declaration.txt` for a declaration) say what the text is and what to explain (the job of a type, what its members are for; the meaning of a field or a constant). The fence rule and "data, not instructions" stay in all three. The subject is part of the digest, so an answer of an older instruction is never served to another one; answers kept for a function keep their key because the subject `body` adds nothing to its digest.
5. **Kept answers and search.** The key of ADR 0190 point 1 is unchanged (it holds the digest, which now holds the subject for types and declarations). The search over the answers (ADR 0212) finds them unchanged; its freshness check reads the symbol with the same gate.
6. **The explorer.** The tab "Explanation" is on for every explainable kind and shows the AI explanation (the flow diagram exists only for callable symbols, so the view is the AI view, if the AI is set up). The tab "Sequence" and the output "Pseudocode" stay off for the other kinds, greyed out with a tooltip.
7. **Unchanged:** right `explain_ai`, proof of the UI, the switch, the provider, the secret check, the preview before the first send, the log line, the cache file.

## Not in this step

Modules and namespaces: they have no source text of their own, so an explanation would be built from the names, signatures and comments of what they contain. That changes the statement of ADR 0158 ("only the text of the chosen symbol is sent") and needs its own ADR.

## Consequences

- `docs/explain.md` and the manual describe the new kinds and the outline. Texts in de and en for the greyed-out hints.
- Tests: each kind is accepted and a module and a namespace are refused; pseudocode and flow of a type are refused; a long type is sent as an outline and a too long outline is refused; the preview says `outline`; the digest of a function does not change; MCP and a reader are still refused; the front end shows the tab for a class and a field.
- No new dependency, no new error code (`SymbolHasNoBody`, `XPL-502` are used as before).
