; C++ metrics captures (ADR 0015, ADR 0048, ADR 0174): comments, decision points, Halstead operators and
; operands, cognitive complexity, parameters and literals. It follows `languages/c/metrics.scm`
; (the grammars differ in the conditions, subscripts and parameters, so the file is its own) and adds
; range-based `for`, `try` and `catch`, `throw`, `new` and `delete`, lambdas, the word forms of
; the boolean operators, `nullptr` and `this`.
; Golden test: crates/adapters/parsing/tests/c_metrics.rs.
; Mapping of the counting rules to nodes (golden test: crates/adapters/parsing/tests/c_metrics.rs):
;   if / else if            if_statement (an `else if` is an if_statement inside the else_clause)
;   conditional expression  conditional_expression
;   loops                   for_statement, while_statement, do_statement
;   case                    every case_statement that starts with `case` (not `default`)
;   short circuit           `&&`, `||`
; A lambda nests what is in it and adds nothing; its captures count for the function around it.
; Not counted (ADR 0015): `default`, `goto`. A call counts as the operator `(` and an array access
; as `[`. Identifiers count as operands only in value positions, never as type names, `sizeof`
; types or labels. Code that a macro generates is not seen: the text is read before expansion.

(comment) @comment

; Decision points
(if_statement "if" @decision)
(conditional_expression "?" @decision)
(for_statement "for" @decision)
(while_statement "while" @decision)
(do_statement "do" @decision)
(case_statement "case" @decision)
(binary_expression operator: ["&&" "||" "and" "or"] @decision)
(for_range_loop "for" @decision)
(catch_clause "catch" @decision)

; Operators: tokens that compute, compare, assign, access, call and control the flow
(binary_expression operator: _ @operator)
(assignment_expression operator: _ @operator)
(unary_expression operator: _ @operator)
(update_expression operator: _ @operator)
(pointer_expression operator: _ @operator)
(field_expression operator: _ @operator)
(call_expression arguments: (argument_list "(" @operator))
(subscript_expression indices: (subscript_argument_list "[" @operator))
(conditional_expression ["?" ":"] @operator)
(cast_expression "(" @operator)
(sizeof_expression "sizeof" @operator)
(if_statement "if" @operator)
(for_statement "for" @operator)
(while_statement "while" @operator)
(do_statement "do" @operator)
(switch_statement "switch" @operator)
(case_statement "case" @operator)
(return_statement "return" @operator)
(break_statement "break" @operator)
(continue_statement "continue" @operator)
(goto_statement "goto" @operator)
(for_range_loop "for" @operator)
(try_statement "try" @operator)
(catch_clause "catch" @operator)
(throw_statement "throw" @operator)
(new_expression "new" @operator)
(delete_expression "delete" @operator)
(lambda_capture_specifier "[" @operator)
(co_await_expression "co_await" @operator)
(co_return_statement "co_return" @operator)
(co_yield_statement "co_yield" @operator)

; Operands: literals and names in value positions
[(number_literal) (string_literal) (char_literal) (true) (false) (null) "nullptr" (this)] @operand
(init_declarator declarator: (identifier) @operand)
(init_declarator declarator: (pointer_declarator declarator: (identifier) @operand))
(init_declarator value: (identifier) @operand)
(declaration declarator: (identifier) @operand)
(declaration declarator: (pointer_declarator declarator: (identifier) @operand))
(call_expression function: (identifier) @operand)
(argument_list (identifier) @operand)
(return_statement (identifier) @operand)
(parenthesized_expression (identifier) @operand)
(binary_expression [left: (identifier) @operand right: (identifier) @operand])
(assignment_expression [left: (identifier) @operand right: (identifier) @operand])
(unary_expression argument: (identifier) @operand)
(update_expression argument: (identifier) @operand)
(pointer_expression argument: (identifier) @operand)
(field_expression [argument: (identifier) @operand field: (field_identifier) @operand])
(subscript_expression argument: (identifier) @operand)
(subscript_expression indices: (subscript_argument_list (identifier) @operand))
(conditional_expression
  [condition: (identifier) @operand consequence: (identifier) @operand
   alternative: (identifier) @operand])
(cast_expression value: (identifier) @operand)
(sizeof_expression value: (identifier) @operand)
(case_statement value: (identifier) @operand)
(initializer_list (identifier) @operand)
(expression_statement (identifier) @operand)
(condition_clause value: (identifier) @operand)
(throw_statement (identifier) @operand)
(delete_expression (identifier) @operand)
(for_range_loop right: (identifier) @operand)
(for_range_loop declarator: (identifier) @operand)

; Cognitive complexity (ADR 0048). A structure adds one and one more for every nesting level it
; stands in; `else` and a run of the same boolean operator add one at any depth. `else if` is the
; `if_statement` in an `else_clause`: only its `else` counts, and its body is no deeper than the
; first `if`. A `goto` adds one at any depth. Not counted: `case` labels (the `switch` counts
; once), recursion, macros.
(if_statement) @cognitive
(if_statement) @nesting
(else_clause (if_statement) @continuation)
(else_clause "else" @cognitive_flat)
(conditional_expression) @cognitive
(conditional_expression) @nesting
(for_statement) @cognitive
(for_statement) @nesting
(while_statement) @cognitive
(while_statement) @nesting
(do_statement) @cognitive
(do_statement) @nesting
(switch_statement) @cognitive
(switch_statement) @nesting
(goto_statement) @cognitive_flat
(for_range_loop) @cognitive
(for_range_loop) @nesting
(catch_clause) @cognitive
(catch_clause) @nesting
(lambda_expression) @nesting
(binary_expression operator: ["&&" "||" "and" "or"] @cognitive_sequence)

; Parameters of a function definition, with a default value or as a pack. `(void)` is no parameter,
; and neither is a comment between them.
(function_definition declarator: (function_declarator parameters: (parameter_list (_) @parameter)) (#not-match? @parameter "^(void$|/[/*])"))
(function_definition declarator: (pointer_declarator declarator: (function_declarator parameters: (parameter_list (_) @parameter))) (#not-match? @parameter "^(void$|/[/*])"))
(function_definition declarator: (reference_declarator (function_declarator parameters: (parameter_list (_) @parameter))) (#not-match? @parameter "^(void$|/[/*])"))
; the `...` of a C variable argument list is a token of its own
(function_definition declarator: (function_declarator parameters: (parameter_list "..." @parameter)))
(function_definition declarator: (pointer_declarator declarator: (function_declarator parameters: (parameter_list "..." @parameter))))
(function_definition declarator: (reference_declarator (function_declarator parameters: (parameter_list "..." @parameter))))

; Literals the rule of no literals reports (ADR 0058, R-06): numbers, strings and characters in a
; function. Exceptions: the numbers 0 and 1 (also with a suffix, as `0.0` or `1.0f`), and the
; value of a local `const` object when it is a literal itself (`const int LIMIT = 99;`, not a
; pointer to const). The
; strings of one concatenation count once.
[(number_literal) (string_literal) (char_literal) (concatenated_string)] @literal
([(number_literal)] @literal_exempt (#match? @literal_exempt "^[01](\\.0+)?[uUlLfF]*$"))
(concatenated_string (string_literal) @literal_exempt)
; The empty string holds no value (ADR 0135), also with an encoding prefix (u8, u, U, L).
((string_literal) @literal_exempt (#match? @literal_exempt "^(u8|[uUL])?\"\"$"))
(declaration (type_qualifier) @_const (init_declarator declarator: (identifier) value: (_) @literal_exempt) (#eq? @_const "const"))
