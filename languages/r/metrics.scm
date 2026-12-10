; R metrics captures (ADR 0015, basic tier: comments and decision points, no Halstead counts).
; Counted: `if`, the loops `for`, `while` and `repeat`, `&&` and `||`. The vectorised `&` and `|`
; are no branches and not counted.
(comment) @comment

(if_statement "if" @decision)
(for_statement "for" @decision)
(while_statement "while" @decision)
(repeat_statement "repeat" @decision)
(binary_operator operator: ["&&" "||"] @decision)
