# Bridge rules (ADR 0126)

A bridge rule says that symbols of two languages share a contract that no indexer can see: a route
that a C# service offers and a TypeScript client calls, a key that a back end defines and a front
end reads, an event name that one side sends and the other handles, a command that one side starts
and the other implements.

Rules are written in the project file `.codeskimr.toml`, like the layers and the architecture rules.
CodeSkimr reads and checks the rules (package 1) and can work out the links they make (package 2).
Storing the links and showing them in answers and on the screen follow in the next packages.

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
