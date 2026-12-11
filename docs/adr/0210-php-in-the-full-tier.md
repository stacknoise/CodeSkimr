# 0210 – PHP moves to the full tier, with scip-php as its level 2 indexer

Status: accepted (decision card of the product owner on 2026-12-10, option "Annehmen"). Label `blueprint-change` (blueprint 8.2 lists the full-tier languages, 17.2 names the corpora; ADR 0020 made PHP a basic-tier pack).

## Context

PHP is a basic-tier pack (`languages/php/`, ADR 0020): classes, interfaces, traits, enums, namespaces, functions and methods with spans, lines, decision points and calls by name. It has no members (properties, class constants, enum cases), no visibility, no documentation, no type uses, no inheritance edges, no imports and no corpus. The product owner asked on 2026-12-10 to bring PHP to the full tier (blueprint 8.2); Ruby is decided in its own ADR (0211).

What is easy in PHP: the grammar is mature, visibility is written as keywords (`public`, `protected`, `private`), namespaces and `use` imports are explicit, class names resolve statically, and PSR-4 maps a namespace to a folder through `composer.json`. What is hard: `$x->f()` and `$x->p` need the type of `$x` (level 2), names inside a namespace fall back to the global namespace for functions and constants, dynamic features (`$$name`, `$obj->$method()`, `new $class`, `call_user_func`, magic `__call` and `__get`) cannot be settled by any static tool, and files may hold HTML around the `<?php` tags.

Checked on 2026-12-10 in the cloud container (PHP 8.3.6, Composer 2.8):

- `scip-php` (davidrjenni/scip-php, MIT, written in PHP on `nikic/php-parser` 4) exists as tag `v0.0.2` of 2023-04-23. The repository is maintained (commits in 2026, Dockerfile, image on Docker Hub), but no release came after the second tag. Honest reading: a small indexer with one maintainer, not as established as scip-java or scip-typescript.
- It indexed `Seldaek/monolog` (125 files under `src`, MIT) in 1.9 s and wrote 2.6 MB: 225 documents, 3,740 definitions, 10,894 uses, property, method, constant and class symbols with full descriptors.
- It has requirements that decide the design: it must run in the root of the project; it needs `composer.json`, a **`composer.lock`** and an up-to-date `vendor/autoload.php`. Monolog does not commit a lock file (`"lock": false`), so the index failed until a lock was created with `composer update`. It cannot be added to the project as a dependency (`composer require davidrjenni/scip-php` fails: "Invalid scip-php vendor directory"); it runs from its own checkout (`git clone` and `composer install`) or from its Docker image. `php-parser` 4 reads PHP up to 8.3; newer syntax (8.4 property hooks) may not parse (to be measured).

## Options

1. Stay basic. Cheap, but a PHP class is a name without content.
2. **Full tier at level 1 plus scip-php at level 2, with the honest limits above** (chosen): the shape of Java, C# and Rust.
3. Level 1 only. Rejected: calls on variables are the bulk of PHP code, so without types most uses of methods and properties stay `probable`.
4. Write an own resolver on `nikic/php-parser`. Rejected: it would duplicate scip-php and drag PHP into the toolchain of the program.

## Decision

1. **Scope of the full tier (level 1).**
   - Kinds (existing kinds only): `namespace`, `class` (also `abstract`, `final`, `readonly`, anonymous classes are symbols of their enclosing callable), `interface`, `trait`, `enum`, `function`, `method`, `constructor` (`__construct`; promoted constructor parameters are `property` symbols), `property`, `constant` (class `const` and top-level `const NAME =`; `define('NAME', …)` with a literal name too), `enum_member` (`case`), `type_alias` is not used. Local variables and parameters are no symbols. Trait `use` inside a class is an `inherit`-like edge (see below); no new symbol kind.
   - Visibility: `public`, `protected`, `private` from the keyword, `public` when none is written (methods, constants, enum cases, interface members), `public` for top-level functions and classes; `var` is public. Pack data, not code.
   - Documentation: the docblock `/** … */` directly above the declaration (attributes in between are skipped, `doc_before_declaration`), first sentence as summary; `@deprecated` is kept as text.
   - References: `call` (functions, `Class::method()`, `new Class`), `type_use` (parameter, return and property types, `instanceof`, `catch`, attributes, `X::class`, union and nullable types), `inherit` (`extends`, `use Trait`), `implement` (`implements`), `read` and `write` (properties and constants by name, assignments, `++`, `--`), `import` (see 3). Calls on a variable are matched by name and stay `probable` at level 1.
   - Tests: PHPUnit as today (ADR 0141): `*Test.php`, `tests/` and classes that extend `TestCase`; methods named `test…` or marked `#[Test]` inside them.
   - Metrics and flow: `metrics.scm` with cognitive complexity, nesting, parameters and Halstead counts; `flow.scm` for the code explanation (ADR 0158): `if`, `elseif`, `foreach`, `for`, `while`, `switch`, `match`, `try`, `return`, `throw`, `yield`.
   - `[patterns] judged = true` (ADR 0185) once inherit, implement and type-use edges exist and the golden tests of the rules pass.
