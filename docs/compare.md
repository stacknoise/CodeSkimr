# Comparison of two snapshots and impact (ADR 0097, work package 3)

One use case, `codeskimr_application::compare::ScanComparer`, compares two retained snapshots of a project and, if asked, lists the usages that the difference hits. The registry commands, the command line, the MCP tool `impact_of_diff` and the screen "Change" (work packages 4 and 5) only call it; they add no logic of their own.

## Where it lives

- `codeskimr_domain::compare_symbols` is the pure comparison. It takes the facts of the symbols of both snapshots (`SymbolFact`: id, kind, qualified name, signature, visibility, file, content hash) and returns a `Comparison` with the lists `added`, `removed`, `changed` and `moved`. It knows no database and no snapshot id.
- `codeskimr_application::ports::ComparisonSource` reads the facts and the naming rules of one retained snapshot (adapter: `codeskimr_storage`, see [storage](storage.md)).
- `codeskimr_application::compare::ScanComparer` chooses the two snapshots, checks that they can be compared, reads the facts, and adds the impact, the layer changes and the critical symbols. Its limits are `compare.max_symbols` and `compare.max_usages` of `config/default.toml`. `ScanComparer::compare_metrics` (ADR 0114) answers a second question with the same two snapshots: which objects got worse and which got better by their metrics. `codeskimr_domain::compare_metrics` pairs the objects by the key of the comparison and judges each metric against the thresholds of `MetricRules` (`compare.metric_*`, the rating bounds of `metrics.*`, `graph.risk_min_incoming` and the test folders of `conventions.test_folders`); the use case reads the facts through `ComparisonSource::metric_facts`, leaves out what the request does not ask for and sorts and cuts the two lists.

## Rules

- **Identity.** Two symbols are the same symbol when kind, qualified name and parameter types are equal (`signature_parameters`, ADR 0068). Only types, callables, properties, fields, constants, events and enum members take part; namespaces, modules, parameters and type aliases do not. Only symbols of origin level 1 (syntax) are compared; symbols that only level 2 delivers are not, so a scan with level 2 against one without reports no false change.
- **Classes.** A symbol only the target has is *added*, one only the base has is *removed*. A symbol in both is *changed* when the signature text differs (`signature`), the visibility differs (`visibility`, with the flag `narrowed`) or, if neither differs, the content hash differs (`content`). A constant or field whose signature differs only in its value, where the part in front of the `=` and a trailing `as const` are equal and both values are of the same kind (text, number, truth value, list or object with the same top-level keys), has the reason `value` (ADR 0225): its usages cannot break, so they are not on the checklist and only counted, as for `content`. Only a callable has parameter types in its key; the brackets in the initializer of a constant are no parameters. A symbol without a content hash can change by signature or visibility only.
- **Moved.** The same key in another file is *moved*, and it also carries its reasons if it changed on the way. A renamed symbol has another key, so it is *removed* and *added* (the content hash contains the name, so it cannot tie the two together); its usages come into the impact through *removed*. If one key occurs several times in one snapshot, the symbols are paired by file first; a single leftover on each side is a move, anything else stays removed and added.
- **Moved by name and shape (ADR 0225).** What the key leaves over is paired once more: a type or function that has the same kind, last name, parameter types and signature text exactly once among the removed and exactly once among the added symbols is a pair, and so are, over and over, the members and nested types of a paired type, by the name they have in the new home. A pair is *moved* with `by_shape: true` and carries its reasons if it changed on the way. A symbol that is not unique stays removed and added.
- **Changed parameter list (ADR 0247).** A callable whose parameters changed has another key. If, after the pairing above, exactly one callable of a kind and qualified name is left among the removed and exactly one among the added symbols, they are a pair: *changed* with the reason `signature` (*moved* with that reason if the file differs), not `by_shape`. Several candidates on one side stay removed and added.
- **Order.** Every list is ordered by file, qualified name and id, so the same two snapshots always give the same answer.

## Choosing the scans

`ComparisonRequest { project, base, target, more_targets, with_impact }`. Without `target` the newest snapshot is the target, without `base` the scan before the target is the base. Every scan is an entry of the history, also one that found nothing changed (ADR 0093, addendum of 2026-11-27); such entries share the snapshot they confirmed, so the two newest entries can name the same snapshot, and the comparison is then empty ("nothing changed"). A named snapshot stands for its newest entry; a base equal to the target stands for its oldest entry. The base snapshot must not be newer than the target snapshot.

| Code | When |
| --- | --- |
| `CMP-201` | a named scan is not retained, the project has fewer than two snapshots, or retention removed a scan while the comparison read it |
| `CMP-101` | the base snapshot is newer than the target snapshot |
| `CMP-301` | the two snapshots used other naming rules (retryable: a full scan makes them comparable); a scan without a record (written before ADR 0036) only matches another one without; the state of the `tsconfig.json` files does not count, because it changes which file an import names, not how a symbol is named (ADR 0146); the log line `naming_rules_differ` lists the parts that differ |

