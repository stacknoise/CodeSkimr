; Java flow captures (ADR 0158): which statements are branches, loops, switches, handlers and
; exits. The reader (crates/adapters/parsing/src/flow.rs) turns them into the tree of statements
; that the flow diagram is drawn from. Golden test: crates/adapters/parsing/tests/java_flow.rs.
; Known simplifications: a `do` loop is drawn with its head in front of the body; `yield` and
; `assert` are plain steps; a lambda or an anonymous class inside a callable is one step of the
; callable around it; try-with-resources is a `try` without its resource list.

; The bodies of callables; the reader takes the outermost one of the symbol it is asked for. The
; body of a lambda may be an expression, which is one step.
(method_declaration body: (_) @body)
(constructor_declaration body: (_) @body)
(compact_constructor_declaration body: (_) @body)
(lambda_expression body: (_) @body)

; Every statement; they tell the statements of a block from the other nodes inside it.
(statement) @statement

; Nodes that only hold statements are no step of their own.
(block) @transparent
(constructor_body) @transparent
(labeled_statement) @transparent

(if_statement
  condition: (_) @condition
  consequence: (_) @then
  alternative: (_)? @otherwise) @branch

(while_statement condition: (_) @condition body: (_) @loop_body) @loop
(do_statement body: (_) @loop_body condition: (_) @condition) @loop
(for_statement body: (_) @loop_body) @loop
(enhanced_for_statement body: (_) @loop_body) @loop

(switch_expression
  condition: (_) @value
  body: (switch_block [(switch_block_statement_group) (switch_rule)]* @section)) @switch
(switch_block_statement_group (switch_label "default")) @default_section
(switch_rule (switch_label "default")) @default_section

(try_statement
  body: (_) @try_body
  (catch_clause body: (_) @handler)*
  (finally_clause (_) @finally)?) @try
(try_with_resources_statement
  body: (_) @try_body
  (catch_clause body: (_) @handler)*
  (finally_clause (_) @finally)?) @try

(synchronized_statement body: (_) @scope_body) @scope

(return_statement) @return
(throw_statement) @throw
(break_statement) @break
(continue_statement) @continue
