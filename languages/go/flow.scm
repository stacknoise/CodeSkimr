; Go flow captures (ADR 0158, ADR 0207): which statements are branches, loops, switches and exits.
; The reader (crates/adapters/parsing/src/flow.rs) turns them into the tree of statements that the
; flow diagram is drawn from. Golden test: crates/adapters/parsing/tests/go_flow.rs.
; A statement is every node directly inside a `statement_list`. Known simplifications: `go`, `defer`,
; `goto`, `fallthrough` and `panic(...)` are plain steps; a function literal inside a function is one
; step of the function around it; the initializer of an `if` or `switch` is not drawn.

; The bodies of callables; the reader takes the outermost one of the symbol it is asked for.
(function_declaration body: (_) @body)
(method_declaration body: (_) @body)
(func_literal body: (_) @body)

; The list of statements of a block or of a case holds the statements.
(statement_list) @statement
(statement_list (_) @statement)

; Nodes that only hold statements are no step of their own.
(block) @transparent
(statement_list) @transparent
; A comment between statements has no statements inside it, so it adds nothing.
(comment) @transparent

(if_statement
  condition: (_) @condition
  consequence: (_) @then
  alternative: (_)? @otherwise) @branch

(for_statement body: (_) @loop_body) @loop

(expression_switch_statement
  value: (_)? @value
  [(expression_case) (default_case)]* @section) @switch
(type_switch_statement
  value: (_) @value
  [(type_case) (default_case)]* @section) @switch
(select_statement [(communication_case) (default_case)]* @section) @switch
(default_case) @default_section

(return_statement) @return
(break_statement) @break
(continue_statement) @continue
