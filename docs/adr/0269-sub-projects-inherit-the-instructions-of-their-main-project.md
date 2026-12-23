# 0269 – Sub projects inherit the instructions of their main project

Status: accepted (decision of the product owner of 2026-12-21: "A: Erben beim Lesen" on the decision card of the thread "Anweisungen für Haupt- und Unterprojekte konzipieren"; "Los gehts" at 17:57 UTC). Label `blueprint-change`, `security-sensitive`. Extends ADR 0153 (instructions for agents) and ADR 0256 (a main project with sub projects).

## Context

Instructions are stored per project (ADR 0153). A sub project is a full project with its own database and its own instructions (ADR 0256 point 1), and the main project is a bracket without symbols or scan. Rules that hold for every sub project (style, security, how to work) would have to be copied into each sub project, and the copies drift apart. The product owner wants general instructions for all sub projects and instructions of one sub project, readable and writable over MCP.

## Options

1. **A. Inherit when reading.** General instructions live in the main project; a sub project is handed them along with its own. Chosen.
2. **B. Everything in the main project**, with a scope "sub project X". One page, but it contradicts ADR 0256 (a sub project has its own instructions), existing texts would have to move, and a sub project that lost its main project would lose its instructions.
3. **C. A plus a selection** of sub projects per general text. Can be added to A later.

## Decision

Option A.

- **What is inherited.** The documents of the main project that are approved, for all agents (visibility `project`), have the scope `project` and were written or approved by a person (`approved_by` is set; text that an agent stored as approved under `direct` while the project still stood alone is not inherited, security review of package 2). A main project has no symbols, modules or scan, and its folders are not the folders of a sub project, so folder, module and symbol scopes of the main project are not inherited in this step.
- **Never unreviewed.** Own text and proposals of the main project are never handed to a sub project, whatever `include_unreviewed` says. Inherited text keeps the trust `approved`; the rest of ADR 0153 (approval only by a person, an agent never replaces approved text) is unchanged.
- **How the main project is found.** Only through the placement of the project (`parent`), never through a name (ADR 0256 point 7). A project without a main project, and a stand-alone Git sub project, inherits nothing.
- **Room.** The inherited text takes at most one third of the budget and of the number of documents (`INHERITED_SHARE`); the own text of the sub project gets the rest, so neither side pushes the other out. The number of documents is a third rounded down, but at least one if the limit is 2 or more, and the own text always keeps at least one.
- **MCP.** No new tool (the tool list is already large, ADR 0241). `get_instructions`, `get_context` and the briefing of a sub project answer with an additional field `inherited` (`from`, `from_id`, `total`, `approved`, `cut`); it is left out if there is nothing to inherit. Order for the reader: own text, most specific scope first, then the inherited text.
- **Writing (package 2).** `write_instruction` gets `applies_to` (`project`, the default, or `sub_projects`) instead of a second `project` argument, because `project` already names the addressed project by id; with `sub_projects` the text is stored in the main project of the addressed project (found only through its placement, so an agent cannot aim at another project); the setting `instructions.agent_write` of the project that is written to applies, never the looser one of the other side. A write to a main project is always a proposal, also under `direct`, because it reaches every sub project.
- **Import and export (package 3).** `CLAUDE.md` at the root of a main project belongs to the main project, `<sub path>/CLAUDE.md` to the sub project; the path rules of ADR 0153 package 4 and ADR 0256 B2 apply.
- **Access** counts per main project as a whole (ADR 0256 B4); reading the main project from a sub project is read-only.

## Consequences

- No copies, no migration. A change in the main project holds for every sub project at once.
- A sub project that is kept after its main project was removed has no main project any more and no longer inherits.
- Limit: folder, module and symbol text of a main project does not reach the sub projects.

## Security review

A canary test: a proposal or an own text in the main project appears in no answer for a sub project; a text of a sub project never appears in the main project; a project outside the main project is never read.

## Work packages

1. Reading with inheritance: core, MCP answer, tests, `docs/mcp.md`, blueprint 10.4.
2. Writing with `project`, the setting per side, the proposal rule for the main project.
3. UI: the page of the main project ("For all sub projects"), the block "Inherited from main" in the sub project, the explorer chip, import and export per level, manual de and en.

## Addendum: package 2 (writing)

- `InstructionService::write_for_sub_projects` resolves the main project through the placement of the addressed project and then writes like any other write, under the setting of the **main** project (the setting of the sub project is not looked at). Without a main project, or for text that cannot be inherited (not `project` visibility, or not the `project` scope), the answer is the new code `INS-106`.
- Every agent write to a **main project** (a project with at least one sub project) is at most a proposal, also when `instructions.agent_write` is `direct` and also when the agent addresses the main project directly. A person writes approved text as always.
- The answer of `write_instruction` names the project the text was stored in (`project`).

## Addendum: package 3 (page)

- New command `instructions.inherited` (read, in `crates/screens`): says whether the project is a main project and gives the approved, person-written texts of its main project, found through the placement. The page "Instructions" shows them read-only in the block "Inherited from <main>" and adds a note on a main project. `instructions.list` is unchanged.
- Not built in this package, tracked in a GitHub issue: the chip in the explorer and import and export per level (`CLAUDE.md` at the root of a main project, `<sub path>/CLAUDE.md` for a sub project). Both only add views over what already works; the rule of this ADR holds without them.
