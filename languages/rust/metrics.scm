; Rust metrics captures (ADR 0015, ADR 0026): comments, decision points, Halstead operators and
; operands.
; Mapping of the counting rules to nodes (golden test: crates/adapters/parsing/tests/rust_metrics.rs):
;   if / else if            if_expression (an `else if` is an if_expression in the else clause);
;                           `if let` is an if_expression with a let condition
;   loops                   for_expression, while_expression (`while let` too)
;   match arm               match_arm, but not the wildcard arm `_` (also with a guard)
;   short circuit           `&&`, `||` (also inside a guard or a let chain)
; Not counted (ADR 0015): `else`, `loop`, the `?` operator, `let ... else`, `unsafe`, `async`,
; closures (they count for their function), a `match` itself.
; A call counts as the operator `(` and an index expression as `[`. Identifiers count as operands
; only in value positions, never as type names; `self` is no operand.

[(line_comment) (block_comment)] @comment

; Decision points
(if_expression "if" @decision)
(for_expression "for" @decision)
(while_expression "while" @decision)
(match_arm pattern: (match_pattern) @decision (#not-match? @decision "^_(\\s|$)"))
(binary_expression operator: ["&&" "||"] @decision)

; Operators: tokens that compute, compare, assign, access, call and control the flow
(binary_expression operator: _ @operator)
(unary_expression ["-" "!" "*"] @operator)
(reference_expression "&" @operator)
(assignment_expression "=" @operator)
(compound_assignment_expr operator: _ @operator)
(type_cast_expression "as" @operator)
(range_expression [".." "..="] @operator)
(field_expression "." @operator)
(try_expression "?" @operator)
(call_expression arguments: (arguments "(" @operator))
(index_expression "[" @operator)
(macro_invocation "!" @operator)
(let_declaration "let" @operator)
(let_condition "let" @operator)
(if_expression "if" @operator)
(for_expression "for" @operator)
(while_expression "while" @operator)
(loop_expression "loop" @operator)
(match_expression "match" @operator)
(match_arm "=>" @operator)
(return_expression "return" @operator)
(break_expression "break" @operator)
(continue_expression "continue" @operator)
(await_expression "await" @operator)
(closure_parameters "|" @operator)

; Operands: literals and names in value positions
[(integer_literal) (float_literal) (string_literal) (raw_string_literal) (char_literal)
 (boolean_literal)] @operand
(let_declaration pattern: (identifier) @operand)
(let_declaration value: (identifier) @operand)
(call_expression function: (identifier) @operand)
(call_expression function: (scoped_identifier name: (identifier) @operand))
(field_expression value: (identifier) @operand)
(field_expression field: (field_identifier) @operand)
(field_initializer field: (field_identifier) @operand)
(shorthand_field_initializer (identifier) @operand)
([(arguments) (return_expression) (break_expression) (parenthesized_expression)
  (await_expression) (try_expression) (array_expression) (tuple_expression)
  (expression_statement) (unary_expression) (reference_expression) (index_expression)
  (field_initializer) (range_expression) (type_cast_expression)] (identifier) @operand)
(binary_expression [left: (identifier) @operand right: (identifier) @operand])
(assignment_expression [left: (identifier) @operand right: (identifier) @operand])
(compound_assignment_expr [left: (identifier) @operand right: (identifier) @operand])
(for_expression [pattern: (identifier) @operand value: (identifier) @operand])
(match_expression value: (identifier) @operand)
(match_arm value: (identifier) @operand)
(if_expression condition: (identifier) @operand)
(while_expression condition: (identifier) @operand)
(let_condition [pattern: (identifier) @operand value: (identifier) @operand])
(closure_expression body: (identifier) @operand)

; Cognitive complexity (ADR 0048). A structure adds one and one more for every nesting level it
; stands in; `else` and a run of the same boolean operator add one at any depth. `else if` is the
; `if_expression` in an `else_clause`: only its `else` counts, and its body is no deeper than the
; first `if`. Closures nest what is in them but add nothing. A labelled `break` or `continue` adds
; one at any depth. Not counted: `?`, `unsafe`, recursion, `match` arms.
(if_expression) @cognitive
(if_expression) @nesting
(else_clause (if_expression) @continuation)
(else_clause "else" @cognitive_flat)
(for_expression) @cognitive
(for_expression) @nesting
(while_expression) @cognitive
(while_expression) @nesting
(loop_expression) @cognitive
(loop_expression) @nesting
(match_expression) @cognitive
(match_expression) @nesting
(closure_expression) @nesting
(break_expression (label)) @cognitive_flat
(continue_expression (label)) @cognitive_flat
(binary_expression operator: ["&&" "||"] @cognitive_sequence)

; Parameters of a function, without `self`
(function_item parameters: (parameters (parameter) @parameter))

; Plain mapping (ADR 0160, ADR 0135): a function whose body is one struct expression, alone or
; wrapped in `Ok(...)` or `Some(...)`, every field of which only copies a name, a field or the result
; of a method or an associated function with names as arguments (`row.get(0)?`, `Self::new(a, b.c)`,
; `Some(x)`), builds a value and decides nothing. Every statement of a function body is a step; the
; struct expression and each of its fields count as plain if the field is. A function with a `let`,
; a call outside the struct or a field that works is not plain. The checks leave a plain mapping out
; of `CHK-102` (never out of the other rules). A `let` whose value is an associated function with
; names as arguments (`let cols = Cols::new(row);`) is a plain step too.
(function_item body: (block (_) @step (#not-match? @step "^/[/*]")))
(function_item body: (block (struct_expression) @step_plain))
(function_item body: (block (call_expression function: (identifier) @_wrap arguments: (arguments (struct_expression))) @step_plain)
  (#match? @_wrap "^(Ok|Some)$"))
(function_item body: (block (struct_expression body: (field_initializer_list (field_initializer) @step))))
(function_item body: (block (struct_expression body: (field_initializer_list (shorthand_field_initializer) @step @step_plain))))
(function_item body: (block (struct_expression body: (field_initializer_list (field_initializer value: [(identifier) (self) (scoped_identifier) (integer_literal) (float_literal) (boolean_literal)]) @step_plain))))
(function_item body: (block (struct_expression body: (field_initializer_list (field_initializer value: [(identifier) (self) (field_expression value: [(identifier) (self) (field_expression value: [(identifier) (self)])])]) @step_plain))))
(function_item body: (block (struct_expression body: (field_initializer_list (field_initializer value: (call_expression function: (field_expression value: [(identifier) (self) (field_expression value: [(identifier) (self) (field_expression value: [(identifier) (self)])])] field: (field_identifier)) arguments: (arguments) @_args)) @step_plain)))
  (#match? @_args "^\\([\\w.&*, ]*\\)$"))
(function_item body: (block (struct_expression body: (field_initializer_list (field_initializer value: (try_expression (call_expression function: (field_expression value: [(identifier) (self) (field_expression value: [(identifier) (self) (field_expression value: [(identifier) (self)])])] field: (field_identifier)) arguments: (arguments) @_args))) @step_plain)))
  (#match? @_args "^\\([\\w.&*, ]*\\)$"))
(function_item body: (block (struct_expression body: (field_initializer_list (field_initializer value: (call_expression function: (scoped_identifier) arguments: (arguments) @_args)) @step_plain)))
  (#match? @_args "^\\([\\w.&*, ]*\\)$"))
(function_item body: (block (struct_expression body: (field_initializer_list (field_initializer value: (try_expression (call_expression function: (scoped_identifier) arguments: (arguments) @_args))) @step_plain)))
  (#match? @_args "^\\([\\w.&*, ]*\\)$"))
(function_item body: (block (struct_expression body: (field_initializer_list (field_initializer value: (call_expression function: (identifier) @_name arguments: (arguments) @_args)) @step_plain)))
  (#match? @_name "^[A-Z]")
  (#match? @_args "^\\([\\w.&*, ]*\\)$"))
(function_item body: (block (call_expression function: (identifier) @_wrap arguments: (arguments (struct_expression body: (field_initializer_list (field_initializer) @step)))))
  (#match? @_wrap "^(Ok|Some)$"))
(function_item body: (block (call_expression function: (identifier) @_wrap arguments: (arguments (struct_expression body: (field_initializer_list (shorthand_field_initializer) @step @step_plain)))))
  (#match? @_wrap "^(Ok|Some)$"))
(function_item body: (block (call_expression function: (identifier) @_wrap arguments: (arguments (struct_expression body: (field_initializer_list (field_initializer value: [(identifier) (self) (scoped_identifier) (integer_literal) (float_literal) (boolean_literal)]) @step_plain)))))
  (#match? @_wrap "^(Ok|Some)$"))
(function_item body: (block (call_expression function: (identifier) @_wrap arguments: (arguments (struct_expression body: (field_initializer_list (field_initializer value: [(identifier) (self) (field_expression value: [(identifier) (self) (field_expression value: [(identifier) (self)])])]) @step_plain)))))
  (#match? @_wrap "^(Ok|Some)$"))
(function_item body: (block (call_expression function: (identifier) @_wrap arguments: (arguments (struct_expression body: (field_initializer_list (field_initializer value: (call_expression function: (field_expression value: [(identifier) (self) (field_expression value: [(identifier) (self) (field_expression value: [(identifier) (self)])])] field: (field_identifier)) arguments: (arguments) @_args)) @step_plain)))))
  (#match? @_args "^\\([\\w.&*, ]*\\)$")
  (#match? @_wrap "^(Ok|Some)$"))
(function_item body: (block (call_expression function: (identifier) @_wrap arguments: (arguments (struct_expression body: (field_initializer_list (field_initializer value: (try_expression (call_expression function: (field_expression value: [(identifier) (self) (field_expression value: [(identifier) (self) (field_expression value: [(identifier) (self)])])] field: (field_identifier)) arguments: (arguments) @_args))) @step_plain)))))
  (#match? @_args "^\\([\\w.&*, ]*\\)$")
  (#match? @_wrap "^(Ok|Some)$"))
(function_item body: (block (call_expression function: (identifier) @_wrap arguments: (arguments (struct_expression body: (field_initializer_list (field_initializer value: (call_expression function: (scoped_identifier) arguments: (arguments) @_args)) @step_plain)))))
  (#match? @_args "^\\([\\w.&*, ]*\\)$")
  (#match? @_wrap "^(Ok|Some)$"))
(function_item body: (block (call_expression function: (identifier) @_wrap arguments: (arguments (struct_expression body: (field_initializer_list (field_initializer value: (try_expression (call_expression function: (scoped_identifier) arguments: (arguments) @_args))) @step_plain)))))
  (#match? @_args "^\\([\\w.&*, ]*\\)$")
  (#match? @_wrap "^(Ok|Some)$"))
(function_item body: (block (call_expression function: (identifier) @_wrap arguments: (arguments (struct_expression body: (field_initializer_list (field_initializer value: (call_expression function: (identifier) @_name arguments: (arguments) @_args)) @step_plain)))))
  (#match? @_name "^[A-Z]")
  (#match? @_args "^\\([\\w.&*, ]*\\)$")
  (#match? @_wrap "^(Ok|Some)$"))
(function_item body: (block (let_declaration value: (call_expression function: (scoped_identifier) arguments: (arguments) @_args)) @step_plain)
  (#match? @_args "^\\([\\w.&*, ]*\\)$"))

; Literals the rule of no literals reports (ADR 0058, ADR 0249, R-06): numbers, strings, raw and
; byte strings and characters in a function, also inside a macro call (a format string with fixed
; text counts). `true` and `false` are no literals here. Exceptions: the numbers 0 and 1 (also with
; a suffix, as `0.0` or `1.0`), the empty string, a format string without a letter outside its
; placeholders, the index of a tuple field (`pair.0`), the value of a `const` or `static` item inside
; a function (`const LIMIT: u32 = 99;`; the parts of `2 * 50` still count), the arguments of `cfg!`,
; `env!` and `option_env!`, and what an attribute holds (`#[cfg(feature = "x")]`, `#[doc = "..."]`).
; A constant outside any function counts for nobody. Test code inside a file (`#[cfg(test)]`) is
; left out by the check, not here.
[(integer_literal) (float_literal) (string_literal) (raw_string_literal) (char_literal)
 (boolean_literal)] @operand
(let_declaration pattern: (identifier) @operand)
(let_declaration value: (identifier) @operand)
(call_expression function: (identifier) @operand)
(call_expression function: (scoped_identifier name: (identifier) @operand))
(field_expression value: (identifier) @operand)
(field_expression field: (field_identifier) @operand)
(field_initializer field: (field_identifier) @operand)
(shorthand_field_initializer (identifier) @operand)
([(arguments) (return_expression) (break_expression) (parenthesized_expression)
  (await_expression) (try_expression) (array_expression) (tuple_expression)
  (expression_statement) (unary_expression) (reference_expression) (index_expression)
  (field_initializer) (range_expression) (type_cast_expression)] (identifier) @operand)
(binary_expression [left: (identifier) @operand right: (identifier) @operand])
(assignment_expression [left: (identifier) @operand right: (identifier) @operand])
(compound_assignment_expr [left: (identifier) @operand right: (identifier) @operand])
(for_expression [pattern: (identifier) @operand value: (identifier) @operand])
(match_expression value: (identifier) @operand)
(match_arm value: (identifier) @operand)
(if_expression condition: (identifier) @operand)
(while_expression condition: (identifier) @operand)
(let_condition [pattern: (identifier) @operand value: (identifier) @operand])
(closure_expression body: (identifier) @operand)

; Cognitive complexity (ADR 0048). A structure adds one and one more for every nesting level it
; stands in; `else` and a run of the same boolean operator add one at any depth. `else if` is the
; `if_expression` in an `else_clause`: only its `else` counts, and its body is no deeper than the
; first `if`. Closures nest what is in them but add nothing. A labelled `break` or `continue` adds
; one at any depth. Not counted: `?`, `unsafe`, recursion, `match` arms.
(if_expression) @cognitive
(if_expression) @nesting
(else_clause (if_expression) @continuation)
(else_clause "else" @cognitive_flat)
(for_expression) @cognitive
(for_expression) @nesting
(while_expression) @cognitive
(while_expression) @nesting
(loop_expression) @cognitive
(loop_expression) @nesting
(match_expression) @cognitive
(match_expression) @nesting
(closure_expression) @nesting
(break_expression (label)) @cognitive_flat
(continue_expression (label)) @cognitive_flat
(binary_expression operator: ["&&" "||"] @cognitive_sequence)

; Parameters of a function, without `self`
(function_item parameters: (parameters (parameter) @parameter))

; Plain mapping (ADR 0160, ADR 0135): a function whose body is one struct expression, alone or
; wrapped in `Ok(...)` or `Some(...)`, every field of which only copies a name, a field or the result
; of a method or an associated function with names as arguments (`row.get(0)?`, `Self::new(a, b.c)`,
; `Some(x)`), builds a value and decides nothing. Every statement of a function body is a step; the
; struct expression and each of its fields count as plain if the field is. A function with a `let`,
; a call outside the struct or a field that works is not plain. The checks leave a plain mapping out
; of `CHK-102` (never out of the other rules). A `let` whose value is an associated function with
; names as arguments (`let cols = Cols::new(row);`) is a plain step too.
(function_item body: (block (_) @step (#not-match? @step "^/[/*]")))
(function_item body: (block (struct_expression) @step_plain))
(function_item body: (block (call_expression function: (identifier) @_wrap arguments: (arguments (struct_expression))) @step_plain)
  (#match? @_wrap "^(Ok|Some)$"))
(function_item body: (block (struct_expression body: (field_initializer_list (field_initializer) @step))))
(function_item body: (block (struct_expression body: (field_initializer_list (shorthand_field_initializer) @step @step_plain))))
(function_item body: (block (struct_expression body: (field_initializer_list (field_initializer value: [(identifier) (self) (scoped_identifier) (integer_literal) (float_literal) (boolean_literal)]) @step_plain))))
(function_item body: (block (struct_expression body: (field_initializer_list (field_initializer value: [(identifier) (self) (field_expression value: [(identifier) (self) (field_expression value: [(identifier) (self)])])]) @step_plain))))
(function_item body: (block (struct_expression body: (field_initializer_list (field_initializer value: (call_expression function: (field_expression value: [(identifier) (self) (field_expression value: [(identifier) (self) (field_expression value: [(identifier) (self)])])] field: (field_identifier)) arguments: (arguments) @_args)) @step_plain)))
  (#match? @_args "^\\([\\w.&*, ]*\\)$"))
(function_item body: (block (struct_expression body: (field_initializer_list (field_initializer value: (try_expression (call_expression function: (field_expression value: [(identifier) (self) (field_expression value: [(identifier) (self) (field_expression value: [(identifier) (self)])])] field: (field_identifier)) arguments: (arguments) @_args))) @step_plain)))
  (#match? @_args "^\\([\\w.&*, ]*\\)$"))
(function_item body: (block (struct_expression body: (field_initializer_list (field_initializer value: (call_expression function: (scoped_identifier) arguments: (arguments) @_args)) @step_plain)))
  (#match? @_args "^\\([\\w.&*, ]*\\)$"))
(function_item body: (block (struct_expression body: (field_initializer_list (field_initializer value: (try_expression (call_expression function: (scoped_identifier) arguments: (arguments) @_args))) @step_plain)))
  (#match? @_args "^\\([\\w.&*, ]*\\)$"))
(function_item body: (block (struct_expression body: (field_initializer_list (field_initializer value: (call_expression function: (identifier) @_name arguments: (arguments) @_args)) @step_plain)))
  (#match? @_name "^[A-Z]")
  (#match? @_args "^\\([\\w.&*, ]*\\)$"))
(function_item body: (block (call_expression function: (identifier) @_wrap arguments: (arguments (struct_expression body: (field_initializer_list (field_initializer) @step)))))
  (#match? @_wrap "^(Ok|Some)$"))
(function_item body: (block (call_expression function: (identifier) @_wrap arguments: (arguments (struct_expression body: (field_initializer_list (shorthand_field_initializer) @step @step_plain)))))
  (#match? @_wrap "^(Ok|Some)$"))
(function_item body: (block (call_expression function: (identifier) @_wrap arguments: (arguments (struct_expression body: (field_initializer_list (field_initializer value: [(identifier) (self) (scoped_identifier) (integer_literal) (float_literal) (boolean_literal)]) @step_plain)))))
  (#match? @_wrap "^(Ok|Some)$"))
(function_item body: (block (call_expression function: (identifier) @_wrap arguments: (arguments (struct_expression body: (field_initializer_list (field_initializer value: [(identifier) (self) (field_expression value: [(identifier) (self) (field_expression value: [(identifier) (self)])])]) @step_plain)))))
  (#match? @_wrap "^(Ok|Some)$"))
(function_item body: (block (call_expression function: (identifier) @_wrap arguments: (arguments (struct_expression body: (field_initializer_list (field_initializer value: (call_expression function: (field_expression value: [(identifier) (self) (field_expression value: [(identifier) (self) (field_expression value: [(identifier) (self)])])] field: (field_identifier)) arguments: (arguments) @_args)) @step_plain)))))
  (#match? @_args "^\\([\\w.&*, ]*\\)$")
  (#match? @_wrap "^(Ok|Some)$"))
(function_item body: (block (call_expression function: (identifier) @_wrap arguments: (arguments (struct_expression body: (field_initializer_list (field_initializer value: (try_expression (call_expression function: (field_expression value: [(identifier) (self) (field_expression value: [(identifier) (self) (field_expression value: [(identifier) (self)])])] field: (field_identifier)) arguments: (arguments) @_args))) @step_plain)))))
  (#match? @_args "^\\([\\w.&*, ]*\\)$")
  (#match? @_wrap "^(Ok|Some)$"))
(function_item body: (block (call_expression function: (identifier) @_wrap arguments: (arguments (struct_expression body: (field_initializer_list (field_initializer value: (call_expression function: (scoped_identifier) arguments: (arguments) @_args)) @step_plain)))))
  (#match? @_args "^\\([\\w.&*, ]*\\)$")
  (#match? @_wrap "^(Ok|Some)$"))
(function_item body: (block (call_expression function: (identifier) @_wrap arguments: (arguments (struct_expression body: (field_initializer_list (field_initializer value: (try_expression (call_expression function: (scoped_identifier) arguments: (arguments) @_args))) @step_plain)))))
  (#match? @_args "^\\([\\w.&*, ]*\\)$")
  (#match? @_wrap "^(Ok|Some)$"))
(function_item body: (block (call_expression function: (identifier) @_wrap arguments: (arguments (struct_expression body: (field_initializer_list (field_initializer value: (call_expression function: (identifier) @_name arguments: (arguments) @_args)) @step_plain)))))
  (#match? @_name "^[A-Z]")
  (#match? @_args "^\\([\\w.&*, ]*\\)$")
  (#match? @_wrap "^(Ok|Some)$"))
(function_item body: (block (let_declaration value: (call_expression function: (scoped_identifier) arguments: (arguments) @_args)) @step_plain)
  (#match? @_args "^\\([\\w.&*, ]*\\)$"))

; Literals the rule of no literals reports (ADR 0058, R-06): numbers, strings, raw and byte
; strings and characters in a function, also inside a macro call (a format string with fixed text
; counts). `true` and `false` are no literals here. Exceptions: the numbers 0 and 1 (also with a
; suffix, as `0.0` or `1.0`), the empty string, a format string without a letter outside its placeholders, the index of a tuple field (`pair.0`), the value of
; a `const` or `static` item inside a function (`const LIMIT: u32 = 99;`; the parts of `2 * 50` still
; count), the arguments of `cfg!`, `env!` and `option_env!`, and what an attribute holds (`#[cfg(feature = "x")]`, `#[doc = "..."]`). A constant outside
; any function counts for nobody.
[(integer_literal) (float_literal) (string_literal) (raw_string_literal) (char_literal)] @literal
([(integer_literal) (float_literal)] @literal_exempt (#match? @literal_exempt "^[01](\\.0*)?(_?([iu](8|16|32|64|128|size)|f(32|64)))?$"))
((string_literal) @literal_exempt (#eq? @literal_exempt "\"\""))
; A format string whose fixed parts hold no letter (`"{a}{b}"`, `"{a} {b}"`, `"{x}%"`) holds no text:
; it only joins the values (ADR 0135).
((string_literal) @literal_exempt (#match? @literal_exempt "^\"[^{}\"\\\\\\p{L}]*(\\{[^{}\"]*\\}[^{}\"\\\\\\p{L}]*)+\"$"))
(field_expression field: (integer_literal) @literal_exempt)
; Macros that read the build and decide at compile time: `cfg!(target_os = "macos")`, `env!("CARGO_PKG_VERSION")`.
(macro_invocation macro: (identifier) @_name (token_tree (_) @literal_exempt) (#any-of? @_name "cfg" "env" "option_env"))
(macro_invocation macro: (identifier) @_name (token_tree (token_tree (_) @literal_exempt)) (#any-of? @_name "cfg"))
(const_item value: (_) @literal_exempt)
(static_item value: (_) @literal_exempt)
(attribute_item (attribute value: (_) @literal_exempt))
(attribute_item (attribute arguments: (token_tree (_) @literal_exempt)))
(attribute_item (attribute arguments: (token_tree (token_tree (_) @literal_exempt))))
(inner_attribute_item (attribute value: (_) @literal_exempt))
(inner_attribute_item (attribute arguments: (token_tree (_) @literal_exempt)))
