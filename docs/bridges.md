# Bridge rules (ADR 0126)

A bridge rule says that symbols of two languages share a contract that no indexer can see: a route
that a C# service offers and a TypeScript client calls, a key that a back end defines and a front
end reads, an event name that one side sends and the other handles, a command that one side starts
and the other implements.

Rules are written in the project file `.codeskimr.toml`, like the layers and the architecture rules.
CodeSkimr reads and checks the rules (package 1), works out the links they make (package 2) and keeps
them in memory per snapshot. `find_usages` and `impact_of_change` show them in the field `via_bridge`
(package 3; MCP and the console, `docs/mcp.md`). The tool `get_bridges` lists the rules with their links (package 4). The screen and REST follow in the next packages. The usages screen (`usages.query`) and the view "Change" (`scans.impact`) list the bridge uses under the hits of the scan, marked "via bridge" and counted apart from the sure and the probable ones (`docs/ui.md`).

```toml
[bridges]
max_links = 500   # the most places one rule may link (default)

[[bridges.rule]]
name = "orders"
kind = "route"                    # route, key, name or command
contract = "GET /api/orders/{id}"  # in words, shown on the screen
reason = "the web client reads an order"   # optional

[bridges.rule.provider]           # the symbols that offer the contract
language = "csharp"
symbols = ["Orders.Get*"]

[bridges.rule.consumer]           # the symbols that use it
language = "typescript"
paths = ["web/**"]
```

## Rules for a rule

- `name` is not empty and no other rule has it.
- `contract` is not empty.
- `provider` and `consumer` each name at least one of `language`, `paths` and `symbols`; a side
  without any of them would match every symbol. No pattern is empty.
- `paths` and `symbols` are globs (`*` for any run of characters, `?` for one character), matched as
  text. A rule never runs code and never uses a regular expression.
- Every condition a side has must hold for a symbol to belong to it.
- A broken rule is `CFG-101`; an unknown key is `CFG-103`. A rule that is not valid never lets the
  project file load half way.

## What a rule links

The pass takes the rules and the symbols of a scan (language, relative path, qualified name) and
makes, for every rule, a link from each symbol of the `consumer` side to each symbol of the
`provider` side. A symbol never links to itself. A rule whose sides hold no symbol links nothing.

If a rule would make more links than `bridges.max_links`, it makes none (the number of providers
times the number of consumers is the number of links). The rule then needs narrower patterns; this
keeps a wide pattern such as `*` from tying every symbol to every other one.

## When the links are worked out

The links are worked out the first time a bridge is asked for in a snapshot, from the symbols of that
snapshot (`BridgeSymbols` port), and kept in memory for the newest four snapshots (only the links, not
the symbols). Nothing is stored in the database and the scan is not touched (ADR 0126, point 3). A
change of the rules or a new snapshot makes the next question work them out again.

Details of the memory:

- The oldest entry in order of insertion is dropped first, not the one asked for least recently.
- There is no single flight. If two first questions for the same snapshot arrive at the same moment,
  both work the links out and the last result is kept; the answers are the same.
- While the links are worked out, the list of symbols of the snapshot is in memory once (id,
  language, path and qualified name per symbol, roughly 100 to 200 bytes each, so 100 to 200 MB for a
  snapshot of one million symbols). It is freed when the links are done; only the links stay.
- Measured cost (20 rules over one million symbols): 0.74 s, about 0.06 % of the 1170 s that a full
  scan of the largest test project takes, well below the budget of 5 % (ADR 0126, point 7).

A rule that is too wide carries the warning `CFG-107` and links nothing.

## Where to see the rules and their links

- Console: `codeskimr bridges [project] [--json]` lists every rule with its number of links and the
  first links (see `docs/cli.md`).
- REST: the read-only command `bridges.show` gives the same data (see `docs/server.md`).
- MCP: the tool `get_bridges` (see `docs/mcp.md`).

All three show the same answer; the UI page "Brücken" (`docs/ui.md`) shows the rules, their links and the suggestions, and writes rules through the dialog.

## Writing the rules from the UI

`bridges.preview` tries wanted rules over the newest scan without writing them, `bridges.set` writes
them into `.codeskimr.toml` (see `docs/server.md`). Both take the rules as a whole, so the screen
sends the full list; comments and the other tables of the file stay.

