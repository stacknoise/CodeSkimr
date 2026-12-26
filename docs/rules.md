# Architecture rules (ADR 0104 to 0107)

The project file `.codeskimr.toml` may hold the table `rules` besides the layers. The rules read the certain references of the newest snapshot (not those of kind `test`, not those that match several symbols), so they see the state of the last snapshot.

```toml
[rules]
cycles = "deny"            # "off" (default) or "deny", see ADR 0105

[[rules.forbid]]           # ADR 0106: Shop.Reports must not use Shop.Checkout
from = "Shop.Reports"
to = "Shop.Checkout"
reason = "reports read the read model only"   # optional

[[rules.public_api]]       # ADR 0107: the inside of Shop.Data is for Shop.Data only
module = "Shop.Data"
internal = ["Shop.Data.Internal"]
```

A prefix equals a name or lies above it up to a separator (`.` or `::`), the same as for layers. A `forbid` rule whose two prefixes contain each other, and a `public_api` rule whose `internal` is empty or not below `module`, are refused with `CFG-101` on the key `rules`.

A violation is the symbol that refers and the symbol it must not reach, with every place of the reference. Its identity is the rule and the two names, never the line.

On the screen both names are links that show the symbol in the explorer (a type or member where the quick search would show it, a namespace as its row of the tree); in a ring every module of the way round is such a link. `rules.show` names the symbols (`from_symbol`, `to_symbol`, and `chain_symbols` for a ring: id and kind) of the newest snapshot; a name that scan does not know is shown as a link that is off, with the reason.

## What the rules did not check (ADR 0140)

Only certain references count. A reference whose target the resolver is not sure about (a name that matches several symbols, a name found by the last resort) is left out, because it would raise false alarms. That means "0 violations" may also mean "nothing was checked there". The answer therefore says how much it looked at:

- `checked`: the certain references the rules judged;
- `uncertain`: the references left out because they are `probable` (not those of kind `test`);
- `possible`: how many pairs of symbols among them would break a layer, `forbid` or `public_api` rule if they were certain.

- `narrowed` (ADR 0148): how many places name several candidate targets of which at least one is allowed by the rule. A name that fits a type of the own layer as well (a method of a protocol or interface that the caller declares) is most likely fine, so it is counted here and not as possible. This can hide a real violation whose call goes to the forbidden class while the name also fits an allowed one; the number makes that visible. Only a place whose every candidate breaks the rule is a possible violation.

The rules that have such pairs are listed again apart (`possible`, with the places), never counted as violations, never held and never part of the exit code. They are a hint where to look: level 2 (`docs/level2-import.md`) makes the references sure. The cycle rule has no possible list. `codeskimr rules` prints the counts in one line under the heading.

## The cycle rule

`cycles = "deny"` makes every ring of modules a violation (ADR 0105). A module is a node of the namespace graph of the scan, not collapsed; the detection is `find_cycles` of the module graph (ADR 0108). The rule is the first one in every answer, with the id `cycles`, and it is judged on the certain references only, like the others. A module and a module it holds (`pkg` and `pkg::parser`) are no ring: edges between them are left out of the search (ADR 0299). Names joined with `.` keep the old reading.

A violation is one ring, not one reference. It shows the way round the ring (`A → B → C → A`) starting with its weakest edge, the number of modules, and the weakest edge: the dependency with the fewest references, whose places (every reference from a symbol of the one module into the other) are the places of the violation. "Resolvable over 1 edge with 2 places" is a hint from the graph, not a promise; the compiler decides what can be moved. Its identity in the baseline is the sorted list of its modules (`from = "A,B,C"`, `to = ""`), so a ring that grows or shrinks by one module is a new violation.

## In the terminal and for agents

`codeskimr rules [--json]` and the MCP tool `check_rules` (`docs/cli.md`, `docs/mcp.md`) give the answer of the screen. The command exits with 1 only if there is a violation the baseline does not have, so a CI job runs `codeskimr scan .` and then `codeskimr rules`. A violation has the code `CHK-107`.

## Holding the state

`codeskimr_application::rules::Baseline` is the content of `.codeskimr-baseline.toml` (`held_on` and one entry with `rule`, `from` and `to` per held violation). A violation with an entry is known; one without is new. Entries whose violation is gone are reported as resolved. The file is meant to be committed.

**Updating the baseline** replaces the whole file with every violation of the newest snapshot, with today's date (UTC, `YYYY-MM-DD`) in `held_on`: the button "Update baseline" of the screen Rules, the command `rules.hold` (right to manage, like `unused.keep`) and `codeskimr rules --hold` do the same, so the console and the UI can do the same. Only a folder project has a place for the file; a Git project is refused with `PRJ-101`, a project without a scan with `MCP-203`. Entries whose violation is gone disappear this way, so the number of known violations only goes down.

## The layers

If at least one layer of the project has a `may_use`, the layer rule (`CHK-103`, ADR 0054) is the first rule of the screen, the command and the tool, with the id `layers`. A violation is one referring symbol and one symbol of a layer it may not use, with every place, so it can be held like the others. `codeskimr check` and `check_conventions` keep reporting `CHK-103` for the files they look at.

**Opening the project file.** The button "Open .codeskimr.toml" of the screen Rules opens the project file with the program that your system names for it (ADR 0111); a missing file is created empty first. It is for folder projects, needs the right to manage and starts a program on the machine of the one who clicks, so it exists on the local screen and is not a tool for agents. A link, a folder or an executable file in its place is refused with `CFG-102`, and on a machine without a local desktop session nothing is created (`APP-605`). The console has no counterpart: the file lies in the project folder, and the editor opens it.

## Agents change layers and rules (ADR 0188)

Besides the editors of the UI, an agent can change the layers and rules through the MCP tool `edit_architecture`, if a person allowed it for the project (`architecture.agent_write`: `off`, `strengthen` or `full`; the UI sets it). The tool shows a preview first and writes only with the digest of that preview. It writes the working folder and never commits: the agent commits the changed `.codeskimr.toml`. See `docs/mcp.md`.
