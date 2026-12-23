# Bridges

![The screen "Bridges"](../../screenshots/bridges/bridges-petrol.png)

A bridge says that symbols of two languages share a contract that no indexer can see. Examples:

- a route that a C# service offers and a TypeScript client calls,
- a key that a back end defines and a front end reads,
- an event name that one side sends and the other handles,
- a command that one side starts and the other implements.

Without a bridge CodeSkimr shows no link between the two sides. With one, the screen "Usages", the view "Change" and `find_usages` and `impact_of_change` of the MCP server show it (field `via_bridge`), each time marked "via bridge".

A bridge is **declared**, never checked: CodeSkimr does not look into the code to see whether the contract really holds. It links the symbols that your rule describes and nothing else.

## The screen "Bridges"

The screen lists the rules that describe links between languages, and the links they produce.

### How to open

The item **Bridges** in the left bar opens the screen for the active project. It needs a scanned project; before the first scan it says so. For a Git project the button writes into the local project file of CodeSkimr, not into the repository. While a scan runs, what the screen shows belongs to the scan before; "Accept" is off until it is done.

### Layout

The tab **Rules** has a card per rule: its name, the kind (route, key, name or command), the number of links, the contract in words, the provider side (who offers the contract) and the consumer side (who uses it), and the buttons **Change** and **Delete**. A rule that would link more places than the limit `bridges.max_links` (500 by default) is marked "too wide, links nothing"; make one side more precise.

The tab **Links** is a table of what the rules link: rule, kind, consumer, provider, their files, contract and source. It sorts by every column and every column has a handle for its width. A click on the **name** of a symbol shows it in the explorer; a click elsewhere in the row does nothing. The table shows a sample per rule; the foot says how many of all links are shown.

**Where bridges are used, and where not**

A saved rule is used in these places:

- the tab **Links** of this screen;
- the screen **Usages** (from the explorer with `U`): its own section "Places via bridge rules" below the hit list and a chip "Via bridge" with the number in the header. The rows carry the kind "bridge" and the state "declared"; they have no line number and no certainty, because no scan found them in the code. A click on the symbol name jumps to the explorer, as in every list. The numbers "sure" and "probable" do not change; the side panel names the places via bridges in addition;
- the view **Change**: when a removed or changed symbol has users over a bridge, the tile "not touched" counts them apart ("+ n via bridge"), the table row says "n open via bridge", and the detail on the right has a block of its own with the mark "via bridge". "Only with open places" counts them: a symbol whose only open place runs over a bridge stays in the list. The comparison of the metrics is not affected;
- the MCP tools `find_usages` and `impact_of_change`, which list the links apart from the normal usages in the field `via_bridge` (every entry is marked `declared`, never `certain` or `verified`), `impact_of_diff` (fields `bridged` and `usages_bridged`) and `get_bridges`;
- the console command `codeskimr bridges` and the REST command `bridges.show`.

Everywhere a bridge is declared, never checked, and counted **apart** from the sure and the probable usages. Bridges are **not** used in the checks of the rules (architecture rules, layers and the screen "Conventions"); a bridge changes none of their results. The links are worked out when they are first asked for after a scan, and kept in memory only; they are not stored in the database.

### Controls

![The dialog for a bridge rule](../../screenshots/bridges/bridges-dialog-petrol.png)

**Add rule** opens a dialog with the name, the kind, the contract, a reason (free text) and, for each side, a language, files and symbols.

- One pattern per line: `*` for any run of characters, `?` for one character. Nothing is run as code or read as a regular expression.
- Every condition a side has must hold for a symbol to belong to it, and each side needs at least one.
- A moment after your last key the dialog shows a preview: how many links the rule would make and the limit, or that it would be too wide.
- **Save** is off, with the reason, while the name, the contract or a condition is missing or the name is taken.

Saving writes the rule as `[[bridges.rule]]` into `.codeskimr.toml` of the project, so everyone who gets the project from Git has it; comments and other tables of the file stay. Deleting asks first and removes the rule from the file.

