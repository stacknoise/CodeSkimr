; Swift metrics captures (ADR 0015, basic tier: comments and decision points, no Halstead counts).
; Counted: if, guard, loops (`for`, `while`, `repeat`), every `case` of a switch (a case with several patterns counts once, `default` not),
; `catch`, `?:`, `??`, `&&`, `||`.
[(comment) (multiline_comment)] @comment

(if_statement "if" @decision)
(guard_statement "guard" @decision)
(for_statement "for" @decision)
(while_statement "while" @decision)
(repeat_while_statement "while" @decision)
(switch_entry . (switch_pattern) @decision)
(catch_block (catch_keyword) @decision)
(ternary_expression "?" @decision)
(nil_coalescing_expression "??" @decision)
(conjunction_expression "&&" @decision)
(disjunction_expression "||" @decision)
