; R occurrences (basic tier: calls by name; `pkg::f(x)` and `obj$f(x)` count with the name `f`).
(call function: (identifier) @name) @reference.call
(call function: (namespace_operator rhs: (identifier) @name)) @reference.call
(call function: (extract_operator rhs: (identifier) @name)) @reference.call
