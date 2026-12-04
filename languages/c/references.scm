; C occurrences -> reference kinds (full tier, ADR 0174: names only, the resolver decides).
; Declarations are not occurrences. Alternatives are written inside their parent.

; Calls: `f(x)`, `p->f(x)` (a call through a member that holds a function pointer)
(call_expression function: (identifier) @name) @reference.call
(call_expression function: (field_expression field: (field_identifier) @name)) @reference.call

; Type uses: `struct node *p`, `node_t n`, casts, `sizeof(T)`, parameters, fields, returns
(_ type: (type_identifier) @name) @reference.type_use
(_ type: (struct_specifier name: (type_identifier) @name !body)) @reference.type_use
(_ type: (union_specifier name: (type_identifier) @name !body)) @reference.type_use
(_ type: (enum_specifier name: (type_identifier) @name !body)) @reference.type_use

; Includes: `#include "x.h"` names a file of the project (the adapter resolves it by `[module_paths]`, ADR 0174); `<x.h>` is external and stays out
(preproc_include path: (string_literal (string_content) @name @module)) @reference.import

; Writes
(assignment_expression left: (identifier) @name) @reference.write
(assignment_expression left: (field_expression field: (field_identifier) @name)) @reference.write
(update_expression argument: (identifier) @name) @reference.write
(update_expression argument: (field_expression field: (field_identifier) @name)) @reference.write

; Reads: names in value positions (not the name of a call, not an assignment target)
(argument_list [(identifier) @name (field_expression field: (field_identifier) @name)]) @reference.read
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
