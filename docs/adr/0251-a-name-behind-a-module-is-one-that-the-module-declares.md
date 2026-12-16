# 0251 – A name behind a module is one that the module declares

Status: accepted (by the product owner, 2026-12-16, with the card "Beides nacheinander"). Issue #1855, follow-up of #1844 and ADR 0250.

## Context

Level 1 finds the target of a name in this order: members of the receiver type, enclosing scopes, imports, the name alone (blueprint 9.2). A name behind a module (`strategy::round_to_ten(..)` in Rust, `report_service.count_by_unit(..)` in Python) has a receiver that is a module, not a type. The resolver ignored the qualifier and looked the bare name up: if no scope or import of the file reached it, the name alone matched, and every match was `probable`. In the demo project almost every call over a file boundary was `probable`, so two modules that call each other showed no cycle. The same happened to a name that several modules share (`read`, `write`, `locate`): a call `package::locate(..)` was `probable` among all `locate`, or, worse, `certain` for the function around it.

Python also wrote a type as a string (`service: "StockService"`, a forward reference under `TYPE_CHECKING`). The pack did not read it, so the receiver `service` had no type and the use of the type was missing.

## Decision

- If the receiver of a name is the name of a module or namespace of the project, the candidates are the symbols of that name that this module declares directly (children of it). If there are some, they are the answer and the lookup stops there: one candidate is `certain`, several are `probable` as before. If the module declares nothing of that name, the scopes and imports decide as before.
- The Python pack reads a string that is a plain name, as a parameter type or a type annotation, like the name written without quotes: the type of a receiver and a `type_use`.

## Consequences

- No new data; the change is in `crates/application/src/resolve/lookup.rs` and `languages/python/references.scm`. Tests: three cases of the resolver, the golden files of the Python pack.
- Measured on the CodeSkimr repository (Rust, Python, JS), before and after: 1588 places go from `probable` to `certain`; 25 places drop a `certain` target, and all 25 were wrong before (a call `storage::alerts::list(..)` that was bound to the method `list` of the type around it, a call `platform::f(..)` bound to the function that contains it). Two modules that call each other now form a certain cycle in both demo languages.
- A name of a module with the same name as a local variable is not mistaken: a declared variable gives a receiver of its declared type, not a name.
- A project that is scanned again gets other references: the first scan after the update is a full scan (the program version changes the fingerprint).
- Not in this decision: a `use` of a single function (`use super::cost::price`) still teaches the file nothing, so a bare call of it stays `probable`. It follows if the measurement shows that it is needed.
