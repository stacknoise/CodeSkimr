; What the TypeScript and TSX packs add to the shared ECMAScript metrics (`_ecmascript`, ADR 0236),
; for the casts that the grammar of JavaScript lacks.
; A function value behind `as`, `satisfies` or `!` where it can be a callback. With parentheses the
; shared `parenthesized_expression` pattern has it already.
(arguments (as_expression [(function_expression) (generator_function)] @nesting))
(arguments (satisfies_expression [(function_expression) (generator_function)] @nesting))
(arguments (non_null_expression [(function_expression) (generator_function)] @nesting))

; Literals (ADR 0058) behind `as`, `satisfies` or `!`.
[
  (as_expression . [(number) (string) (template_string)] @literal)
  (satisfies_expression . [(number) (string) (template_string)] @literal)
  (non_null_expression [(number) (string) (template_string)] @literal)]