A comparison that was cut (see below) is not an error: the answer says it.

## Impact

A request may carry a `sort` (`ChangeSort`, ADR 0205): `Comparison::sorted` sorts the four lists by the column and `sorted_subjects` the symbols of the impact, both before the window cuts them; a sort by `usages` or `state` reads the usages of every symbol first, as `only_open` does. The change column sorts by the kind of change and its first reason, not by the translated label the screen shows.

With `with_impact` the use case lists, for every removed symbol and every symbol that changed in `signature` or `visibility`, the **direct** usages in the **base** snapshot (`UsageIndex::usages`, one step, tests included) with their confidence (sure or probable) and whether level 2 verified them (`verified`, ADR 0171). Every usage carries a status: *adapted* if the symbol that holds it is itself changed, moved or removed in the comparison, *not touched* otherwise. The *not touched* usages are the checklist (`SymbolImpact::not_touched`); `SymbolImpact::not_touched_probable` counts those among them that are only probable, which the screen shows apart from the sure ones (issue #978). Over the same symbols the use case also lists who uses them over a **bridge rule** (ADR 0126, `bridge_uses`): `SymbolImpact::bridged` holds the consumers of the bridge links in the base scan, cut to `compare.max_usages`, each with the rule, the contract and the status *adapted* or *not touched* (by the consumer symbol itself). They are declared by the project, not found in the scan, so they have no line and no confidence, are never counted as sure or probable, and `SymbolImpact::not_touched_bridged` counts the open ones apart. A symbol with an open bridge use stays in the list of `only_open`. A project file that cannot be read gives no bridge use instead of failing the comparison. A symbol that moved by name and shape and changed in nothing else is an impact subject too (cause `moved`): a usage whose holder uses the paired symbol in the target scan is *adapted*, the others stay on the checklist. Symbols changed in `content` or `value` only and added symbols have no usages listed: their usages cannot break by this change (a symbol changed in `content` only has just a count of its direct usages, `Impact::content_usages`, for information).

The checklist is exact to the symbol that holds the usage, not to the line: a usage in a method that changed for another reason counts as adapted. Only direct usages are known; calls by reflection, in strings or from other repositories are not seen, and every surface says so.

## Layers and critical symbols

- `ScanComparison::layers` lists the layer edges that break the declared layering (`new_violations`) or lie on a dependency cycle (`new_cycles`) in the target and not in the base. It compares the stored layer graph (`CodeIndex::layer_edges`) of both snapshots, edge by edge (from layer, to layer).
- `ScanComparison::critical` names the symbols with a critical mark (ADR 0068) that the difference removes, moves or changes, found by the same key as the mark.

## Level of attention (ADR 0291)

Every listed symbol of the answer has a level of attention for a person who reviews the change: `risk` is a list with `id`, `kind`, `qualified_name`, `cause` (`added`, `removed`, `changed`, `moved`), `level` (`high`, `medium`, `routine`) and `reasons`. A reason has a name, `hard` (it alone makes the symbol high) and a `count` where a number stands behind it. `codeskimr_domain::assess` makes the decision, the use case only gathers the facts the comparison already holds (`compare/risk.rs`).

- **High:** at least one hard reason. Hard are: a critical mark (`critical`), a new layer violation or cycle that touches the symbol (`layer_break`, not read per symbol yet) and a removed symbol or a changed signature or narrowed visibility with direct usages that no change adapted (`open_usages`, with the count).
- **Medium:** at least `compare.risk_soft_for_medium` soft reasons (default 2). Soft are many direct callers (`many_callers`, from `compare.risk_many_callers`, default 10), a noticeable rise of the complexity (`complexity`), a new finding of the convention check (`new_finding`), no test that reaches the symbol (`untested`) and a hotspot file (`hotspot`). Only `many_callers` is read yet; the others follow with the next packages.
- **Routine:** everything else. A change of the content or the value alone and a move without a change never rise above routine unless a hard reason holds.

Without the impact (`scans.compare`) the usages are not read, so only a critical mark can make a symbol high. No reason uses the name of an author (ADR 0263).

## Limits

`compare.max_symbols` (default 200) cuts each list of symbols and the list of symbols whose usages are read; `compare.max_usages` (default 50) cuts the usages per symbol. Every list is a `Listed<T>` with its `total`, so `is_cut()` tells that entries were left out and by how much. `ScanComparison::is_cut` says it for the whole answer. The critical symbols and the layer changes are not cut.

## The four ways in (work package 4)

All four call `ScanComparer` and print the same answer (`codeskimr_application::compare::ComparisonAnswer`, `"schema": 1`); only the language of `note` differs.

| Way in | Name | Impact |
|---|---|---|
| Registry command (REST, screen) | `scans.list`, `scans.compare`, `scans.impact`, `scans.impact_markdown` (`docs/server.md`) | `scans.compare` without, `scans.impact` with (a superset: it also holds the lists of `scans.compare`); `scans.impact_markdown` gives the text of `change --markdown` |
| Command line | `codeskimr scans`, `compare`, `change` (`docs/cli.md`) | `change` with; `change --markdown` for a comment on a pull request |
| MCP | `impact_of_diff` (`docs/mcp.md`) | with |

**Several targets (ADR 0278).** `more_targets` (`scans.compare` and `scans.impact` take it as `more_targets`, a list of snapshot ids) names further snapshots that form one target together with `target`. The use case builds a combined state that is never stored: every symbol that is in any of the snapshots, the one of the newest snapshot where several have it. Each of them must be newer than the base (`CMP-101`) and retained (`CMP-201`). `target` of the answer is the newest of them, and `in_between` lists the qualified names of the listed symbols that only an older of the chosen snapshots has. The layers are those of the newest target. A symbol of the base that only an older chosen snapshot has is neither removed nor in between: the combined state has it, so it counts as unchanged or changed. The `id` of a symbol that is in between belongs to the older snapshot that has it. The usages (`impact`) are read in the base snapshot as before; only a symbol that moved is looked up in the target snapshot it comes from (the one that has the new symbol), so the answer has `impact` with several targets too. The filter `only_in_between` (`scans.compare`, `scans.impact`; `--in-between` of `compare` and `change`; `in_between` of `impact_of_diff`) keeps only the symbols that an older of the chosen snapshots alone has, in the lists of the answer; it needs several targets (else `API-101`) and is applied together with the other filters before the lists are cut. `in_between_from` of the answer names for each of those symbols the newest chosen snapshot that has it (a map from the qualified name to a snapshot id; symbols of the newest target are not named). The request field `only_from` (`scans.compare`, `scans.impact`; a snapshot id, no counterpart in the CLI or MCP) keeps only the symbols whose target state comes from that snapshot, one of the targets (else `API-101`); a removed symbol has no target state, so it never passes. `scans.metrics` (and `compare --metrics`, `impact_of_diff` with `metrics`) takes `more_targets` too and compares the metrics of the combined state: an object of any chosen snapshot counts, the one of the newest snapshot wins.

The answer says what it does not see (`direct_usages_only`, `note_key` and `note`: "Only direct usages are known; reflection, strings and other repositories are not seen by the comparison") and says when it was cut (`total` and `is_cut` per list, `is_cut` for the whole). `base` and `target` name both snapshots. The `change --markdown` text is made from the same answer as `--json`: first line `<!-- codeskimr-change -->`, the numbers, the checklist of the usages that were not touched, new layer violations and cycles, critical symbols, a line if cut, and the note.

## Reading and locks

The use case reads the history, the naming rules and the facts of the two snapshots, the usages and the annotations. Every read is one short read transaction of its own; none is held while the next runs, so a running scan is never blocked. Snapshots are not changed once written (except by a level 2 import into the newest one), so the reads fit together; after the reads the use case asks the history once more and answers `CMP-201` if retention removed a scan in between.

## Two symbols side by side (ADR 0154)

The registered command `symbols.compare` (permission `read_source`) shows the code of two symbols, or of two places of a file, side by side. A side is a symbol of the newest scan (`{ "symbol": id }` or `{ "name": qualified name }`) or lines of a file (`{ "path", "first_line", "last_line" }`), because a finding of the convention check names a place. A place must lie in a file of the newest scan (otherwise `SRC-201`) and the lines must exist (otherwise `CMP-402`). The answer has per side the name, kind, language, path, lines, the colour runs and the measured values, then the rows of the difference (`equal`, `removed`, `added`, `changed`, each with the index of the line on the left and on the right), their counts and, for two symbols with stored fingerprints, the similarity in percent (the measure of `CHK-102`).

- The lines come from the project folder as it is now; a Git source is read from its clone and fails with `CMP-402` only if it has none, like it does for lines that do not exist.
- Both sides naming the same symbol or the same lines is `CMP-401`.
- The line comparison is a longest common subsequence in `codeskimr_domain::diff_lines`; a run of removed lines followed by added lines is paired line by line as `changed`. `ignore_whitespace` makes lines that differ only in white space equal.
- A side with more than `compare.max_lines` lines (default 2000, at most 10000: the line diff needs memory of lines times lines) is not compared line by line: `rows_skipped` is true and the code is shown without rows.
- The console counterpart and the screen follow in the next work packages of ADR 0154.
