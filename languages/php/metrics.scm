; PHP metrics captures (ADR 0015, ADR 0210): comments, decision points, Halstead operators and
; operands, cognitive complexity.
; Counted as decision points: if / elseif, conditional expression, loops, every `case` (not
; `default`), every arm of `match` with conditions (not `default`), `catch`, `&&`, `||`, `and`,
; `or`, `??`. Not counted (ADR 0015): `default`, `try`, `finally`, `xor`. A call counts as the
; operator `(`; names of variables and literals are the operands.

(comment) @comment

; Decision points
(if_statement "if" @decision)
(else_if_clause "elseif" @decision)
(conditional_expression "?" @decision)
(for_statement "for" @decision)
(foreach_statement "foreach" @decision)
(while_statement "while" @decision)
(do_statement "do" @decision)
(case_statement "case" @decision)
(match_conditional_expression) @decision
(catch_clause "catch" @decision)
(binary_expression operator: ["&&" "||" "and" "or" "??"] @decision)

; Operators: tokens that compute, compare, assign, access, call and control the flow
(binary_expression operator: _ @operator)
(unary_op_expression operator: _ @operator)
(assignment_expression "=" @operator)
(augmented_assignment_expression operator: _ @operator)
(update_expression ["++" "--"] @operator)
(member_access_expression "->" @operator)
(nullsafe_member_access_expression "?->" @operator)
(member_call_expression "->" @operator)
(scoped_call_expression "::" @operator)
(scoped_property_access_expression "::" @operator)
(class_constant_access_expression "::" @operator)
(function_call_expression arguments: (arguments "(" @operator))
(member_call_expression arguments: (arguments "(" @operator))
(scoped_call_expression arguments: (arguments "(" @operator))
(subscript_expression "[" @operator)
(conditional_expression ["?" ":"] @operator)
(object_creation_expression "new" @operator)
(if_statement "if" @operator)
(else_if_clause "elseif" @operator)
(for_statement "for" @operator)
(foreach_statement "foreach" @operator)
(while_statement "while" @operator)
(do_statement "do" @operator)
(switch_statement "switch" @operator)
(match_expression "match" @operator)
(case_statement "case" @operator)
(return_statement "return" @operator)
(throw_expression "throw" @operator)
(try_statement "try" @operator)
(catch_clause "catch" @operator)
(break_statement "break" @operator)
(continue_statement "continue" @operator)

; Operands: literals and variable names
[(integer) (float) (string) (encapsed_string) (boolean) (null)] @operand
(variable_name) @operand

; Cognitive complexity (ADR 0048). A structure adds one and one more for every nesting level it
; stands in; `else`, `elseif` and a run of the same boolean operator add one at any depth. An
; `else if` written as two words is an `if_statement` in an `else`: only its `else` counts. A
; closure nests what is in it but adds nothing. Not counted: `try`, `finally`, `case` labels (the
; `switch` counts once), recursion.
(if_statement) @cognitive
(if_statement) @nesting
(else_clause (if_statement) @continuation)
(else_clause "else" @cognitive_flat)
(else_if_clause "elseif" @cognitive_flat)
(conditional_expression) @cognitive
(conditional_expression) @nesting
(for_statement) @cognitive
(for_statement) @nesting
(foreach_statement) @cognitive
(foreach_statement) @nesting
(while_statement) @cognitive
(while_statement) @nesting
(do_statement) @cognitive
(do_statement) @nesting
(switch_statement) @cognitive
(switch_statement) @nesting
(match_expression) @cognitive
(match_expression) @nesting
(catch_clause) @cognitive
(catch_clause) @nesting
(binary_expression operator: ["&&" "||" "and" "or"] @cognitive_sequence)
(anonymous_function) @nesting
(arrow_function) @nesting

; Parameters of a function or method (a promoted constructor parameter counts, a closure has its own list)
(function_definition parameters: (formal_parameters [(simple_parameter) (property_promotion_parameter) (variadic_parameter)] @parameter))
(method_declaration parameters: (formal_parameters [(simple_parameter) (property_promotion_parameter) (variadic_parameter)] @parameter))
