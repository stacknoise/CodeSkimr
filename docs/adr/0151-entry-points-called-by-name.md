# 0151 – Entry points that the runtime or a framework calls by name

Status: accepted (decision of Anton of 2026-12-01)

## Context

`find_unused`, `codeskimr unused` and the statistics list a symbol when no usage was found (ADR 0081, ADR 0101). Constructors and overriding members are left out, because they are reached without a direct reference (`SymbolFacts::is_indirect`). Other callables are reached the same way: the runtime calls `__post_init__` and `__str__` of a Python class, PHP calls its magic methods, and a framework calls `async_setup_entry` and `async_step_user` of a Home Assistant integration by their names. Without a rule, such symbols are listed as unused although the runtime or the framework uses them (feedback on 1.1.0-rc.9, point P1).

The names belong to a language or a framework, and blueprint 4.2 keeps language knowledge in `languages/<lang>/`. A list of names in the core would hold for every language: a TypeScript member `__proto__` or a Rust function `async_step_x` would drop out of the list of unused symbols.

## Options

1. Keep a list of names in the core. Rejected: language knowledge in the core (blueprint 4.2).
2. A table `[entry_points]` in `language.toml`, read by the parse stage, which marks the symbol (as `[test_code]` does, ADR 0141); the core only knows the mark. A pack without the table has no entry points.
3. A list in the project file. Rejected as the only way: every project would repeat names that the framework fixes. The exception list of ADR 0101 stays for what is special to one project.

## Decision

Option 2.

**Pack key.** `[entry_points]` with `fence` (a name that begins and ends with it, `__` for `__str__`; the name `__x` of name mangling does not match), `names` (whole names) and `prefixes` (beginnings of names). Only functions and methods are marked. Python lists the fence and the entry points of Home Assistant (`async_setup`, `async_setup_entry`, `async_unload_entry`, `async_remove_entry`, `async_migrate_entry`, prefix `async_step_`); PHP lists the prefix `__` for its magic methods; this holds for every method that begins so, also a private `__helper`, on purpose: PHP reserves the prefix `__` for magic methods. No other pack has the table.

**Domain.** `Symbol::is_entry` is `true` for a marked symbol; `SymbolFacts::entry` carries it, and `is_indirect` is true for it, as for a constructor.

**Storage.** Migration 36: column `symbol_rows.is_entry` (default 0), shown by the view `symbols`. The mark follows the file of its row (ADR 0032).

**Old data.** The text of the naming rules changes (revision 7 and the text of every `[entry_points]`), so the first scan after the update is a full scan. A snapshot written before has no marks.

## Consequences

- Marked symbols no longer appear in `find_unused`, the ranking and the counts of the statistics. This is a visible change of numbers on Python and PHP projects; `docs/mcp.md` and `docs/language-packs.md` say so, and the release notes name the full scan after the update.
- A name that looks like an entry point but is called directly by the project is not listed as unused either. Recall of "unused" comes second to not reporting used code (ranking in blueprint 9.4).
- A new framework is a change of one pack file, not of code.
