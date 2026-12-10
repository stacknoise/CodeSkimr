# 0211 – Ruby moves to the full tier

Status: proposed (card to the product owner; the work starts in parallel)

Label `blueprint-change` (blueprint 8.2 lists the full-tier languages, 17.2 names the corpora).

## Context

Ruby is a basic-tier pack since 1.0 (ADR 0020, WP-66): classes, modules, methods, spans, metrics and calls by name. The product owner asked on 2026-12-10 for Ruby to reach the full tier (blueprint 8.2: symbols including members, doc comments, references with scope-aware resolution, all metrics). The same path as for C and C++ (ADR 0174) applies: a full pack at level 1, a corpus with an independent count, a level 2 indexer where one exists, and the tier switches only when the measured agreement reaches 99 %.

## What is hard in Ruby (decides the design)

1. **No types, no declarations of members.** Attributes are made by calls (`attr_reader :a`), visibility by calls (`private`, `private def x`, `private :x`, `module_function`), mixins by calls (`include M`, `extend M`, `prepend M`), and `class << self` opens the singleton scope. The grammar sees all of this as plain method calls, so the pack must read these calls by name.
2. **Metaprogramming.** `define_method`, `method_missing`, `Struct.new`, `Class.new` and `send` create or reach names that no text shows. These stay out and are said so.
3. **Resolution needs types.** `a.run` can mean any class with `run`. Level 1 keeps every match and marks it unchecked (ADR 0033).
4. **Level 2 is `scip-ruby`** (Sourcegraph's Sorbet fork, gem `scip-ruby`). It is published for Linux x86_64 and macOS arm64 only (checked 2026-12-10: gem 0.5.1 `x86_64-linux`), so on Windows it runs in the container of ADR 0138 only. It is run as `bundle exec scip-ruby --index-file <out> …` and needs Bundler. Sorbet resolves a call only in code it can type: a file with `# typed: false` or no sigil is indexed shallowly. Rack-like code without signatures therefore gives definitions and constants well, method calls on untyped receivers badly.

## Decision

### 1. Scope of the full tier (level 1)

- **Symbol kinds** (existing kinds only): class, module (kind `namespace`, as now), method (`def`, `def self.x`, also in `class << self`), function (top-level `def`), constant (`NAME = value` in a class, module or file), field (`attr_reader`, `attr_writer` and `attr_accessor` give one field per name; `@x` assignments are not symbols), constructor (`initialize`, kind `constructor`), `Struct.new(:a, :b)` assigned to a constant is a class with fields.
- **Visibility.** `public`, `protected`, `private` from the section keyword (`private` alone), from `private def x`, `private :x, :y` and `private_constant :X`; `module_function` makes the methods that follow public. Default `public`; `initialize` is `private`.
- **Doc comments.** The run of `#` lines directly above the declaration, YARD tags kept in the text; `=begin`/`=end` blocks.
- **References** (names, the resolver decides): `call` (with receiver, without, safe navigation `&.`), `type_use` (a constant that is read: `Foo::Bar`, `Foo.new`, `rescue Foo`), `inherit` (`class A < B`), `implement` (`include`, `prepend`, `extend` of a module), `override` (a method with the name of an inherited one is found by the resolver, not marked in text), `read` and `write` (instance and class variables, constants, `attr` writers `self.a = 1`), `import` (`require_relative 'x'` to a file by relative path, `require 'x'` to a file below the folders `lib` or the folders named in the pack; gems stay external).
- **Metrics.** Cognitive complexity, nesting, Halstead counts (`metrics.scm`) and flow (`flow.scm`: `if`/`unless`/`case`/`while`/`until`/`for`/`begin-rescue-ensure`, `return`, `break`, `next`, `raise`) like Python.
- **Test code** stays as in ADR 0141 (Minitest, Test::Unit); RSpec files are test files by pattern; a `describe`/`it` block is no symbol.
- **Not promised** (said honestly in the UI and in `docs/accuracy.md`): names made by `define_method`, `Class.new`, `method_missing`, `send`, `instance_variable_get`, ERB and DSL blocks (Rake, Rails routes). Uses found through code that depends on a receiver type stay `probable`.

### 2. Corpus and accuracy

- Corpus `corpus/ruby`: `rack/rack` (MIT, `lib/`, pinned by commit, scanned without tests). The product owner has no Ruby project of his own (ADR 0011 prefers his own).
- **Independent count:** Ruby's own parser **Prism** (`require 'prism'`, part of Ruby 3.3), which is independent of Tree-sitter. `tools/accuracy/truth_ruby.rb` lists classes, modules, methods, constants and `attr_*` fields by kind group, file and name; `measure.py` compares like `truth_cpp.py`. Target as blueprint 17.2: at least 99 % of the names Prism sees. The tier switches to `full` only when this holds; otherwise Ruby stays basic and the number is published (as for C++ in ADR 0174 until 2026-12-05).
- Budget: 100k lines under 1 s stays; the new queries are benchmarked before merge.

### 3. Level 2 with `scip-ruby`

- `[indexer]` in `languages/ruby/language.toml`: tool `bundle` with toolchain `ruby`, program `scip-ruby` called as `bundle exec scip-ruby --index-file {output} …`; `--gem-metadata <name>@<version>` is derived from the project (gemspec) or set to `project@0`. CodeSkimr never installs anything (ADR 0033); `install_hint` says `gem install scip-ruby` and names the platforms.
- **Run only in the container on Windows.** The pack lists the platforms (`linux`, `macos`); on Windows the runner takes the container path of ADR 0138 (an image with Ruby, Bundler and `scip-ruby` in the registry of CodeSkimr, like the other indexers). Container work is a package of its own after the level 1 packages and follows the decision of ADR 0138; this ADR adds no new rule for it.
- `[indexer.symbol_kinds]` maps SCIP kinds (`Class`, `Module`, `Method`, `Constant`, `Field`) so that definitions level 1 does not know (for example from `Struct.new`) are created (ADR 0055).
- **Honesty.** Sorbet gives complete results only in typed code. Ruby goes into `ui.approximate_languages` (usages are marked as an approximation, like Python, C# and Kotlin) until a measurement against an independent reference reaches 99 %. No Ruby type checker other than Sorbet resolves calls, so there is no independent reference for uses; if none appears, Ruby stays in that list for good and the manual says why.

## Work packages (one PR each, in this order)

1. **ADR 0211** (this PR).
2. **Ruby pack to full, level 1:** `symbols.scm`, `references.scm`, visibility and doc rules, `language.toml`; golden tests; resolver support for `require`.
3. **Metrics and flow:** `metrics.scm`, `flow.scm`, golden tests.
4. **Corpus and acceptance:** `corpus/ruby`, `truth_ruby.rb`, measurement, `docs/accuracy.md`, `docs/language-packs.md`, blueprint 8.2 and 17.2, README, manual; switch of `tier = "full"` if the target is reached.
5. **Level 2:** `[indexer]` of the pack, `scip-ruby` mapping, test with a small SCIP index, measurement on rack with `scip-ruby`, container image (ADR 0138).

## Consequences

- No new dependency at level 1 (the grammar is compiled in already); `tree-sitter-ruby` leaves the feature `basic-grammars` when the tier switches (ADR 0020 amended as in ADR 0174). The size of both builds is measured in package 4.
- No new symbol kind. A kind that the corpus work shows to be missing (for example `attribute`) is a new ADR.
- Level 2 for Ruby needs Linux or macOS, or the container; the UI says so in the `level2.reason` of the language.
- The manual gets a Ruby row in the language table and an honest limits paragraph in package 4, without internal references.
