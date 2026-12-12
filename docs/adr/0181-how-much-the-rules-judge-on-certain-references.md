# 0181 – The screens Rules and Layers say what they judged on, the second step of "from guesses to sure results"

Status: accepted (the product owner chose this step on 2026-12-04 from a decision card: "Layers and Rules: bar A", Mock 73 A, in the order of work of ADR 0171). Label `blueprint-change`: it adds an element to the screens Rules and Layers (blueprint B.6 family) and fixes how "judged on" is worded.

## Context

The architecture rules and the layer dependencies are judged only over references that are certain (issue #464, ADR 0033): a reference that is only probable (a match by name without a type, RES-301) never makes a violation. That is right for a gate, but it makes a result like "0 violations" read as "nothing to find" when it can mean "nothing found among the references that could be judged". In TypeScript with path aliases or in Python nearly every reference between folders is probable, so the rules judge almost nothing (issue #1057). The Rules screen does not say so.

## Decision

1. **A card "How sure is this result?"** at the end of the screen Rules (below the list of rules) and at the end of the screen Layers (below the editor; moved there on 2026-12-07 at the request of the product owner, it first stood above): it says how many of the references of the newest scan are certain, how many are only presumed, and that the rules judge the certain ones only. Example: "3 120 of 4 160 references (75 %) are certain. The 1 040 presumed ones are not judged: 0 violations means none among the certain ones."
2. **A bar** shows the two shares (certain filled, presumed hatched). The numbers come from `stats.overview` (`references.certain` and `references.probable`), so no new server command is needed.
3. **No claim without a scan:** without a snapshot the card is absent. With no references at all it says "No references to judge yet".
4. **Wording** in `locales/*/certainty.ftl`; the card is the module `web/src/shared/certainty/JudgedOn` and is also what later screens (the dependency check, impact analysis) use.

## Not decided here

- The bar per language and per rule (Mock 73 A shows both); they need the share per language and per rule from the server and come with ADR 0184.
- Starting level 2 from the card ("Start level 2 for TypeScript ..."): level 2 as the standard way is still open (ADR 0171).
- Resolving TypeScript path aliases in level 1 (issue #1057, second half).

## Consequences

- `web/src/shared/certainty`: `JudgedOn.tsx`, `judged.ts`, a style module; `RulesScreen.tsx` shows the card (the screen Layers no longer does, Anton 12.12.2026).
- New text keys `certainty-judged-*` in de and en; `web/src/shared/i18n/keys.ts` is regenerated.
- `docs/ui.md` describes the card. No server, command or storage change.
