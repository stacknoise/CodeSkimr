# 0129 – ABAP constants: groups of declarations and bare names of the same file

Status: accepted with the merge of this pull request (decision card of the product owner on 2026-11-29; follow-up of issue #914 and of pull request #906). Labelled `blueprint-change`.

## Context

Pull request #906 gave the ABAP pack the symbol kind `constant` (`CONSTANTS`) and the read `cls=>name`. Two gaps were left on purpose (issue #914):

1. **A bare name inside the own class.** `gc_max` without `cls=>` is the usual way to use a constant in the class that declares it. The grammar is flat: keywords (`IF`, `TYPE`, `VALUE`) are `identifier` nodes like every name, so a query cannot tell a use from a keyword. Without the use, statistics and the list "without usage" show the constant as unused although the class uses it.
2. **Components of a structure.** `CONSTANTS: BEGIN OF c_style, width TYPE i VALUE 1, END OF c_style.` is a flat list of entries. The entries `BEGIN OF c_style` and `END OF c_style` are no constants, and the component `width` is written as `c_style-width`, not as `width`. A constant named `width` finds wrong hits in "Does this exist already?" and in the usages.

Both need what a Tree-sitter query cannot say: the nesting (which entries lie between `BEGIN OF` and `END OF`, also across statements) and the names that the same file declares.

## Options

1. **Only document the gaps.** No code; the lists stay wrong for every ABAP project that uses structures or bare names.
2. **ABAP code in the core.** The adapter knows `BEGIN OF` and `constants`. Quick, but rule 8.2 of the blueprint says language knowledge belongs in the pack.
3. **Small pack-driven mechanisms.** Two capture markers and two keys of `language.toml` that any pack can use; ABAP is the first user.

## Decision

Option 3.

- **Groups.** `@group.open` and `@group.close` in `symbols.scm` mark a declaration that opens or closes a group. In source order, a declaration that opens a group is named after the groups around it and starts one; the declarations until the closing one get the group's name in front of theirs, joined with the key `group_separator` (`"-"` for ABAP): the component `width` of `c_style` is the constant `c_style-width`, exactly as it is written in the code. A declaration that closes a group is no symbol. The result is the same for `CONSTANTS: BEGIN OF s, ..., END OF s.` and for separate statements. A group ends early where a declaration of another kind follows or the block that holds the opening declaration (the class, the interface) ends, so a missing `END OF` (a syntax error) cannot name what comes after the block. Inside the same block a constant behind a missing `END OF` still counts as a component; the parser reports the file with a syntax error (ADR 0122) anyway.
- **Qualified names in the code.** A name directly followed by the group separator and another name (`c_style-width`, without blanks) is a read of every prefix of the chain: `c_style` and `c_style-width`. The same holds after `cls=>`. A name that no symbol bears simply stays unresolved, so a component of a structure variable (`gs_data-field`) costs nothing.
- **Names of the same file.** The capture `@file_bound` marks an occurrence that counts only where the name is a symbol of the same file whose kind is listed in the key `file_bound_kinds` (`["constant"]` for ABAP). The place where the symbol is declared is no use. The resolver then finds the constant through the members of the enclosing type, as for any other read. The ABAP query marks every identifier that does not follow `OF`; the adapter keeps the few that name a constant of the file.
- **Limits.** A bare name of a constant that a base class or an interface declares in another file is not found (only `cls=>name` and, in the same file, `name`). An instance of a structure with the name of a constant of the same file counts as a read of the constant; the resolver gives the match as `certain` only if there is one candidate.
- **No new dependency, no new symbol kind, no new error code.** Pack keys are optional; other packs do not change.

## Consequences

- `find_constants` shows `c_style` and `c_style-width` for a structure, no `begin`, `end` or loose component names.
- The usage lists of ABAP constants become much more complete; the corpus of ABAP (abap2xlsx) checks the number of constants (1,203, independent of the new names) and the new reads in a unit test.
- A scan reads every identifier of an ABAP file once more through the query. On the ABAP corpus (106 files, release build) the step `analyze` takes 0.25 s instead of 0.20 s, the whole scan 0.30 s instead of 0.26 s. The budget of the 100,000 line corpus is not touched because it contains no ABAP.
- Other packs may use the markers later (Pascal `record`, COBOL levels); each use needs a line in `language.toml` and a golden test.
