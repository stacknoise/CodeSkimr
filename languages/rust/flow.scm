; Rust flow captures (ADR 0158): which expressions of a function are branches, loops, matches and
; exits. The reader (crates/adapters/parsing/src/flow.rs) turns them into the tree of statements
; that the flow diagram is drawn from. Golden test: crates/adapters/parsing/tests/rust_flow.rs.
; Rust has no statement supertype: a statement is every node directly inside a block, and the
; node inside an `expression_statement` (so `return x;` and `if a { }` are told apart).
; Known simplifications: `?`, `let ... else` and macros such as `panic!` are plain steps; a closure
; or an `async` block inside a function is one step of the function around it.

; The bodies of callables; the reader takes the outermost one of the symbol it is asked for. The
; body of a closure may be an expression, which is one step.
(function_item body: (_) @body)
(closure_expression body: (_) @body)

(block (_) @statement)
(expression_statement (_) @statement)
(else_clause [(block) (if_expression)] @statement)
(match_arm value: (_) @statement)
(unsafe_block (block) @statement)

; Nodes that only hold statements are no step of their own.
(block) @transparent
(expression_statement) @transparent
(else_clause) @transparent
(unsafe_block) @transparent
; A comment between statements has no statements inside it, so it adds nothing.
(line_comment) @transparent
(block_comment) @transparent

(if_expression
  condition: (_) @condition
  consequence: (_) @then
  alternative: (_)? @otherwise) @branch

(while_expression condition: (_) @condition body: (_) @loop_body) @loop
(loop_expression body: (_) @loop_body) @loop
(for_expression body: (_) @loop_body) @loop

(match_expression
  value: (_) @value
  body: (match_block (match_arm)* @section)) @switch
(match_arm pattern: (match_pattern . "_" .)) @default_section

(return_expression) @return
(break_expression) @break
(continue_expression) @continue
