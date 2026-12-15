; Go declarations -> symbol kinds (blueprint 8.1, ADR 0207). The comments directly above a
; declaration are its documentation (`doc_before_declaration`, `doc_wrappers` in language.toml:
; `type T struct{}` is a `type_declaration` around the `type_spec`). Visibility is a name rule of
; language.toml (a capital letter), not a keyword. Package-level `var` is no symbol (there is no
; `variable` kind); local types and functions are symbols of their enclosing function.

; Package: the file closes it.
(source_file (package_clause (package_identifier) @name) @symbol.namespace) @scope_end

; Types
(type_spec name: (type_identifier) @name type: (struct_type)) @symbol.struct
(type_spec name: (type_identifier) @name type: (interface_type)) @symbol.interface
(type_spec name: (type_identifier) @name type: [
  (type_identifier) (qualified_type) (pointer_type) (slice_type) (array_type) (map_type)
  (channel_type) (function_type) (generic_type) (parenthesized_type)]) @symbol.type_alias
(type_alias name: (type_identifier) @name) @symbol.type_alias

; Callables
((function_declaration name: (identifier) @name) @symbol.function (#not-eq? @name "_"))
(method_elem name: (field_identifier) @name) @symbol.method

; A method belongs to the type of its receiver (`func (a *A) Run()` is `A.Run`), also a pointer or
; generic receiver (ADR 0042).
(method_declaration
  receiver: (parameter_list
    (parameter_declaration
      type: [(type_identifier) @owner
             (generic_type type: (type_identifier) @owner)
             (pointer_type [(type_identifier) @owner (generic_type type: (type_identifier) @owner)])]))
  name: (field_identifier) @name) @symbol.method

; The type that a callable returns (ADR 0231): one result that is a type name, also behind a pointer
; or a package name. Several results, slices, maps, function types and generics report none.
(function_declaration
  name: (identifier) @name
  result: [(type_identifier) @return_type
           (qualified_type name: (type_identifier) @return_type)
           (pointer_type [(type_identifier) @return_type
                          (qualified_type name: (type_identifier) @return_type)])]) @symbol.function
(method_declaration
  name: (field_identifier) @name
  result: [(type_identifier) @return_type
           (qualified_type name: (type_identifier) @return_type)
           (pointer_type [(type_identifier) @return_type
                          (qualified_type name: (type_identifier) @return_type)])]) @symbol.method
(method_elem
  name: (field_identifier) @name
  result: [(type_identifier) @return_type
           (qualified_type name: (type_identifier) @return_type)
           (pointer_type [(type_identifier) @return_type
                          (qualified_type name: (type_identifier) @return_type)])]) @symbol.method

; Fields. A declaration with one name is the symbol; with several names (`A, B int`) every name is.
((field_declaration . name: (field_identifier) @name . type: (_)) @symbol.field (#not-eq? @name "_"))
((field_declaration name: (field_identifier) @name @symbol.field . name: (field_identifier)) (#not-eq? @name "_"))
((field_declaration name: (field_identifier) . name: (field_identifier) @name @symbol.field) (#not-eq? @name "_"))
; An embedded field is named after its type.
((field_declaration !name type: [
  (type_identifier) @name
  (pointer_type [(type_identifier) @name (qualified_type name: (type_identifier) @name)])
  (qualified_type name: (type_identifier) @name)
  (generic_type type: [(type_identifier) @name (qualified_type name: (type_identifier) @name)])]) @symbol.field (#not-eq? @name "_"))

; Constants, with the same treatment of several names (`const A, B = 1, 2`).
((const_spec . name: (identifier) @name .) @symbol.constant (#not-eq? @name "_"))
((const_spec . name: (identifier) @name . type: (_)) @symbol.constant (#not-eq? @name "_"))
((const_spec . name: (identifier) @name . value: (_)) @symbol.constant (#not-eq? @name "_"))
((const_spec name: (identifier) @name @symbol.constant . (identifier)) (#not-eq? @name "_"))
((const_spec "," . name: (identifier) @name @symbol.constant) (#not-eq? @name "_"))
