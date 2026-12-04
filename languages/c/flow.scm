; C flow captures (ADR 0158, ADR 0174): which statements of a function are branches, loops,
; switches and exits. The reader (crates/adapters/parsing/src/flow.rs) turns them into the tree
; of statements that the flow diagram is drawn from. Golden test:
; crates/adapters/parsing/tests/c_flow.rs.
; A statement is every node directly inside a block, the statements of a `case`, and the body of
; an `else`; a declaration is a plain step, as is a `goto`.
; Known simplifications: a `do` loop is drawn with its head in front of the body; a label is no
; step of its own (the statement after it is); code between `#if` lines is one step of the
; function, so a `return` inside it is not drawn as an exit; `default` is the section of its own
; kind, a label without statements is an empty section that falls through.

; The body of a function; the reader takes the outermost one of the symbol it is asked for.
(function_definition body: (_) @body)

(compound_statement (_) @statement)
; the statements after a label (the `value` of the case is no statement)
(case_statement [
  (attributed_statement) (break_statement) (compound_statement) (continue_statement) (declaration) (do_statement) (expression_statement) (for_statement) (goto_statement) (if_statement) (labeled_statement) (return_statement) (switch_statement) (type_definition) (while_statement)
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

(switch_statement
  condition: (_) @value
  body: (compound_statement (case_statement)* @section)) @switch
(case_statement "default") @default_section

(return_statement) @return
(break_statement) @break
(continue_statement) @continue
