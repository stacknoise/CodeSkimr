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

; Names in more places of a value: conditions, switches, spreads, slices, conversions
(if_statement condition: [(identifier) @name (selector_expression field: (field_identifier) @name)]) @reference.read
(for_statement [(identifier) @name (selector_expression field: (field_identifier) @name)]) @reference.read
(for_clause condition: [(identifier) @name (selector_expression field: (field_identifier) @name)]) @reference.read
(expression_switch_statement value: [(identifier) @name (selector_expression field: (field_identifier) @name)]) @reference.read
(expression_case value: (expression_list [(identifier) @name (selector_expression field: (field_identifier) @name)])) @reference.read
(variadic_argument [(identifier) @name (selector_expression field: (field_identifier) @name)]) @reference.read
(slice_expression operand: [(identifier) @name (selector_expression field: (field_identifier) @name)]) @reference.read
(type_conversion_expression operand: (selector_expression field: (field_identifier) @name)) @reference.read

; ---------------------------------------------------------------------------------------------
; Receivers: what the syntax says about the thing in front of the dot (blueprint 9.2, step 3).
; Go has no `this`: the receiver of a method is a parameter with a declared type, so a member
; access on it is typed through `@local` and `@declared_type` below. These patterns add facts to
; the occurrences above, they do not create occurrences.
(selector_expression
  operand: [(identifier) @receiver (_) @receiver.other]
  field: (field_identifier) @name)

; A member access on a call result (`c.Flags().Has()`): the return type of the callable tells the
; type of the receiver (ADR 0231).
(selector_expression
  operand: (call_expression
    function: [(identifier) @receiver.call (selector_expression field: (field_identifier) @receiver.call)])
  field: (field_identifier) @name)

; A field named by the key of a struct literal belongs to the type of the literal.
(composite_literal
  type: [(type_identifier) @receiver.type (generic_type type: (type_identifier) @receiver.type)]
  body: (literal_value (keyed_element key: (literal_element (identifier) @name))))

; A field that is read through another one: `c.parent.name`
(selector_expression operand: (selector_expression field: (field_identifier) @name)) @reference.read

; ---------------------------------------------------------------------------------------------
; Scopes: nodes in which a declared name is visible.
[(function_declaration) (method_declaration) (func_literal) (block) (if_statement) (for_statement)
 (expression_switch_statement) (type_switch_statement) (select_statement)] @scope

