; Dart metrics captures (ADR 0015, basic tier: comments and decision points, no Halstead counts).
; Counted: if (also as collection element), loops (`for` also as element, `while`, `do`), every
; `case` of a switch, `catch`, `?:`, `??`, `&&`, `||`.
[(comment) (documentation_comment)] @comment

(if_statement "if" @decision)
(if_element "if" @decision)
(for_statement "for" @decision)
(for_element "for" @decision)
(while_statement "while" @decision)
(do_statement "do" @decision)
(switch_statement_case "case" @decision)
(switch_expression_case) @decision
(catch_clause "catch" @decision)
(conditional_expression "?" @decision)
(if_null_expression "??" @decision)
(logical_and_expression "&&" @decision)
(logical_or_expression "||" @decision)
