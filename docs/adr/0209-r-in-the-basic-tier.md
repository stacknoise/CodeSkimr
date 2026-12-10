# 0209 – R in the basic tier

Status: proposed (decision of the product owner of 2026-12-10, card "R als neues Basis-Pack": R is added in the pattern of Dart, ADR 0175; this ADR is presented to him as a card)

## Context

The product owner asked about further languages on 2026-12-10 (Objective-C, R, Swift, PHP, Ruby) and chose R as the next one. ADR 0011 defines the tiers, ADR 0020 how basic-tier grammars are compiled in. R has a maintained Tree-sitter grammar on crates.io.

R has no declaration for a function: `f <- function(x) ...` assigns a function value to a name. Classes are created by calls (`R6Class`, `setRefClass`, `setClass`) and their methods are entries of lists in the arguments.

## Options

1. `tree-sitter-r` 1.3.0 (`r-lib/tree-sitter-r`, MIT), uses `tree-sitter-language` and works with the workspace's `tree-sitter` 0.27 (chosen). It names the operator of an assignment as a field, so a query can tell `<-` from `->`.
2. Vendor a grammar like ABAP (ADR 0113). Rejected: a maintained crate exists.

## Decision

1. **R is a basic-tier language** (`languages/r/`, `tier = "basic"`), loaded on first use (ADR 0020, 0059). Extensions `.r` and `.R`; project files `DESCRIPTION` and `renv.lock`; test files `tests/`, `test-*.R`, `test_*.R`.
2. **New dependency** `tree-sitter-r` 1.3 (MIT, cc build, optional behind `basic-grammars`); one grammar constant and one line in `grammar.rs`, as ADR 0020 prescribes.
3. **Mapping.** A name assigned a function with `<-`, `=` or `<<-` (also `\(x)`, also inside a function) is a `function`; S3 methods are functions with their dotted name. `Name <- R6Class(...)`, `setRefClass(...)` and `setClass(...)` are `class`es, the last two also as a bare call; the functions in the `public`, `private`, `active` (R6) and `methods` (reference class) lists are `method`s of that class. `setGeneric("f", ...)` is a `function`, `setMethod("f", "C", ...)` a `method` of `C` (the second argument is the owner, ADR 0042). Everything that the code does not name in a recognisable form is no symbol: values, `assign()`, `->`, names in quotes or backticks. The separator is `::` (a dot belongs to R names). R has no visibility keywords; symbols carry none.
4. **Metrics:** comments and decision points (`if`, `for`, `while`, `repeat`, `&&`, `||`); no Halstead counts, so no MI. The vectorised `&` and `|` are no branches.
5. **References:** calls by name; `pkg::f(x)` and `obj$f(x)` count with the name `f`. Calls through `do.call("f", ...)`, `match.fun` or `Reduce(f, ...)` are not seen.
6. **Corpus:** `r-lib/cli` (MIT), `R/`, 74 files. The 667 functions were checked against an independent count with the parser of R itself (`parse()`, R 4.3.3): 667 of 667. R6, reference and S4 classes are not in that corpus; they are covered by the golden sample `languages/r/tests/sample.r`, written for this repository.

## Consequences

- Level 1 only: no indexer, so references are by name. Imports (`library()`, `pkg::`) are not yet modules, and `NAMESPACE` exports are not read.
- **Full tier is a work package of its own.** It needs: roxygen comments as documentation, `NAMESPACE` for export and visibility, `source()` and package-wide visibility for the resolution, `R6` inheritance (`inherit =`) and S4 `contains` as references, Halstead and cognitive complexity, and a level 2 indexer (none exists that is mature; the R language server would have to be examined first).
- Code in `.Rmd` and `.qmd` documents is not scanned.
