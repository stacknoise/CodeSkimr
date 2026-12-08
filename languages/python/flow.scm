; Python flow captures (ADR 0158): which statements are branches, loops, matches, handlers and
; exits. The reader (crates/adapters/parsing/src/flow.rs) turns them into the tree of statements
; that the flow diagram is drawn from. Golden test: crates/adapters/parsing/tests/python_flow.rs.
; Known simplifications: the `else` of a loop is not drawn; `with` is a step with its body below;
; `assert`, `yield` and `await` are plain steps; a lambda or a nested `def` inside a callable
; is one step of the callable around it; the `else` of a `try` follows its body.
; A `try` with `except` and `else` matches twice (once with the handlers, once with the `else`
; body); the reader merges the matches of one node, so the parts add up and are not doubled.

; The bodies of callables; the reader takes the outermost one of the symbol it is asked for.
(function_definition body: (_) @body)
(lambda body: (_) @body)

; Python has no statement supertype: a statement is every node directly inside a block, and the
; block that stands after `else`, `case` or `with`.
(block (_) @statement)
(else_clause body: (_) @statement)
(case_clause consequence: (_) @statement)

; Nodes that only hold statements are no step of their own.
(block) @transparent
(else_clause) @transparent
(with_statement body: (_) @statement)
(with_statement body: (_) @scope_body) @scope
(comment) @transparent

; An `if` with a first alternative; later alternatives hang below an `elif`, so the chain nests
; the way the other packs nest an `else if`.
(if_statement
  condition: (_) @condition
  consequence: (_) @then
  .
  alternative: (_) @otherwise) @branch
(if_statement
  condition: (_) @condition
  consequence: (_) @then) @branch
(if_statement
  (elif_clause
    condition: (_) @condition
    consequence: (_) @then) @branch
  .
  (_) @otherwise)
(if_statement
  (elif_clause
    condition: (_) @condition
    consequence: (_) @then) @branch .)

(while_statement condition: (_) @condition body: (_) @loop_body) @loop
(for_statement body: (_) @loop_body) @loop

(match_statement
  subject: (_) @value
  body: (block (case_clause)* @section)) @switch
(case_clause (case_pattern . "_" .)) @default_section

(try_statement
  body: (_) @try_body
  (else_clause body: (_) @try_body)?
  (except_clause (block) @handler)*
  (finally_clause (block) @finally)?) @try

(return_statement) @return
(raise_statement) @throw
(break_statement) @break
(continue_statement) @continue
