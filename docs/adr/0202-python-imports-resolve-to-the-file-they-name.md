# 0202 – Python imports resolve to the file they name

Status: accepted (Anton, 2026-12-07, after the study "Stufe 1 genauer machen"; the ADR extends ADR 0146 and changes none of its rules)

## Context

A bare name that a Python file imports (`from .termui import prompt`) is only `probable` at level 1 even when one symbol of that name exists: the pack of Python captures the imported names, but not the module they come from, so the resolver cannot tell which file `prompt` comes from. ADR 0146 solved this for TypeScript and JavaScript, ADR 0174 for `#include "x.h"` in C and C++, with the table `[module_paths]` of the pack. Python has no such table, and its imports are dotted module names (`.a`, `..a.b`, `pkg.a`), not paths.

Measured on the Python corpus (pallets/click, `tools/accuracy/measure.py python --samples 150 --seed 1`, main at 65cc7dc): 66 % of the places that refer to a symbol are `certain`; 336 of the 576 other places are bare names that the file imports with `from … import name`. Jedi confirms 88 % of the sampled ones, so they are right but not proven.

## Decision

1. **A dotted module becomes a path.** `[module_paths]` gets the key `dotted` (default `false`). With it the specifier is read as a Python module name: the leading dot is the folder of the importing file, every further dot one folder up, the other dots are folder separators (`.a.b` is `./a/b`, `..a` is `../a`, `a.b` is `a/b`). A name of only dots (`.`, `..`) names no file, because `from . import x` often imports a module of that folder. The path is then resolved as in ADR 0146: with the extensions of the pack, and a folder stands for its `__init__` file.
2. **The Python pack uses it.** `extensions = ["py", "pyi"]`, `index = "__init__"`, `dotted = true`, `search_folders = ["", "src"]` (an absolute name is looked for below the project folder and below `src`). `references.scm` captures `@module` for `from <module> import name` and `from <module> import name as alias`, relative or absolute. `import a.b` is not changed.
3. **Same rules as for TypeScript.** The import then names the module of the file, the file widens what the importing file sees, and a name that exactly one symbol of that file bears is `certain`. A module that is no file of the project (`os`, a package that is not scanned) leaves the name as it is. Only files inside the project folder count; nothing is run or fetched.
4. **Incremental scans.** A scan that sees a Python file come or go analyses again the Python files whose imports could name it (port `resolves_imports_by_file`, ADR 0146 addendum); the first scan after the update is a full scan, because the naming rules of the pack changed.

## Not decided here

- Following re-exports (`__init__.py` that imports and re-exports a name), `from x import *`, `import a.b` and the aliases of the importing side (`import y as z` uses of `z`).
- The type of a receiver (`self.ctx.command.invoke`). That is the topic of a later ADR on local type inference.

## Consequences

- Measured on click after the change (same sample and seed): `certain` places 1111 → 1428 of 1687 (66 % → 85 %); with only `certain` references the recall rises from 46,3 % to 73,1 % and the precision from 75,3 % to 82,8 % (98,8 % → 99,2 % where Jedi answers). All references together: precision 66,4 % and recall 82,3 %, unchanged. The 2 wrong `certain` places of the sample stay the same ones.
- Rules, layers and the dependency page read `certain` references only, so more edges and violations of Python projects show up.
- The scan reads no further file; the cost is one specifier per import. No separate benchmark was run; CI runs the usual one.
- A project file that is named like a module of the standard library (`types.py`) answers `from types import X` inside the project, as a file with a name of a package does in TypeScript (ADR 0146). That is wanted: Python itself resolves it that way for a file next to the importing one.
