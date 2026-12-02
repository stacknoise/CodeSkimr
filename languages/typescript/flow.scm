; TypeScript, TSX and JavaScript flow captures (ADR 0158): which statements are branches, loops,
; switches, handlers and exits. The reader (crates/adapters/parsing/src/flow.rs) turns them into the
; tree of statements that the flow diagram is drawn from. Golden test: crates/adapters/parsing/tests/ecmascript_flow.rs.
; The same file serves the packs typescript, tsx and javascript (they share these node names).
; Known simplifications: a `do` loop is drawn with its head in front of the body; labels and `with`
; are plain steps; `for await` is a `for ... of` loop; a function, an arrow function or a class
; inside a callable is one step of the callable around it; `yield` and `await` are plain steps.

; The bodies of callables; the reader takes the outermost one of the symbol it is asked for. The
; body of an arrow function may be an expression, which is one step.
(function_declaration body: (_) @body)
(generator_function_declaration body: (_) @body)
(function_expression body: (_) @body)
(generator_function body: (_) @body)
(method_definition body: (_) @body)
(arrow_function body: (_) @body)

; Every statement; they tell the statements of a block from the other nodes inside it.
(statement) @statement

; Nodes that only hold statements are no step of their own.
(statement_block) @transparent
(else_clause) @transparent
(labeled_statement) @transparent

(if_statement
  condition: (_) @condition
  consequence: (_) @then
  alternative: (_)? @otherwise) @branch

(while_statement condition: (_) @condition body: (_) @loop_body) @loop
(do_statement body: (_) @loop_body condition: (_) @condition) @loop
(for_statement body: (_) @loop_body) @loop
(for_in_statement body: (_) @loop_body) @loop

(switch_statement
  value: (_) @value
  body: (switch_body [(switch_case) (switch_default)]* @section)) @switch
(switch_default) @default_section

(try_statement
  body: (_) @try_body
  handler: (catch_clause body: (_) @handler)?
  finalizer: (finally_clause body: (_) @finally)?) @try

(return_statement) @return
(throw_statement) @throw
(break_statement) @break
(continue_statement) @continue