2. **Names.** The qualified name starts with the namespace and keeps the separator `\` of the existing pack (`Monolog\Handler\StreamHandler`, ADR 0020); `file_in_names = false` as for Java (ADR 0036). Files without namespace use the global namespace.
3. **Imports.** `use Foo\Bar;`, `use function`, `use const` and group uses are resolved by name to a project class, function or constant; where `composer.json` has a PSR-4 or PSR-0 `autoload` entry, the namespace prefix is also resolved to the folder, so a `use` of a class whose file is in the project is a dependency on that file. `require` and `include` with a string literal path are file imports (resolved relative to the file, then to the project root); a computed path (`__DIR__ . '/x.php'` is read as literal, a variable is not) stays out. Names of `vendor/` and of PHP's own classes are external. `vendor/` is skipped by default (already in the scan defaults; to be checked in package 2).
4. **Corpus and accuracy.**
   - Corpus `corpus/php`: `Seldaek/monolog` (MIT, commit `daf2f4f652e85687434322173714cb8968c35ef0` of 2026-12-10, `src/` only, 125 files, about 20k lines). It uses namespaces, interfaces, traits, enums, readonly and promoted properties, attributes, closures, `static` and `instanceof` heavily and is public and permissively licensed. The product owner has no public PHP repository (ADR 0011).
   - Independent check: `tools/accuracy/truth_php/` (a small PHP script on `nikic/php-parser` 5 with `NameResolver`, BSD-3-Clause, installed by Composer into `target/accuracy-cache`, pinned by `composer.lock` hashes; the pack uses Tree-sitter, so the two are independent). It lists declarations per file and the resolved static names (`new X`, `X::m()`, `X::C`, `extends`, `implements`, types, function calls to project functions). Symbols are compared by (kind group, file, name), like `truth_cpp.py`. Uses through a variable (`$x->f()`) cannot be checked by a parser alone; they are reported separately as "needs types" and are the share that level 2 settles.
   - Target as blueprint 17.2: **symbols ≥ 99 %** against php-parser; for references the recall of level 1 on the statically resolvable names is stated, together with the share of `probable`. **The switch of `tier` to `full` happens only if the symbol target is reached. If it is not, PHP stays a basic-tier language with approximate results**, stated in `docs/accuracy.md` and the manual (as Python, C# and Kotlin).
5. **Level 2: scip-php.** `[indexer]` in `languages/php/language.toml`: program `scip-php`, no arguments except the output (`--output` is not an option of 0.0.2: it writes `index.scip` into the working directory, so the runner's `output` file is read from there; to be checked in package 5, the alternative is a one-line wrapper script in the container image), tool check `scip-php --help` (0.0.2 has no `--version`; the pin is the git tag or the image digest), toolchain `php` (≥ 8.2) and `composer`. Installation stays with the user (ADR 0033 and the decision of 2026-11-17): the hint is `git clone --branch v0.0.2 https://github.com/davidrjenni/scip-php` and `composer install --no-dev` in it, then `scip-php` on the PATH, and says that the project needs `composer install` (with a lock file) first. CodeSkimr installs and downloads nothing and **does not run `composer`** on the project: a project without `vendor/` or `composer.lock` gets the hint "run `composer install`" and keeps level 1 (the reason code of ADR 0170 for too little material applies).
6. **Sandbox and network.** scip-php reads files and writes one index; it needs no network once `vendor/` exists, so the key `network = "off"` (PR #1585) is set and the container runs without network (ADR 0138). A Docker image with PHP, the pinned scip-php and a digest is a package of its own, published as the other images (the `ghcr.io` path decided with the egress proxy, ADR 0138); until it exists the container runtime reports "no image" for PHP and level 1 stays. Native runs are not sandboxed, as stated in the confirmation text. scip-php loads `vendor/autoload.php` of the project, which **runs project PHP code at start**: the confirmation text of PHP says so explicitly (composer autoload files, `files` entries), which is one more reason for the container.
7. **What level 2 adds.** Uses through variables (`$x->f()` with the inferred class of `$x`), properties, inherited members, interface and trait members, `static`/`self`/`parent`, and references across the project. Level 1 guesses that level 2 contradicts are dropped (ADR 0182). Dynamic features stay level 1 `probable`. How well scip-php infers types without PHPDoc is measured in package 5 against the manual sample of the corpus; the result is written to `docs/accuracy.md`, whatever it is.
8. **Measurement still to do on the product owner's machine** (listed in the PR, not a condition for the tier): Windows run of scip-php on monolog (PHP and Composer must be installed there), and the effect of PHP 8.4 syntax on the parser.

## Work packages (one PR each, in this order; package 1 is this ADR)

1. **ADR 0210** (this PR).
2. **Pack at level 1**: `symbols.scm`, `references.scm`, visibility, docs, golden tests, test code, imports (PSR-4). `tier` stays `basic`.
3. **Metrics and flow**: `metrics.scm`, `flow.scm`, golden tests, bench check (100k lines under 1 s).
4. **Reference tool and corpus**: `tools/accuracy/truth_php/`, `corpus/php`, counts, `docs/accuracy.md`; the switch of `tier` happens here if the target is reached.
5. **Level 2**: indexer entry, tool check, wrapper or output handling, memory entry `scip-php` in `config/default.toml`, `docs/level2-import.md`, numbers in `docs/accuracy.md`; the container image as a separate small PR.
6. **Manual and notes**: the manual (languages, indexers, install hint), README tier table. No internals and no ADR references in the manual.

## Consequences

- PHP gets members, visibility, documentation, type uses, inheritance and imports, and with scip-php certain references, if the target is reached; otherwise a documented approximation.
- One more indexer, and the least mature one so far (one tag from 2023, one maintainer). The ADR accepts it because it works on the corpus today and is replaceable: the interface is plain SCIP. If it breaks on a newer PHP, level 2 for PHP is reported unavailable, level 1 stays.
- It needs PHP, Composer, a lock file and an installed `vendor/`, which libraries often lack; the report names this reason.
- No new symbol kind, no new dependency of the program; the reference tool is PHP and runs only in the accuracy workflow, not in the product.
- Blueprint 8.2 and 17.2, the README, `docs/language-packs.md` and ADR 0020 (its PHP line) are amended in package 4 together with the switch of the tier.
- Ruby (ADR 0211) follows the same shape and is decided separately.

## Amendment of 2026-12-10: how level 2 was built

- `define('NAME', …)` is not read as a constant (decision 1 said "too"); only `const` declarations are. The accuracy figures count the same way.
- scip-php has neither `--version` nor an option for the place of its index. The pack therefore names `php` as the tool (PHP 8.2 or newer, checked as for every tool) and Composer as the toolchain, and runs a small script of the program (`tools/scip-php-run`, embedded like the ABAP script, ADR 0180): it checks `composer.json`, `composer.lock` and `vendor/autoload.php`, refuses a project that already holds an `index.scip`, runs `scip-php` (from the `PATH`, or the file named in `SCIP_PHP`) in the project folder and moves the index to the output path. A project that is not prepared ends as a hint ("nothing to index"), not as an error. The version of scip-php is not checked by the program; the install hint pins the tag `v0.0.2`.
- The index writes a property as `$name`; the importer matches such a descriptor name to the symbol without the dollar sign (without it, 31 % of the uses of monolog did not map).
- Not done here, as decided in the ADR: the container image (a separate package) and the key `network = "off"` (its PR is not in main yet). Until the image exists the container runtime reports no image for PHP; the confirmation text that every native run shows already says that the project's code runs on the computer.
