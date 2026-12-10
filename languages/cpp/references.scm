; C++ occurrences -> reference kinds (full tier, ADR 0174: names only, the resolver decides).
; Declarations are not occurrences. A base class is reported as `inherit`. Alternatives are
; written inside their parent.

; Calls: `f(x)`, `o.f(x)`, `p->f(x)`, `ns::f(x)`, `T::f(x)`, `f<int>(x)`
(call_expression function: (identifier) @name) @reference.call
(call_expression function: (field_expression field: (field_identifier) @name)) @reference.call
(call_expression function: (qualified_identifier name: (identifier) @name)) @reference.call
(call_expression function: (template_function name: (identifier) @name)) @reference.call
(call_expression function: (qualified_identifier name: (template_function name: (identifier) @name))) @reference.call
(call_expression function: (field_expression field: (template_method name: (field_identifier) @name))) @reference.call

; Inheritance: `class A : public B, C<int>, ns::D`
(base_class_clause [(type_identifier) @name
                    (template_type name: (type_identifier) @name)
                    (qualified_identifier name: (type_identifier) @name)]) @reference.inherit

; Overrides: the member name is the target
(field_declaration_list
  (function_definition
    declarator: (function_declarator
      declarator: (field_identifier) @name
      (virtual_specifier))) @reference.override)

; Includes: `#include "x.h"` names a file of the project; `<x>` is external and stays out
(preproc_include path: (string_literal (string_content) @name @module)) @reference.import

; Type uses
(_ type: [(type_identifier) @name
          (qualified_identifier name: (type_identifier) @name)
          (template_type name: (type_identifier) @name)]) @reference.type_use
(_ type: (struct_specifier name: (type_identifier) @name !body)) @reference.type_use
(_ type: (class_specifier name: (type_identifier) @name !body)) @reference.type_use
(_ type: (union_specifier name: (type_identifier) @name !body)) @reference.type_use
(_ type: (enum_specifier name: (type_identifier) @name !body)) @reference.type_use
(template_argument_list [(type_descriptor type: (type_identifier) @name)
                         (type_descriptor type: (qualified_identifier name: (type_identifier) @name))
                         (type_descriptor type: (template_type name: (type_identifier) @name))]) @reference.type_use
(new_expression type: [(type_identifier) @name (qualified_identifier name: (type_identifier) @name) (template_type name: (type_identifier) @name)]) @reference.type_use
(catch_clause (parameter_list (parameter_declaration type: (type_identifier) @name))) @reference.type_use
(using_declaration (qualified_identifier name: (identifier) @name)) @reference.import

; Writes
(assignment_expression left: (identifier) @name) @reference.write
(assignment_expression left: (field_expression field: (field_identifier) @name)) @reference.write
(update_expression argument: (identifier) @name) @reference.write
(update_expression argument: (field_expression field: (field_identifier) @name)) @reference.write

; Reads: names in value positions (not the name of a call, not an assignment target)
(argument_list [(identifier) @name (field_expression field: (field_identifier) @name) (qualified_identifier name: (identifier) @name)]) @reference.read
(return_statement [(identifier) @name (field_expression field: (field_identifier) @name)]) @reference.read
(init_declarator value: [(identifier) @name (field_expression field: (field_identifier) @name)]) @reference.read
(assignment_expression right: [(identifier) @name (field_expression field: (field_identifier) @name)]) @reference.read
(binary_expression [(identifier) @name (field_expression field: (field_identifier) @name)]) @reference.read
(subscript_expression argument: (identifier) @name) @reference.read
(pointer_expression argument: (identifier) @name) @reference.read
(field_expression argument: (identifier) @name) @reference.read
(parenthesized_expression (identifier) @name) @reference.read
(conditional_expression [(identifier) @name (field_expression field: (field_identifier) @name)]) @reference.read
(initializer_list (identifier) @name) @reference.read
