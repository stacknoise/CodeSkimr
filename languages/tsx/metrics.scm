; TSX additions to the shared metrics queries (`_ecmascript` and `_typescript`, ADR 0236), for JSX,
; which the TypeScript grammar lacks.
; A function value in a JSX expression (`onClick={() => ...}`, or as a child) is a callback, like an
; argument: it nests what is in it once (ADR 0048).
(jsx_expression [(arrow_function) (function_expression) (generator_function)] @nesting)

; Literals (ADR 0058): a literal in a JSX expression.
(jsx_expression [(number) (string) (template_string)] @literal)
