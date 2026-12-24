# 0291 – A review guides a person through a change

Status: proposed (the product owner asked for the idea on 2026-12-24 and chose, on decision cards of the same day, the form "tab and working mode" (mocks 147 a and b) and "three levels with reasons" for the risk; on 2026-12-24 he asked for all three stages before 2.0). The number 0291 was checked against main and the open PRs on 2026-12-24 (0289 and 0290 belong to other work). The concept and the mocks 147 to 150 are in the project folder (`konzepte/entscheidungen/pruefung-aenderungen-konzept.md`, `mocks/pruefung/`).

## Context

Agents write code faster than a person can read it, so checking becomes the bottleneck. The view "Change" (ADR 0097, 0278) already gives the set of changed symbols, their usages, the layer changes, the critical symbols and the metrics. It breaks at four places: the lists have no order of importance, nothing remembers what the person has already looked at, the reasons for attention (rule breaks, open usages, missing tests, hotspots, marks) lie on different screens, and a finding cannot be handed back to the agent.

## Decision

1. **A review is a name, a scope and a state per item.** The scope is a base snapshot and one or more target snapshots, as in ADR 0278. An item is a symbol, or a file for changes that have no symbol (workflows, settings, lock files). The unit never is a line or a snapshot id.
2. **Risk has three levels with reasons, no score.**
   - *High* if at least one hard reason holds: the symbol has a critical mark (ADR 0068); a new layer violation or cycle touches an edge of the symbol; a public signature changed, the visibility narrowed, or the symbol was removed, and usages were not adapted.
   - *Medium* if two or more soft reasons hold: many direct callers or part of the public interface, complexity risen noticeably or over its limit, a new finding of the convention check, no test reaches the symbol, the file is a hotspot (ADR 0194).
   - *Routine* otherwise. Content-only changes with equal signature that tests reach, moves without a change of content and generated files (`explain.ai.review_generated_*`) never count towards medium.
   - Inside a level the number of direct usages sorts. Every item lists its reasons with the number behind each; no reason uses the name of an author (ADR 0263). The thresholds are settings of the group `review` (default and per project), not literals in the code.
   - Files without symbols get their level from path rules in the same settings.
3. **"Changed again" is found by the hash of the symbol.** Ticking an item stores the content hash (token stream without white space and comments, as for the critical marks) and the signature hash of the target state. After every scan each ticked item is compared: equal stays checked; different loses the tick and is marked "changed again" with the reason (content or signature); a symbol that no longer exists is marked "gone" (a rename is removed plus added, as in the comparison). Files use the file hash of `file_trend`. The key of a symbol is kind, qualified name and parameter types, as for annotations.
4. **Storage** is two new tables in the project database, not tied to a snapshot, so retention and manual deleting of snapshots do not touch them: `review` (project, name, base and target as snapshot id plus release name or commit, created, state) and `review_item` (review, key, state `open`/`checked`/`later`, time, hashes, note), with a column `author` for the team server. A file in the scanned repository is rejected (the repository is untrusted and is not changed). Reviews are deleted by hand or with the project.
5. **Permission and ways in.** Reading needs `read`, changing needs the existing permission `annotate`. Registry commands `review.*` (REST, console, screen), MCP `get_review` (read only: open items by level; counted in the list limit of the tool list, ADR 0279 and the 70000 characters). The level and the reasons also appear in the answer of `scans.impact`, `change --markdown`, `impact_of_diff` and `verify_change`.
6. **Back to the agent.** "Task for the agent" creates an annotation of kind `task` (ADR 0068) on the symbol; an agent finds it with `list_annotations`. The prompt `review_diff` names the open items of level high first.
7. **UI** builds on the view "Change": a fourth tab "Review" with the same head, selection and filters (overview by layer, the five points that stand out, list in review order, groups checkable, mock 147 a) and a working mode with the queue left and one symbol right, Enter ticks and goes on (mock 147 b). The reasons open as an explanation (mock 148). "Changed again" shows as banner, pill and filter (mock 149 a); the working mode puts such items first (mock 149 b). The scope is chosen as in mock 150: since a release (only if the project has releases, ADR 0290), since my last review, or chosen snapshots. The old code next to the new one is shown only for Git projects, because snapshots hold no source text (blueprint 6.2) and the clone has the commit of the snapshot.
8. **Delivery in three stages, each usable on main:** stage 0 level and reasons in the answers and in the view (no migration); stage 1 the tables, ticks, "changed again", progress, files, `review.*`, `get_review`; stage 2 working mode, code difference, saved reviews, scope "since a release", task for the agent.
9. New errors get their own group `RVW`, registered with the package that uses them (blueprint 11.6). No new dependency.

## Consequences

- Stage 0 changes the answer of the comparison (new fields), not the schema, so no full scan is needed.
- The review state hangs on the qualified name. A change of naming rules (ADR 0287, 0288 for Rust, C++ and Ruby) makes the keys differ; an item then is "gone" and its replacement is new and open. The packages of those ADRs and stage 1 must be ordered so that no tick is lost silently; the migration of the naming rules is announced in the notes of the release.
- The hash sees the symbol only, not what it calls. A changed callee leaves the item checked. The Impact tab shows it; a soft hint "surroundings changed" is a later option.
- The MCP list is near its limit; `get_review` is short and replaces no tool.
- The order of the migration number is agreed with the other open work when stage 1 starts.
