# 0147 – Fixed start values keep a constructor plain

Status: accepted (product owner, 2026-12-01, decision card "Alle drei annehmen"). Labelled `blueprint-change`: it widens the definition of a plain constructor of ADR 0135 (decision 2). Follow-up of ADR 0135 and ADR 0070.

## Context

ADR 0135 calls a constructor *plain* if every statement only stores a parameter in a field, calls the parent constructor or documents. A first run of rc.9 on a Python and TypeScript project showed that one more statement kind belongs to the same wiring: a field that gets a fixed start value, such as `self._cache: dict[str, int] = {}` or `this.options = []`.

One such line makes the constructor "not plain", so it is reported again: `CHK-106` for a service with many dependencies (Python), and `CHK-102` at 100 % for the TypeScript constructors that only set default values. Nobody would fix these: the start value is not logic, and a parameter object does not help.

## Decision

1. In the packs of Python, TypeScript and TSX a constructor statement is also plain if it assigns a **fixed start value** to a field:
   - Python: `self.x = v` (with or without an annotation) where `v` is a number, a string, `True`, `False`, `None`, or an **empty** list, dict or tuple;
   - TypeScript, TSX: `this.x = v` where `v` is a number, a string, `true`, `false`, `null`, or an **empty** array or object.
2. A container with content (`[store]`, `{"a": 1}`), a call (`dict()`, `new Map()`), an operator expression and everything else stay not plain: they compute something.
3. `CHK-101` is not touched: the literal in a start value is still counted by the literal rule (the numbers except 0 and 1, the texts that are no description). A project that has too many of them uses `conventions.disabled_rules` or the baseline (ADR 0142).
4. No new setting. Documentation: `docs/conventions.md` also names TypeScript and TSX (and C#) as languages whose pack counts the cognitive complexity and so honours the marker of ADR 0070.

## Consequences

- The constructors of the observed project that only set defaults drop out of `CHK-102` and `CHK-106`; real copies with logic are still reported.
- Golden files of the Python and TypeScript packs grow by two sample classes each; no other pack changes.
- New codes: none.
