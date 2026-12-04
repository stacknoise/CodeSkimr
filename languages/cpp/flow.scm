; C++ flow captures (ADR 0158, ADR 0174): which statements of a function are branches, loops,
; switches, handlers and exits. It follows `languages/c/flow.scm` (the grammars differ in the
; conditions and in what a function body may be, so the file is its own). The reader
; (crates/adapters/parsing/src/flow.rs) turns the captures into the tree of statements that the
; flow diagram is drawn from. Golden test: crates/adapters/parsing/tests/cpp_flow.rs.
; A statement is every node directly inside a block, the statements of a `case`, and the body of
; an `else`; a declaration is a plain step, as is a `goto`.
; Known simplifications: a `do` loop is drawn with its head in front of the body; a label is no
; step of its own (the statement after it is); code between `#if` lines is one step of the
; function; a lambda or a local class inside a function is one step of the function around it;
; `co_return` is a `return`, `co_await` and `co_yield` are plain steps; a function try block is
; read as its body.

; The bodies of callables; the reader takes the outermost one of the symbol it is asked for. The
; body of a function may be a try block, which holds the block and the handlers.
(function_definition body: (_) @body)
(lambda_expression body: (_) @body)

(compound_statement (_) @statement)
; the statements after a label (the `value` of the case is no statement)
(case_statement [
  (attributed_statement) (break_statement) (co_return_statement) (co_yield_statement) (compound_statement) (continue_statement) (declaration) (do_statement) (expression_statement) (for_range_loop) (for_statement) (goto_statement) (if_statement) (labeled_statement) (return_statement) (switch_statement) (throw_statement) (try_statement) (type_definition) (while_statement)
  ] @statement)
(else_clause (statement) @statement)
(labeled_statement [(statement) (declaration)] @statement)

; Nodes that only hold statements are no step of their own.
(compound_statement) @transparent
(else_clause) @transparent
(labeled_statement) @transparent
; A comment between statements has no statements inside it, so it adds nothing.
(comment) @transparent

(if_statement
  condition: (_) @condition
  consequence: (_) @then
  alternative: (_)? @otherwise) @branch

(while_statement condition: (_) @condition body: (_) @loop_body) @loop
(do_statement body: (_) @loop_body condition: (_) @condition) @loop
(for_statement body: (_) @loop_body) @loop
(for_range_loop body: (_) @loop_body) @loop

(switch_statement
  condition: (_) @value
  body: (compound_statement (case_statement)* @section)) @switch
(case_statement "default") @default_section

(try_statement
  body: (_) @try_body
  (catch_clause body: (_) @handler)*) @try

(return_statement) @return
(co_return_statement) @return
(throw_statement) @throw
(break_statement) @break
(continue_statement) @continue
