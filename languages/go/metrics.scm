; Go metrics captures (ADR 0015, ADR 0207): comments, decision points, Halstead operators and
; operands, cognitive complexity, parameters, literals.
; Counting rules (golden test: crates/adapters/parsing/tests/go_metrics.rs):
;   if / else if            if_statement (an `else if` is an if_statement inside the else)
;   loops                   every `for` (a plain `for {}`, a condition, a clause, a `range`)
;   case                    every `case` of a switch, type switch or select, not `default`
;   short circuit           `&&`, `||`
; Not counted: `default`, `go`, `defer`, `fallthrough`. A call counts as the operator `(` and an
; index as `[`. A function literal counts for its enclosing function. Identifiers count as operands
; only in value positions, never as type names.

(comment) @comment

; Decision points
(if_statement "if" @decision)
(for_statement "for" @decision)
(expression_case "case" @decision)
(type_case "case" @decision)
(communication_case "case" @decision)
(binary_expression operator: ["&&" "||"] @decision)

; Operators: tokens that compute, compare, assign, access, call and control the flow
(binary_expression operator: _ @operator)
(unary_expression operator: _ @operator)
(assignment_statement operator: _ @operator)
(short_var_declaration ":=" @operator)
(inc_statement ["++" "--"] @operator)
(selector_expression "." @operator)
(call_expression arguments: (argument_list "(" @operator))
(index_expression "[" @operator)
(slice_expression "[" @operator)
(type_assertion_expression "." @operator)
(send_statement "<-" @operator)
(func_literal "func" @operator)
(if_statement "if" @operator)
(for_statement "for" @operator)
(range_clause "range" @operator)
(expression_switch_statement "switch" @operator)
(type_switch_statement "switch" @operator)
(select_statement "select" @operator)
(expression_case "case" @operator)
(type_case "case" @operator)
(communication_case "case" @operator)
(return_statement "return" @operator)
(break_statement "break" @operator)
(continue_statement "continue" @operator)
(goto_statement "goto" @operator)
(go_statement "go" @operator)
(defer_statement "defer" @operator)
(fallthrough_statement "fallthrough" @operator)

; Operands: literals and names in value positions
[(int_literal) (float_literal) (imaginary_literal) (rune_literal) (interpreted_string_literal)
 (raw_string_literal) (true) (false) (nil)] @operand
(call_expression function: (identifier) @operand)
(selector_expression [operand: (identifier) @operand field: (field_identifier) @operand])
(argument_list (identifier) @operand)
(expression_list (identifier) @operand)
(binary_expression [left: (identifier) @operand right: (identifier) @operand])
(unary_expression operand: (identifier) @operand)
(parenthesized_expression (identifier) @operand)
(inc_statement (identifier) @operand)
(index_expression [operand: (identifier) @operand index: (identifier) @operand])
(range_clause right: (identifier) @operand)
(literal_element (identifier) @operand)
(send_statement [channel: (identifier) @operand value: (identifier) @operand])
(type_conversion_expression operand: (identifier) @operand)
(type_assertion_expression operand: (identifier) @operand)

; Cognitive complexity (ADR 0048). A structure adds one and one more for every nesting level it
; stands in; `else` and a run of the same boolean operator add one at any depth. `else if` is an
; `if_statement` in the `alternative` of another: only its `else` counts, and its body is no
; deeper than the first `if`. A function literal nests what is in it but adds nothing. A labelled
; `break` or `continue` and a `goto` add one at any depth. Not counted: `case` labels (the
; `switch` counts once), `go`, `defer`, recursion.
(if_statement) @cognitive
(if_statement) @nesting
(if_statement alternative: (if_statement) @continuation)
(if_statement "else" @cognitive_flat)
(for_statement) @cognitive
(for_statement) @nesting
(expression_switch_statement) @cognitive
(expression_switch_statement) @nesting
(type_switch_statement) @cognitive
(type_switch_statement) @nesting
(select_statement) @cognitive
(select_statement) @nesting
(break_statement (label_name)) @cognitive_flat
(continue_statement (label_name)) @cognitive_flat
(goto_statement) @cognitive_flat
(binary_expression operator: ["&&" "||"] @cognitive_sequence)
(func_literal) @nesting

; Parameters of a function or method, one for every name (`a, b int` are two) and one for every
; unnamed type; a function literal has its own list
(function_declaration parameters: (parameter_list
  [(parameter_declaration name: (identifier) @parameter)
   (variadic_parameter_declaration name: (identifier) @parameter)]))
(function_declaration parameters: (parameter_list (parameter_declaration !name) @parameter))
(method_declaration parameters: (parameter_list
  [(parameter_declaration name: (identifier) @parameter)
   (variadic_parameter_declaration name: (identifier) @parameter)]))
(method_declaration parameters: (parameter_list (parameter_declaration !name) @parameter))

; Literals the rule of no literals reports (ADR 0058, R-06): numbers, runes and strings in a
; function. Exceptions: the numbers 0 and 1 (also as `0.0` or `1.0`), the empty string, and the value
; of a local `const` (`const limit = 99`; the parts of `2 * 50` still count).
[(int_literal) (float_literal) (imaginary_literal) (rune_literal) (interpreted_string_literal) (raw_string_literal)] @literal
([(int_literal) (float_literal)] @literal_exempt (#match? @literal_exempt "^[01](\\.0+)?$"))
([(interpreted_string_literal) (raw_string_literal)] @literal_exempt (#match? @literal_exempt "^(\"\"|``)$"))
(const_spec value: (expression_list (_) @literal_exempt))
