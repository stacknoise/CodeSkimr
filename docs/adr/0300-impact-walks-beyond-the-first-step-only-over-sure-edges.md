# 0300 – The impact walk goes beyond the first step only over sure edges

Status: accepted (decision card of the product owner on 2026-12-26, option "only over sure edges"; issue #2149). Labelled `blueprint-change`: it changes what `impact_of_change` and the affected files of `get_context` count.

## Context

`impact_of_change` walks the references backwards, `mcp.max_depth` steps deep. At level 1 a member access whose receiver has no known type (`copier.state()`, `props.place(...)`) is looked up by the name alone and kept as `probable` for every symbol of that name (ADR 0084). That is right for one step: the caller wants to see every place that may use the symbol. It is wrong for the walk: a `probable` edge of step 1 leads to a symbol that may have nothing to do with the changed one, and the next steps then walk from that symbol.

Measured on this repository (TypeScript, level 2 not run, newest main): the function `stageState` has 4 direct callers, and `impact_of_change` reported 647 symbols; its step 1 holds 8 symbols (among them a local function named `state`), and names like `state`, `label` or `share` are used as members in dozens of components. After the bare names of local functions were no longer taken for symbols of other functions (this change, issue #2149), the answer still has 350 symbols, 342 of them at step 2 or deeper and reached over `probable` edges.

With level 2 (checked) the problem does not exist: every edge is exact. It hits level-1 projects, which is the usual state of a project that nobody has run level 2 for.

## Options

1. **Walk only over sure edges (recommended).** A step may go on from a symbol only if the edge that reached it is `certain` or verified by level 2. A symbol that is reached over a `probable` edge is still listed, at its depth, marked `verified: false`, but the walk does not start from it. The answer gets `probable_end`: how many of the listed symbols the walk did not go on from, so a caller sees that more may be behind them. Recall at step 1 stays complete; beyond step 1 the answer is exact in what it follows.
2. **Walk as before, count apart.** The walk is unchanged. The answer adds `total_sure`: the number of symbols that a walk over sure edges alone reaches. Nothing is lost, the caller can tell noise from signal, but the totals stay large and the list still starts with the nearest, so a quick reader sees 350 where 4 would be right.
3. **Leave it to level 2.** No change to the walk; the hint of ADR 0234 says that unchecked answers are guesses. The least work, the same large answer.

## Decision (option 1)

1. `ReverseIndex::reached_sure` (the walk of `impact_of_change` and of the affected files of `get_context`; `reached` and the walks of usages, dependencies and `find_tests` are unchanged) goes on from a symbol only when the edge that reached it is not `probable` (confidence `certain`, or `verified`). The first step is unchanged.
2. `ImpactAnswer` of `impact_of_change` says `probable_end` (a number); `docs/mcp.md` explains it. The affected files of `get_context` use the same walk and carry no extra field.
3. Test-reach (`find_tests`) is not touched: it asks for reachability and needs recall.
4. No migration, no new setting.

## Consequences

- Answers for level-1 projects get short and exact in what they claim; what they cannot follow is counted, not hidden.
- A symbol that a probable edge reached first and a sure edge in the same step is followed; one that only probable edges reach stops, even if a sure edge would reach it in a later step (the walk reaches each symbol once, in its nearest step).
- A chain of real callers that goes over one `probable` edge is cut at that edge: its further callers are not listed. `probable_end` names that, and level 2 closes it.
- The numbers of the earlier measurements (impact totals of level-1 projects) change; they are measurements of the old walk.
- Measured after the change on the same repository and symbol: 47 symbols instead of 350 (647 before the local functions were left out of the name lookup), 15 of them marked by `probable_end`.