## Suggestions from `OpenAPI` files

`bridges.suggest` drafts a rule for every operation with an `operationId` in the `OpenAPI` files
(JSON or YAML, ADR 0132) of the project (`docs/server.md`). The draft names the symbols that the id suggests on both
sides, and leaves the two languages open: the user picks them, and only the saved rule links
anything (ADR 0126, point 5). Operations without an `operationId` are counted, not guessed.

`.proto` files are read as well: every `rpc` of a `service` becomes a draft of the kind `name` with
the contract `Service/Call`, in the same way as an operation of an `OpenAPI` file.

Route attributes in the code itself are read too (ADR 0130): `[HttpGet("/orders")]` in C#,
`@GetMapping("/orders")` in Java and Kotlin, `#[get("/orders")]` in Rust and `@app.get("/orders")`
in Python. The reader looks at the text only, not at the symbols of a scan, so it works before the
first scan. The draft of the kind `route` names the file, the language and the handler on the
provider side and leaves the consumer side empty, because only the user knows who calls the route.
Not read: a base path on a class, routes that name the method in an argument, TypeScript
decorators and frameworks outside the list. The Python shape can also match a decorator that is no
route (`@cache.get("k")`); a draft is only a proposal and links nothing until it is saved.

## Across the sub projects of a main project (ADR 0256)

A main project has no symbols of its own, so its rules live in its own project file and name the
sub project of each side in `project` (the folder of the sub project, such as `backend`, or `*`
for all of them; ADR 0268):

```toml
[[bridges.rule]]
name = "orders"
kind = "route"
contract = "GET /api/orders/{id}"

[bridges.rule.provider]
project = "backend"
language = "csharp"
symbols = ["Orders.Get*"]

[bridges.rule.consumer]
project = "web"
language = "typescript"
```

- `project` is looked up only among the folders of the sub projects of this main project, never
  among all projects of the program. The folder is used, not the name, so a rename of a sub project
  breaks no rule. The case does not matter. A side without it, or one that names something else,
  is `CFG-114`.
  The other conditions of a side work as inside one project; `project` alone does not make a side
  valid.
- The pass reads the newest snapshot of each sub project that a rule names, read-only, and stores
  nothing in the sub projects. A rescan of one sub project is enough to refresh the links.
- A link names the sub project and the snapshot of both ends. A sub project without a scan links
  nothing and is listed in `waiting` of the rule. When the newest scans of the named sub projects
  lie more than `projects.stale_hint` days apart (default 1), the answer is `stale` and names the
  oldest one (`oldest`), which is the one to scan again.
- `bridges.show`, `codeskimr bridges` and `get_bridges` answer for a main project this way. The
  links are worked out when asked, nothing is kept in memory yet.

### In the usages of a sub project (mock 109 C)

The usages of a symbol of a sub project also list the bridge links of the main project that reach
into another sub project: the row carries the chip "Sub project web", and a click on the name opens
the symbol in the explorer of that sub project. A switch "Bridges from other sub projects" in the
head of the bridge section hides them. They count in `bridged` and in the bridge hits of
`usages.query`; the field `project` of such a hit names the sub project, and its layer is empty
because the layers belong to the sub project it lies in. The links come from the newest scan of each
sub project (`MainViews`, kept in memory until one of them has a newer one or the rules change);
a main project whose rules cannot be read adds no links, the usages of the scan do not fail with it.

### The diagram of a main project (mock 109 B)

The bridges page of a main project opens on a diagram: the sub projects are boxes (name and age of
their newest scan), the links between them are bundled arrows from the consumer to the provider.
All arrows are equally slim; the number of links shows in the opacity against the arrow with the
most links (never below 40 %, so the weakest stays readable in all three themes). The label counts
the links by kind ("12 routes · 5 names"); the heaviest arrow lies on top and no number is hidden.
A click on an arrow, or Enter on it, fills the table of links below with the links of that pair; a
second click on it, or a click on the empty drawing, lets go of the choice. The arrows come from the field `flows` of the
report (`bridges.show`, MCP `get_bridges`): per rule and pair of sub projects the number of links;
links inside one sub project are not counted. The report holds the first five links of each pair of sub projects per rule, so every
arrow has links for the table; the count in its head is the full number. The mock's switch "count tests" is not built: the report does not
know which symbols are tests.