Under the rules the screen offers suggestions that you open as a new rule with **Accept**: see [Suggestions](#suggestions).

### What you can read

| Question                                        | Answer                                                                                                      |
| ----------------------------------------------- | ----------------------------------------------------------------------------------------------------------- |
| Which contracts between languages are declared? | The tab **Rules**: one card per rule with kind, contract and the sides of the provider and the consumer.    |
| Which symbols does a rule link?                 | The tab **Links**: rule, kind, consumer, provider, their files, contract and source.                        |
| Where does a bridge take effect?                | On the screen "Usages", in the view "Change", in `find_usages` and `impact_of_change` (field `via_bridge`). |
| How certain is such a link?                     | It is declared, never checked, and counted apart from the certain and probable usages.                      |

### Example

Your C# service offers the route `/orders`, and a TypeScript client calls it. No indexer sees this connection, so the symbol `OrdersController.List` shows no usage from the client.

1. Under the rules the screen lists suggestions; one finds the attribute `[HttpGet("/orders")]` in the code. **Accept** opens it as a new rule.
2. You choose the consumer side: language TypeScript, files `web/src/api/*`. Only you know who calls the route.
3. After saving, the tab "Links" shows the pairs, and the screen "Usages" of `OrdersController.List` has a section "Places over bridge rules" with the callers from the client. They are marked "declared" because they rest on your rule and not on a find in the code.

## Bridges of a main project

For a main project, bridges connect the sub projects with each other: the back end offers a route, the web project calls it. It is the only function that works across sub projects. The rules live in the project file of the main project, and each side of a rule names the sub project it looks in, or `*` for all of them.

### How to open

**Bridges** in the left bar, with the main project as the active project. The page opens on the tab **Diagram**.

### Layout

The tabs are **Diagram**, **Rules** and **Links**. The newest scan of each sub project is always read; a sub project without a scan waits, and the rule says which one.

### Controls

- In the **diagram** the sub projects are boxes with their name and the age of their scan. The links are arrows from the consumer to the provider; all arrows are equally slim and the number of links shows in the opacity (the arrow with the most links is fully opaque, the others are fainter in proportion), the label counts them by kind ("12 routes · 5 names"). Where no arrow runs, no rule connects the two sub projects. A click on an arrow (or `Enter`) fills the table below with its links; at first the arrow with the most links is chosen. A second click on the chosen arrow, or a click on the empty area, lets go of the choice.
- The dialog of a rule has a field "Sub project" for each side (all names alphabetical, "all" in front). A rule cannot be saved before both sides name one. The file holds the folder of the sub project (`project = "backend"`), not its name, so renaming a sub project breaks no rule. If you write a wrong sub project into the file by hand, the page reports `CFG-114`, lists the rules without links and lets you correct them in the dialog.
- If the last scans of the named sub projects lie further apart than the setting `projects.stale_hint` (default: one day), a notice above the rules warns and names the oldest sub project; its button scans it again.
- A click on the name of a symbol in a table opens it in the explorer of its sub project.
- On the **Usages** page of a symbol of a sub project, the links into other sub projects stand in the section "Places via bridge rules" with the addition "Sub project web". The switch "Bridges from other sub projects" hides them; a click on the name opens the symbol in the other sub project.

### What you can read

| Question                                          | Answer                                                                                        |
| ------------------------------------------------- | --------------------------------------------------------------------------------------------- |
| Which sub projects depend on each other?          | The diagram: an arrow from the consumer to the provider, more opaque for more links.              |
| What connects web with backend?                   | The table under the diagram after a click on the arrow: rule, provider, consumer, kind.       |
| Why is a link missing?                            | The rule names the sub projects that have no scan yet; a notice shows scans that are too old. |
| Where does the bridge of another sub project act? | In the usages: rows with the addition "Sub project …", which can be switched off.             |

### Example

The main project `shop` has the sub projects `backend`, `web` and `mobile`. A rule "orders" says: provider `backend` (symbols `Orders.Get*`), consumer `*`.

1. On the diagram, arrows run from `web` and from `mobile` to `backend`; the one from `web` is more opaque because `web` calls more routes.
2. A click on the arrow from `web` fills the table with the pairs, for example `OrdersController.List` and `src/api/orders.ts`.
3. In the usages of `OrdersController.List` in the sub project `backend` there is a row "Sub project web"; a click on the name opens the call site in the explorer of `web`.

### Limits

- The main project has no layers and no symbols of its own; the rules of other pages (layers, conventions) apply per sub project.
- The diagram does not draw links inside one sub project; they stand on the page of that sub project.
- The table shows a sample per rule; the number in its head is the full count.
- The diagram counts all links, including those of test code.

## Suggestions

Under the rules the screen lists **suggestions from the files of the project**, found before any scan:

- `OpenAPI` files (JSON or YAML): every operation with an `operationId`;
- `.proto` files: every `rpc` of a `service`;
- route attributes in the code: `[HttpGet("/orders")]` in C#, `@GetMapping("/orders")` in Java and Kotlin, `#[get("/orders")]` in Rust and `@app.get("/orders")` in Python.

**Accept** opens a suggestion as a new rule; you still choose the languages and, for routes, the consumer side, because only you know who calls the route. Nothing links before you save. A suggestion is only a proposal, and the Python shape can also match a decorator that is no route.

- If the search reached a limit, a line says that more files may be missing.
- Files that are too big or nested too deep are not read; a second line gives their number, so you know why no suggestion appears for them.
- Source files in an older encoding (such as Windows-1252) are still read.

### How a suggestion comes about

- **Only text is read.** CodeSkimr looks at the files in the project folder as they are now; no scan and no guessing about what the code does. For a Git project CodeSkimr reads the copy it keeps in its own data folder.
- **Which files.** `OpenAPI` files are those whose name starts with `openapi` or `swagger` and ends in `.json`, `.yaml` or `.yml`; every `.proto` file counts. Source files are searched for route attributes (up to 200 files; a file over 512 KB is skipped). The search goes up to 6 folders deep, takes up to 20 `OpenAPI` files and 20 `.proto` files, and skips `.git`, `.claude`, `node_modules`, `target`, `dist`, `build` and `vendor`; the search for route attributes also skips the folders of `scan.excluded_folders`.
- **When a suggestion appears.** An `OpenAPI` operation gives one only if it has an `operationId`; operations without one are counted, not guessed. A `service` call in a `.proto` file gives one. A route attribute gives one if the next declaration has a name. The same `operationId` twice gives one suggestion.
- **What it contains.** The kind is `route` (for `.proto` files `name`) and the contract is the method and path, such as `GET /orders/{id}`. The name is `openapi-` or `proto-` plus the id. For `OpenAPI` and `.proto` the two sides get the symbol names the id suggests (`getOrder`, `GetOrder`, as written, first letter up, first letter down); for a route attribute the provider side is the file, language and handler, and the consumer side is empty. No language is chosen, and no suggestion links anything.
- **What is left out.** A suggestion whose name a rule of the project already has is hidden. If a limit above was reached, the line "the search reached a limit" says so.

## On the console and for agents

The same answer comes from the MCP tool `get_bridges` and the console; rules can also be written in the file by hand.
