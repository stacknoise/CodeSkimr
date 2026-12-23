; Kotlin flow captures (ADR 0158): which statements are branches, loops, `when` expressions,
; handlers and exits. The reader (crates/adapters/parsing/src/flow.rs) turns them into the tree of
; statements that the flow diagram is drawn from. Golden test: crates/adapters/parsing/tests/kotlin_flow.rs.
; The grammar has no statement supertype and no fields except on `if`: a statement is every node
; directly inside `statements` or a `control_structure_body`, and the exits are told apart by the
; keyword that their text begins with.
; Known simplifications: a `do` loop is drawn with its condition in front of the body; `?: return`
; and `?: throw` are plain steps; `repeat`, `forEach` and other calls with a lambda are one step;
; a lambda, an anonymous function, a local function or an `object` inside a callable is one step
; of the callable around it; the grammar reads the body of a `for` or `while` that starts on the
; next line, without braces, as a statement behind the loop (the loop then shows no body).

; The bodies of callables; the reader takes the outermost one of the symbol it is asked for. The
; body of a function may be an expression (`= x + 1`), which is one step.
(function_declaration (function_body) @body)
(anonymous_function (function_body) @body)
(secondary_constructor (statements) @body)
(lambda_literal (statements) @body)

; Every statement; they tell the statements of a block from the other nodes inside it.
(function_body (_) @statement)
(statements (_) @statement)
(control_structure_body (_) @statement)
(when_entry (control_structure_body) @statement)
(catch_block (statements) @statement)
(finally_block (statements) @statement)

; Nodes that only hold statements are no step of their own. A label, an annotation and a comment
; hold none, so they add nothing.
(function_body) @transparent
(statements) @transparent
(control_structure_body) @transparent
(catch_block) @transparent
(finally_block) @transparent
(label) @transparent
(annotation) @transparent
(line_comment) @transparent
(multiline_comment) @transparent

(if_expression
  condition: (_) @condition
  consequence: (_) @then
  alternative: (_)? @otherwise) @branch

(while_statement (control_structure_body) @loop_body) @loop
(do_while_statement (control_structure_body) @loop_body . (_) @condition) @loop
(for_statement (control_structure_body)? @loop_body) @loop

(when_expression
  (when_subject)? @value
  (when_entry)* @section) @switch
(when_entry "else") @default_section

(try_expression
  (statements)? @try_body
  (catch_block)* @handler
  (finally_block)? @finally) @try

((jump_expression) @throw (#match? @throw "^throw"))
((jump_expression) @return (#match? @return "^return"))
((jump_expression) @break (#match? @break "^break"))
((jump_expression) @continue (#match? @continue "^continue"))
