; Go occurrences -> reference kinds (blueprint 9.2, ADR 0207; level 1: names only, the resolver decides).
; Declarations are not occurrences. Embedding a type in a struct or an interface is `inherit`; Go has
; no `implements`, so `implement` only comes from level 2. Alternatives are written inside their parent.

; Calls
(call_expression function: (identifier) @name) @reference.call
(call_expression function: (selector_expression field: (field_identifier) @name)) @reference.call
(call_expression function: (index_expression operand: (identifier) @name)) @reference.call

; Embedding: an unnamed field of a struct, a type element of an interface
(field_declaration !name type: [
  (type_identifier) @name
  (pointer_type [(type_identifier) @name (qualified_type name: (type_identifier) @name)])
  (qualified_type name: (type_identifier) @name)
  (generic_type type: [(type_identifier) @name (qualified_type name: (type_identifier) @name)])]) @reference.inherit
(interface_type
  (type_elem [(type_identifier) @name (qualified_type name: (type_identifier) @name)])) @reference.inherit

; Type uses: the places where a type stands (a declared name is no use)
(parameter_declaration type: (type_identifier) @name) @reference.type_use
(variadic_parameter_declaration type: (type_identifier) @name) @reference.type_use
(field_declaration name: (_) type: (type_identifier) @name) @reference.type_use
(var_spec type: (type_identifier) @name) @reference.type_use
(const_spec type: (type_identifier) @name) @reference.type_use
(type_spec type: (type_identifier) @name) @reference.type_use
(type_alias type: (type_identifier) @name) @reference.type_use
(composite_literal type: (type_identifier) @name) @reference.type_use
(type_assertion_expression type: (type_identifier) @name) @reference.type_use
(type_conversion_expression type: (type_identifier) @name) @reference.type_use
(type_instantiation_expression type: (type_identifier) @name) @reference.type_use
(type_case type: (type_identifier) @name) @reference.type_use
(function_declaration result: (type_identifier) @name) @reference.type_use
(method_declaration result: (type_identifier) @name) @reference.type_use
(method_elem result: (type_identifier) @name) @reference.type_use
(function_type result: (type_identifier) @name) @reference.type_use
(func_literal result: (type_identifier) @name) @reference.type_use
(pointer_type (type_identifier) @name) @reference.type_use
(slice_type element: (type_identifier) @name) @reference.type_use
(array_type element: (type_identifier) @name) @reference.type_use
(implicit_length_array_type element: (type_identifier) @name) @reference.type_use
(map_type [key: (type_identifier) @name value: (type_identifier) @name]) @reference.type_use
(channel_type value: (type_identifier) @name) @reference.type_use
(generic_type type: (type_identifier) @name) @reference.type_use
(type_arguments (type_elem (type_identifier) @name)) @reference.type_use
(type_constraint (type_identifier) @name) @reference.type_use
(parenthesized_type (type_identifier) @name) @reference.type_use
(qualified_type name: (type_identifier) @name) @reference.type_use

; Writes
(assignment_statement
  left: (expression_list [(identifier) @name (selector_expression field: (field_identifier) @name)])) @reference.write
(inc_statement [(identifier) @name (selector_expression field: (field_identifier) @name)]) @reference.write

; Reads: names in value positions (not the name of a call, not an assignment target)
(argument_list [(identifier) @name (selector_expression field: (field_identifier) @name)]) @reference.read
(return_statement
  (expression_list [(identifier) @name (selector_expression field: (field_identifier) @name)])) @reference.read
(assignment_statement
  right: (expression_list [(identifier) @name (selector_expression field: (field_identifier) @name)])) @reference.read
(short_var_declaration
  right: (expression_list [(identifier) @name (selector_expression field: (field_identifier) @name)])) @reference.read
(var_spec
  value: (expression_list [(identifier) @name (selector_expression field: (field_identifier) @name)])) @reference.read
(const_spec
  value: (expression_list [(identifier) @name (selector_expression field: (field_identifier) @name)])) @reference.read
(binary_expression
  [left: (identifier) @name
   right: (identifier) @name
   left: (selector_expression field: (field_identifier) @name)
   right: (selector_expression field: (field_identifier) @name)]) @reference.read
(unary_expression operand: [(identifier) @name (selector_expression field: (field_identifier) @name)]) @reference.read
(parenthesized_expression [(identifier) @name (selector_expression field: (field_identifier) @name)]) @reference.read
(index_expression
  [operand: (identifier) @name index: (identifier) @name
   operand: (selector_expression field: (field_identifier) @name)]) @reference.read
(range_clause right: [(identifier) @name (selector_expression field: (field_identifier) @name)]) @reference.read
(literal_element [(identifier) @name (selector_expression field: (field_identifier) @name)]) @reference.read
(send_statement [channel: (identifier) @name value: (identifier) @name]) @reference.read
(type_conversion_expression operand: (identifier) @name) @reference.read
(type_assertion_expression operand: (identifier) @name) @reference.read
; The receiver of a member access: a variable, a package or a type
(selector_expression operand: (identifier) @name) @reference.read
