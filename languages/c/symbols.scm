; C declarations -> symbol kinds (full tier, ADR 0174). A type counts only where it is defined
; (`body`); a prototype is no symbol. A comment directly above a declaration is its documentation
; (`doc_before_declaration`; the pack keeps only `///`, `//!` and `/** */`). Of the storage classes only `static` is captured:
; at file scope it makes a symbol private to the file. Alternatives are written inside their parent.

; Types
(struct_specifier name: (type_identifier) @name body: (_)) @symbol.struct
(union_specifier name: (type_identifier) @name body: (_)) @symbol.union
(enum_specifier name: (type_identifier) @name body: (_)) @symbol.enum
(type_definition type: [(struct_specifier body: (_)) (union_specifier body: (_)) (enum_specifier body: (_))]
   declarator: (type_identifier) @name) @symbol.type_alias
(type_definition type: [(type_identifier) (primitive_type) (sized_type_specifier) (struct_specifier !body) (union_specifier !body) (enum_specifier !body)]
   declarator: (type_identifier) @name) @symbol.type_alias
; Pointers, arrays and function types: `typedef T *P;`, `typedef T A[2];`, `typedef int F(int);` and
; the function pointer `typedef int (*Callback)(int);`.
(type_definition declarator: [
   (pointer_declarator declarator: (type_identifier) @name)
   (pointer_declarator declarator: (pointer_declarator declarator: (type_identifier) @name))
   (array_declarator declarator: (type_identifier) @name)
   (function_declarator declarator: (type_identifier) @name)
   (function_declarator declarator: (parenthesized_declarator (pointer_declarator declarator: (type_identifier) @name)))
   (pointer_declarator declarator: (function_declarator declarator: (parenthesized_declarator (pointer_declarator declarator: (type_identifier) @name))))]) @symbol.type_alias

; Members: one symbol per declarator (`int a, *b;`), pointers, arrays and function pointers included.
(enumerator name: (identifier) @name) @symbol.enum_member
; A declaration with one declarator is the symbol itself, so the comment above it is its documentation.
(field_declaration_list
  (field_declaration type: (_) . declarator: [
      (field_identifier) @name
      (pointer_declarator declarator: (field_identifier) @name)
      (pointer_declarator declarator: (pointer_declarator declarator: (field_identifier) @name))
      (array_declarator declarator: (field_identifier) @name)
      (array_declarator declarator: (array_declarator declarator: (field_identifier) @name))
      (pointer_declarator declarator: (array_declarator declarator: (field_identifier) @name))
      (pointer_declarator declarator: (array_declarator declarator: (array_declarator declarator: (field_identifier) @name)))
      (function_declarator declarator: (parenthesized_declarator (pointer_declarator declarator: (field_identifier) @name)))
      (function_declarator declarator: (field_identifier) @name)] . ";") @symbol.field)
; With several declarators (`int a, *b;`) each declarator is the symbol and has no documentation of its own.
(field_declaration_list
  (field_declaration "," declarator: [
      (field_identifier) @name
      (pointer_declarator declarator: (field_identifier) @name)
      (pointer_declarator declarator: (pointer_declarator declarator: (field_identifier) @name))
      (array_declarator declarator: (field_identifier) @name)
      (array_declarator declarator: (array_declarator declarator: (field_identifier) @name))
      (pointer_declarator declarator: (array_declarator declarator: (field_identifier) @name))
      (pointer_declarator declarator: (array_declarator declarator: (array_declarator declarator: (field_identifier) @name)))
      (function_declarator declarator: (parenthesized_declarator (pointer_declarator declarator: (field_identifier) @name)))
      (function_declarator declarator: (field_identifier) @name)] @symbol.field))
(field_declaration_list
  (field_declaration declarator: [
      (field_identifier) @name
      (pointer_declarator declarator: (field_identifier) @name)
      (pointer_declarator declarator: (pointer_declarator declarator: (field_identifier) @name))
      (array_declarator declarator: (field_identifier) @name)
      (array_declarator declarator: (array_declarator declarator: (field_identifier) @name))
      (pointer_declarator declarator: (array_declarator declarator: (field_identifier) @name))
      (pointer_declarator declarator: (array_declarator declarator: (array_declarator declarator: (field_identifier) @name)))
      (function_declarator declarator: (parenthesized_declarator (pointer_declarator declarator: (field_identifier) @name)))
      (function_declarator declarator: (field_identifier) @name)] @symbol.field . ","))

; Functions: with a body, also behind pointer declarators and as functions that return a function
; pointer (`int (*getcb(void))(int)`, issue #66).
(function_definition
   (storage_class_specifier "static" @modifier)?
   declarator: [
     (function_declarator declarator: (identifier) @name . parameters: (parameter_list))
     (pointer_declarator declarator: (function_declarator declarator: (identifier) @name . parameters: (parameter_list)))
     (pointer_declarator declarator: (pointer_declarator declarator: (function_declarator declarator: (identifier) @name . parameters: (parameter_list))))
     ; Two names in front of the parameters (`LUA_API int lua_f(...)` with an unknown macro for
     ; the export): the parser puts the first in the declarator and the real name after it.
     (function_declarator declarator: (identifier) . (ERROR (identifier) @name) . parameters: (parameter_list))
     ; The name in parentheses (`LUALIB_API lua_State *(luaL_newstate) (void)`) keeps a function
     ; from being taken for a macro call.
     (function_declarator declarator: (parenthesized_declarator (identifier) @name))
     (pointer_declarator declarator: (function_declarator declarator: (parenthesized_declarator (identifier) @name)))
     (function_declarator
       declarator: (parenthesized_declarator
         (pointer_declarator declarator: (function_declarator declarator: (identifier) @name))))
     (pointer_declarator
       declarator: (function_declarator
         declarator: (parenthesized_declarator
           (pointer_declarator declarator: (function_declarator declarator: (identifier) @name)))))]) @symbol.function

; Constants: `const` objects at file scope and object-like macros with a value. Other objects at
; file scope and function-like macros are no symbols.
(preproc_def name: (identifier) @name value: (preproc_arg)) @symbol.constant
; File-scope `const` objects, with and without `*const`.
(translation_unit
  (declaration
    (storage_class_specifier "static" @modifier)?
    (type_qualifier "const")
    declarator: (init_declarator declarator: (identifier) @name)) @symbol.constant)
(translation_unit
  (declaration
    (storage_class_specifier "static" @modifier)?
    declarator: (init_declarator
      declarator: (pointer_declarator (type_qualifier "const") declarator: (identifier) @name))) @symbol.constant)
; Tables: `static const luaL_Reg funcs[] = {...};` and `static const char *const names[] = {...};`.
(translation_unit
  (declaration
    (storage_class_specifier "static" @modifier)?
    (type_qualifier "const")
    declarator: (init_declarator declarator: (array_declarator declarator: (identifier) @name))) @symbol.constant)
(translation_unit
  (declaration
    (storage_class_specifier "static" @modifier)?
    declarator: (init_declarator
      declarator: (pointer_declarator
        (type_qualifier "const") declarator: (array_declarator declarator: (identifier) @name)))) @symbol.constant)