; ---------------------------------------------------------------------------------------------
; Locals and parameters hide package-level names of the same name (step 1). A declared type, or the
; type of a composite literal, tells the type of a receiver. A type of another package is a type
; too; its members are no project symbols.
(function_declaration parameters: (parameter_list (parameter_declaration name: (identifier) @local)))
(function_declaration parameters: (parameter_list (parameter_declaration name: (identifier) @local type: [(type_identifier) @declared_type (pointer_type (type_identifier) @declared_type) (generic_type type: (type_identifier) @declared_type) (pointer_type (generic_type type: (type_identifier) @declared_type)) (qualified_type name: (type_identifier) @declared_type) (pointer_type (qualified_type name: (type_identifier) @declared_type)) (slice_type) @declared_type (array_type) @declared_type (map_type) @declared_type (channel_type) @declared_type (function_type) @declared_type (interface_type) @declared_type])))
(function_declaration parameters: (parameter_list (variadic_parameter_declaration name: (identifier) @local)))
(method_declaration parameters: (parameter_list (parameter_declaration name: (identifier) @local)))
(method_declaration parameters: (parameter_list (parameter_declaration name: (identifier) @local type: [(type_identifier) @declared_type (pointer_type (type_identifier) @declared_type) (generic_type type: (type_identifier) @declared_type) (pointer_type (generic_type type: (type_identifier) @declared_type)) (qualified_type name: (type_identifier) @declared_type) (pointer_type (qualified_type name: (type_identifier) @declared_type)) (slice_type) @declared_type (array_type) @declared_type (map_type) @declared_type (channel_type) @declared_type (function_type) @declared_type (interface_type) @declared_type])))
(method_declaration parameters: (parameter_list (variadic_parameter_declaration name: (identifier) @local)))
(method_declaration receiver: (parameter_list (parameter_declaration name: (identifier) @local)))
(method_declaration receiver: (parameter_list (parameter_declaration name: (identifier) @local type: [(type_identifier) @declared_type (pointer_type (type_identifier) @declared_type) (generic_type type: (type_identifier) @declared_type) (pointer_type (generic_type type: (type_identifier) @declared_type)) (qualified_type name: (type_identifier) @declared_type) (pointer_type (qualified_type name: (type_identifier) @declared_type)) (slice_type) @declared_type (array_type) @declared_type (map_type) @declared_type (channel_type) @declared_type (function_type) @declared_type (interface_type) @declared_type])))
(method_declaration receiver: (parameter_list (variadic_parameter_declaration name: (identifier) @local)))
(func_literal parameters: (parameter_list (parameter_declaration name: (identifier) @local)))
(func_literal parameters: (parameter_list (parameter_declaration name: (identifier) @local type: [(type_identifier) @declared_type (pointer_type (type_identifier) @declared_type) (generic_type type: (type_identifier) @declared_type) (pointer_type (generic_type type: (type_identifier) @declared_type)) (qualified_type name: (type_identifier) @declared_type) (pointer_type (qualified_type name: (type_identifier) @declared_type)) (slice_type) @declared_type (array_type) @declared_type (map_type) @declared_type (channel_type) @declared_type (function_type) @declared_type (interface_type) @declared_type])))
(func_literal parameters: (parameter_list (variadic_parameter_declaration name: (identifier) @local)))
(function_declaration result: (parameter_list (parameter_declaration name: (identifier) @local)))
(function_declaration result: (parameter_list (parameter_declaration name: (identifier) @local type: [(type_identifier) @declared_type (pointer_type (type_identifier) @declared_type) (generic_type type: (type_identifier) @declared_type) (pointer_type (generic_type type: (type_identifier) @declared_type)) (qualified_type name: (type_identifier) @declared_type) (pointer_type (qualified_type name: (type_identifier) @declared_type)) (slice_type) @declared_type (array_type) @declared_type (map_type) @declared_type (channel_type) @declared_type (function_type) @declared_type (interface_type) @declared_type])))
(function_declaration result: (parameter_list (variadic_parameter_declaration name: (identifier) @local)))
(method_declaration result: (parameter_list (parameter_declaration name: (identifier) @local)))
(method_declaration result: (parameter_list (parameter_declaration name: (identifier) @local type: [(type_identifier) @declared_type (pointer_type (type_identifier) @declared_type) (generic_type type: (type_identifier) @declared_type) (pointer_type (generic_type type: (type_identifier) @declared_type)) (qualified_type name: (type_identifier) @declared_type) (pointer_type (qualified_type name: (type_identifier) @declared_type)) (slice_type) @declared_type (array_type) @declared_type (map_type) @declared_type (channel_type) @declared_type (function_type) @declared_type (interface_type) @declared_type])))
(method_declaration result: (parameter_list (variadic_parameter_declaration name: (identifier) @local)))

(short_var_declaration left: (expression_list (identifier) @local))
; A local that holds a call result (`x := NewCmd()`): the return type of the callable gives its
; type (ADR 0231).
(short_var_declaration
  left: (expression_list . (identifier) @local .)
  right: (expression_list . (call_expression
    function: [(identifier) @declared_call (selector_expression field: (field_identifier) @declared_call)]) .))
(short_var_declaration
  left: (expression_list . (identifier) @local)
  right: (expression_list . [(composite_literal type: [(type_identifier) @declared_type (generic_type type: (type_identifier) @declared_type)]) (unary_expression operand: (composite_literal type: [(type_identifier) @declared_type (generic_type type: (type_identifier) @declared_type)]))]))
(statement_list (var_declaration (var_spec name: (identifier) @local)))
(statement_list (var_declaration (var_spec_list (var_spec name: (identifier) @local))))
(statement_list (var_declaration (var_spec name: (identifier) @local type: [(type_identifier) @declared_type (pointer_type (type_identifier) @declared_type) (generic_type type: (type_identifier) @declared_type) (pointer_type (generic_type type: (type_identifier) @declared_type)) (qualified_type name: (type_identifier) @declared_type) (pointer_type (qualified_type name: (type_identifier) @declared_type)) (slice_type) @declared_type (array_type) @declared_type (map_type) @declared_type (channel_type) @declared_type (function_type) @declared_type (interface_type) @declared_type])))
(statement_list (var_declaration (var_spec_list (var_spec name: (identifier) @local type: [(type_identifier) @declared_type (pointer_type (type_identifier) @declared_type) (generic_type type: (type_identifier) @declared_type) (pointer_type (generic_type type: (type_identifier) @declared_type)) (qualified_type name: (type_identifier) @declared_type) (pointer_type (qualified_type name: (type_identifier) @declared_type)) (slice_type) @declared_type (array_type) @declared_type (map_type) @declared_type (channel_type) @declared_type (function_type) @declared_type (interface_type) @declared_type]))))
(statement_list (var_declaration (var_spec name: (identifier) @local . value: (expression_list . (composite_literal type: [(type_identifier) @declared_type (generic_type type: (type_identifier) @declared_type)])))))
(range_clause left: (expression_list (identifier) @local))
(type_switch_statement alias: (expression_list (identifier) @local))
