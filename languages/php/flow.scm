; PHP flow captures (ADR 0158, ADR 0210): which statements are branches, loops, switches, handlers
; and exits. The reader (crates/adapters/parsing/src/flow.rs) turns them into the tree of
; statements that the flow diagram is drawn from.
; Known simplifications: a `do` loop is drawn with its head in front of the body; an `elseif`
; clause is not drawn as a branch of its own (the first `else` or `elseif` is the other way);
; `match` is one step; `yield` and `goto` are plain steps; a closure or an anonymous class inside
; a callable is one step of the callable around it.

; The bodies of callables; the reader takes the outermost one of the symbol it is asked for.
(function_definition body: (_) @body)
(method_declaration body: (_) @body)
(anonymous_function body: (_) @body)
(arrow_function body: (_) @body)

; Every statement; they tell the statements of a block from the other nodes inside it.
(statement) @statement
(else_clause (statement) @statement)

; Nodes that only hold statements are no step of their own.
(compound_statement) @transparent
(colon_block) @transparent
(else_clause) @transparent
(else_if_clause) @transparent

(if_statement
  condition: (_) @condition
  body: (_) @then
  alternative: (_)? @otherwise) @branch

(while_statement condition: (_) @condition body: (_) @loop_body) @loop
(do_statement body: (_) @loop_body condition: (_) @condition) @loop
(for_statement body: (_) @loop_body) @loop
(foreach_statement body: (_) @loop_body) @loop

(switch_statement
  condition: (_) @value
  body: (switch_block [(case_statement) (default_statement)]* @section)) @switch
(default_statement) @default_section

(try_statement
  body: (_) @try_body
  (catch_clause body: (_) @handler)*
  (finally_clause body: (_) @finally)?) @try

(return_statement) @return
(break_statement) @break
(continue_statement) @continue
(expression_statement (throw_expression)) @throw
