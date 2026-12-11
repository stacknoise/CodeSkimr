; C# flow captures (ADR 0158): which statements are branches, loops, switches, handlers and exits.
; The reader (crates/adapters/parsing/src/flow.rs) turns them into the tree of statements that
; the flow diagram is drawn from. Golden test: crates/adapters/parsing/tests/csharp_flow.rs.
; `using`, `await using`, `lock`, `checked`, `fixed` and `unsafe` are a step with their body below.
; Known simplifications: a `do` loop is drawn with its head in front of the body; `goto`, labels
; and `yield` are plain steps; a lambda or a local function is one step of the callable around it.

; The bodies of callables; the reader takes the outermost one of the symbol it is asked for.
(method_declaration body: (_) @body)
(constructor_declaration body: (_) @body)
(local_function_statement body: (_) @body)
(accessor_declaration body: (_) @body)

; Every statement; they tell the statements of a block from the other nodes inside it.
(statement) @statement

; Nodes that only hold statements are no step of their own.
(block) @transparent
(labeled_statement) @transparent

(if_statement
  condition: (_) @condition
  consequence: (_) @then
  alternative: (_)? @otherwise) @branch

(while_statement condition: (_) @condition body: (_) @loop_body) @loop
(do_statement body: (_) @loop_body condition: (_) @condition) @loop
(for_statement body: (_) @loop_body) @loop
(foreach_statement body: (_) @loop_body) @loop

(switch_statement
  value: (_) @value
  body: (switch_body (switch_section)* @section)) @switch
(switch_section "default") @default_section

(try_statement
  body: (_) @try_body
  (catch_clause body: (_) @handler)*
  (finally_clause (_) @finally)?) @try

; A `using` declaration is a step that is never merged with the steps around it.
(local_declaration_statement "using") @alone

; Statements that open a scope: the head is a step of its own that marks the whole block.
(using_statement body: (_) @scope_body) @scope
(lock_statement (_) @scope_body .) @scope
(checked_statement (block) @scope_body) @scope
(fixed_statement (_) @scope_body .) @scope
(unsafe_statement (block) @scope_body) @scope

(return_statement) @return
(throw_statement) @throw
(break_statement) @break
(continue_statement) @continue
