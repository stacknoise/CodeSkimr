; R syntax highlighting for the UI (capture names follow the usual Tree-sitter convention).

(comment) @comment
[(integer) (float) (complex)] @number
(string) @string
(string (string_content (escape_sequence) @string.escape))
[(true) (false)] @constant.builtin
[(null) (inf) (nan) (na) (dots) (dot_dot_i)] @constant.builtin

; Functions: a name assigned a function, and calls.
(binary_operator lhs: (identifier) @function operator: ["<-" "=" "<<-"] rhs: (function_definition))
(call function: (identifier) @function.call)
(call function: (namespace_operator rhs: (identifier) @function.call))
(call function: (extract_operator rhs: (identifier) @function.call))
(namespace_operator lhs: (identifier) @type)
; `return` is an ordinary function in R, but it reads as a keyword.
((call function: (identifier) @keyword)
  (#eq? @keyword "return"))

(function_definition name: "function" @keyword)
["in" "if" "else" "while" "repeat" "for" (next) (break)] @keyword
