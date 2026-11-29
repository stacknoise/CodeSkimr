; ABAP declarations -> symbol kinds (basic tier, ADR 0113).
(class_definition name: (identifier) @name) @symbol.class
(interface_definition name: (identifier) @name) @symbol.interface
(form_definition name: (identifier) @name) @symbol.function
(function_definition name: (identifier) @name) @symbol.function
(module_definition name: (identifier) @name) @symbol.function

; `CLASS c IMPLEMENTATION` is no symbol but a container (ADR 0039): its methods belong to the class
; the block names, which is declared before it in the same file or in another one.
(class_implementation name: (identifier) @name) @container

; A method is a symbol where it is implemented. `METHOD zif~name` has two names; the last one is the
; method, the interface only qualifies it.
(method_implementation name: (identifier) @name) @symbol.method
(method_implementation "~" . (identifier) @name) @symbol.method

; The methods of an interface have no implementation, so the declaration is the symbol.
(interface_definition (methods_declaration (method_entry name: (identifier) @name) @symbol.method))

; `CONSTANTS` is a data declaration with the keyword first; a chain (`CONSTANTS: a ..., b ...`) has
; one entry per constant, and the entry (name, type, value) is the signature `find_constants` shows.
; The grammar is flat, so `BEGIN OF s` and `END OF s` of a structure are entries too (ADR 0129):
; the first one is the constant `s` and opens a group, so the components after it are named
; `s-a` (`group_separator` in `language.toml`); the second one closes the group and is no symbol.
(data_declaration "constants"
  (declaration_entry name: (identifier) @name . (identifier) @_second
    (#not-match? @_second "^(?i)of$")) @symbol.constant)
(data_declaration "constants"
  (declaration_entry name: (identifier) @_begin . (identifier) @_of . (identifier) @name
    (#match? @_begin "^(?i)begin$")
    (#match? @_of "^(?i)of$")) @symbol.constant @group.open)
(data_declaration "constants"
  (declaration_entry name: (identifier) @name . (identifier) @_of
    (#match? @name "^(?i)end$")
    (#match? @_of "^(?i)of$")) @symbol.constant @group.close)
