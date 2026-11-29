; ABAP occurrences (basic tier: calls by name only, ADR 0113).
; `PERFORM form`
(statement . (identifier) @_keyword . (identifier) @name
  (#match? @_keyword "^(?i)perform$")) @reference.call

; `CALL METHOD cls=>method` and `CALL METHOD obj->method`
(statement . (identifier) @_call . (identifier) @_method (operator) . (identifier) @name
  (#match? @_call "^(?i)call$")
  (#match? @_method "^(?i)method$")) @reference.call

; `name( ... )`, `cls=>name( ... )` and `obj->name( ... )`: an identifier right before a bracket
(statement (identifier) @name . (parenthesized_group)
  (#not-match? @name "^(?i)(data|final|field-symbol|new|cond|switch|conv|ref|value|reduce|filter|exact|corresponding|boolc|xsdbool|lines|line_exists|line_index|cast|let|for|abs|strlen|to_upper|to_lower)$")) @reference.call

; `cls=>name` and `zif=>name` without a bracket: a static attribute or a constant (a read; with a
; bracket the name is a call, see above).
(statement (identifier) . (operator) @_static . (identifier) @name
  (#eq? @_static "=>")) @reference.read

; A bare name that the same file declares as a constant (`file_bound_kinds` in `language.toml`,
; ADR 0129): `gc_max` inside the class, and `c_style-width` for a component of a structure. The
; adapter keeps the occurrence only if the name is a symbol of the file.
; Not after `OF`: `BEGIN OF s`, `END OF s` and `TYPE TABLE OF t` name no read.
((_) @_before . (identifier) @name @reference.read @file_bound
  (#not-match? @_before "^(?i)of$"))
(_ . (identifier) @name @reference.read @file_bound)
