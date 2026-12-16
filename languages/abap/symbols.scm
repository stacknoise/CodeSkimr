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

; The result type of a method (ADR 0206): `RETURNING VALUE(r) TYPE REF TO zcl_y` names the type
; `zcl_y`. A method of an interface is a symbol where it is declared, so the result type is captured
; with the symbol. A method of a class is a symbol at its implementation, which does not repeat the
; result; the pattern has no `@symbol` but the class (`@owner`) and the method (`@name`), so the
; adapter gives the implementation of that method of that class the type.
(interface_definition (methods_declaration (method_entry
  name: (identifier) @name
  (identifier) @_returning . (identifier) @_value . [(text_symbol_key) (parenthesized_group)]
  . (identifier) @_type . (identifier) @_ref . (identifier) @_to . (identifier) @return_type
  (#match? @_returning "^(?i)returning$")
  (#match? @_value "^(?i)value$")
  (#match? @_type "^(?i)type$")
  (#match? @_ref "^(?i)ref$")
  (#match? @_to "^(?i)to$")) @symbol.method))
(class_definition name: (identifier) @owner (methods_declaration (method_entry
  name: (identifier) @name
  (identifier) @_returning . (identifier) @_value . [(text_symbol_key) (parenthesized_group)]
  . (identifier) @_type . (identifier) @_ref . (identifier) @_to . (identifier) @return_type
  (#match? @_returning "^(?i)returning$")
  (#match? @_value "^(?i)value$")
  (#match? @_type "^(?i)type$")
  (#match? @_ref "^(?i)ref$")
  (#match? @_to "^(?i)to$"))))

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

; Attributes of a class or an interface: `DATA` and `CLASS-DATA` in the definition (a variable in a
; method is no symbol) are fields, `TYPES` are type aliases (ADR 0204). Structures are grouped like
; the constants (ADR 0129): `BEGIN OF s` is the symbol `s` and opens a group, `END OF s` closes it.
(class_definition (data_declaration ["data" "class-data"]
  (declaration_entry name: (identifier) @name . (identifier) @_second
    (#not-match? @_second "^(?i)of$")) @symbol.field))
(class_definition (data_declaration ["data" "class-data"]
  (declaration_entry name: (identifier) @_begin . (identifier) @_of . (identifier) @name
    (#match? @_begin "^(?i)begin$")
    (#match? @_of "^(?i)of$")) @symbol.field @group.open))
(class_definition (data_declaration ["data" "class-data"]
  (declaration_entry name: (identifier) @name . (identifier) @_of
    (#match? @name "^(?i)end$")
    (#match? @_of "^(?i)of$")) @symbol.field @group.close))
(class_definition (data_declaration "types"
  (declaration_entry name: (identifier) @name . (identifier) @_second
    (#not-match? @_second "^(?i)of$")) @symbol.type_alias))
(class_definition (data_declaration "types"
  (declaration_entry name: (identifier) @_begin . (identifier) @_of . (identifier) @name
    (#match? @_begin "^(?i)begin$")
    (#match? @_of "^(?i)of$")) @symbol.type_alias @group.open))
(class_definition (data_declaration "types"
  (declaration_entry name: (identifier) @name . (identifier) @_of
    (#match? @name "^(?i)end$")
    (#match? @_of "^(?i)of$")) @symbol.type_alias @group.close))
(interface_definition (data_declaration ["data" "class-data"]
  (declaration_entry name: (identifier) @name . (identifier) @_second
    (#not-match? @_second "^(?i)of$")) @symbol.field))
(interface_definition (data_declaration ["data" "class-data"]
  (declaration_entry name: (identifier) @_begin . (identifier) @_of . (identifier) @name
    (#match? @_begin "^(?i)begin$")
    (#match? @_of "^(?i)of$")) @symbol.field @group.open))
(interface_definition (data_declaration ["data" "class-data"]
  (declaration_entry name: (identifier) @name . (identifier) @_of
    (#match? @name "^(?i)end$")
    (#match? @_of "^(?i)of$")) @symbol.field @group.close))
(interface_definition (data_declaration "types"
  (declaration_entry name: (identifier) @name . (identifier) @_second
    (#not-match? @_second "^(?i)of$")) @symbol.type_alias))
(interface_definition (data_declaration "types"
  (declaration_entry name: (identifier) @_begin . (identifier) @_of . (identifier) @name
    (#match? @_begin "^(?i)begin$")
    (#match? @_of "^(?i)of$")) @symbol.type_alias @group.open))
(interface_definition (data_declaration "types"
  (declaration_entry name: (identifier) @name . (identifier) @_of
    (#match? @name "^(?i)end$")
    (#match? @_of "^(?i)of$")) @symbol.type_alias @group.close))

; Events of a class or an interface (`EVENTS clicked`, ADR 0206): a statement of the definition.
(class_definition (statement . (identifier) @_events . (identifier) @name
  (#match? @_events "^(?i)events$")) @symbol.event)
(interface_definition (statement . (identifier) @_events . (identifier) @name
  (#match? @_events "^(?i)events$")) @symbol.event)
