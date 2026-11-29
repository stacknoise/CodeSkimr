# Bridge rules (ADR 0126)

A bridge rule says that symbols of two languages share a contract that no indexer can see: a route
that a C# service offers and a TypeScript client calls, a key that a back end defines and a front
end reads, an event name that one side sends and the other handles, a command that one side starts
and the other implements.

Rules are written in the project file `.codeskimr.toml`, like the layers and the architecture rules.
This is the first package of the ADR: CodeSkimr reads and checks the rules. The pass that turns them
into references of the origin "bridge" follows in the next packages.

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
