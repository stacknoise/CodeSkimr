# 0205 – Sort cut lists on the server before the cut

Status: accepted (Anton, 10 December 2026: "the server sorts before the cut", then "accept" on the card of the same day). Label `blueprint-change`. Follow-up of ADR 0117 (filter on the server) and ADR 0157 (page state in the address).

## Context

A press on a table head sorts the rows the screen holds. For a list that the server cuts, these are only the first rows, so the sort shows the top of the cut list in a new order and not the top of all rows. Checked on 10 December 2026:

- **Conventions**: complete since #1532 (every finding is sent), the sort covers all of them.
- **Change** (symbols, impact, metrics): `compare.max_symbols` (200) per list; the filter runs on the server (ADR 0117), the sort in the browser on the first 200.
- **Statistics** (rankings): `STATS_LIMIT` (200) rows in the order of the ranking; the sort of the screen reorders these.
- **Patterns in the project** (places): cut with `left_out`, sorted in the browser.
- **MCP log** (1000 entries), **bridges** (links per rule, `max_links`), **notes board** (loaded in pages): the same pattern; to be checked one by one in the package.

## Decision

1. **One sort for the request.** A list that the server cuts takes the optional inputs `sort` (a column id from a fixed list per list) and `descending`. The server sorts the whole result first and cuts afterwards, as it filters first (ADR 0117). Without `sort` the order stays as it is.
2. **Same on every surface.** `scans.compare`, `scans.impact`, `stats.ranking`, `patterns.places` and the others take the same two inputs; the console gets `--sort COLUMN` and `--desc`; MCP tools that cut a list take them as well when they have a column order of their own (ADR 0092).
3. **Text order.** Text columns sort by Unicode collation of the language of the user interface, as the screen does now (`sortedBy`). The screen sends the language with the request; the server uses one collator (no new dependency if `icu_collator` is already in the lock file, else a justified one with the label `new-dependency`).
4. **Columns that exist only in the screen** (a text built from several fields, a translated reason) sort by a stable key of the server (the id of the reason, the pair of numbers); the order of the texts in the screen is made to match by sorting them alphabetically in the screen language on the server as well.
5. **The screen** sends the sort with the request, a short pause after the press is not needed (one call per press), and shows the rows in the order of the answer. The sort stays in the address (ADR 0157). While the answer is on its way the old rows stay, greyed out. The browser sort remains only for lists that the answer holds completely (`total` equals the rows held).
6. **Rules for the sort.** A column id not in the fixed list of the list is the error `API-101` (the same as an unknown cause in ADR 0117). Every sort ends with a stable second key (the place or the id), so equal values keep the same order from call to call. Console and MCP have no user interface language: they sort text by a fixed locale (`en`), the screen sends its own. `ORDER BY` is built only from a fixed list of statements per column, never from request text.
7. **Order of work.** One pull request per screen: Statistics and Change first, then Patterns, then the rest, each with a test that a column sort puts a row from beyond the old cut at the top.

## Consequences

- A sort shows the right top rows for every project size; the totals do not change.
- Statistics needs one statement per ranking and column (or an `ORDER BY` built from a fixed list, never from user text), checked in the storage tests with an index check so that budgets hold.
- A response in the order of the request means a call per press for cut lists; complete lists stay in the browser.
- Documentation: `docs/ui.md` (sort rules), `docs/cli.md` (`--sort`, `--desc`), the MCP tool descriptions.
