# 0260 – Variables at file level do not count against the share of level 2

Status: accepted (decision of Anton of 2026-12-19, card "ADR 0260"; the product owner asked on 2026-12-19 whether the failed import of a language with little code cannot be fixed at its cause; the label `blueprint-change` applies because rule 6 and 7 of `docs/level2-import.md` change). Follow-up of ADR 0170 and ADR 0254.

## Context

ADR 0254 turns the failure `RES-302` of a language with under 5 % of the lines into the hint `RES-305`. That hides the failure, it does not explain it. The cause was found on a real private project of the product owner (no names or numbers are kept here): its only Python file is a script, mostly code at file level (loops and assignments, no function around them). The index (scip-python 0.6.8) matched the file correctly (1 document, no path fault), yet about nine of ten uses of project symbols did not map. All of them were uses of variables that the script defines at file level.

The Python pack reports functions and classes, but no variables of a script, so level 1 has no symbol that such a variable could map onto. The use can never become a reference through the name, and no setting can change that. Counted as `unmapped` they pull the share far below `level2.min_mapped` (0.5), although the index is right. The same happens in any language with variables at file level that the pack does not report; here it was only found in a tiny language, because a script is nothing but file-level code.

## Decision

1. **A new counter `file_level`.** A use of a symbol that a scanned document of the snapshot defines as a variable (descriptor kind term) at file level counts as `file_level`, when no symbol of the snapshot bears its name and the definition lies in no symbol of its file or only in the module of the file. It is dropped like a library use and does not count in the share `mapped / (mapped + unmapped)`.
2. **Everything else stays as it was.** A name of a function, a type or a variable inside a function that matches no symbol is still `unmapped`. A document that matches no file, no mapped use at all and the minimum of ADR 0170 keep their checks. The minimum counts mapped and unmapped uses only (`file_level` is left out), so a script made of file-level code only is the hint `RES-305`, as before. An index that matches no file is measured by all its uses, `file_level` included, as before: a bigger one with no matching path stays `RES-302`.
3. **The log line of `RES-302` gets the paths.** `level2_import_failed` names, besides the counts, the number of documents without a file and up to five paths of such documents and up to five paths of files of the snapshot with the same ending, so that a real path fault can be told from a low share at once. The paths pass `redact` like every log line.

## Consequences

- `ImportStats` gets `file_level`; the share of projects with scripts rises (the own repository of CodeSkimr: 82 to 44 unmapped uses with the same index, 83 % to 90 % mapped). No reference is added or removed: the dropped uses had no target before either.
- A real path fault of a big language stays visible: it shows as `matched: 0` or as `outside_scan`, not as `file_level`.
- The setting `level2.min_language_share` of ADR 0254 stays as a second safeguard.
