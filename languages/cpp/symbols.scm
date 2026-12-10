; C++ declarations -> symbol kinds (basic tier). A type counts only where it is defined (`body`).
(namespace_definition name: (namespace_identifier) @name) @symbol.namespace
; `namespace a::b {…}` is one symbol named `a::b`: its members get the qualified name `a::b::member`.
(namespace_definition name: (nested_namespace_specifier) @name) @symbol.namespace
(class_specifier name: (type_identifier) @name body: (_)) @symbol.class
(struct_specifier name: (type_identifier) @name body: (_)) @symbol.struct
; A nested type defined outside its class, `struct Outer::Inner {…}`, belongs to `Outer`.
(class_specifier name: (qualified_identifier scope: (namespace_identifier) @owner name: (type_identifier) @name) body: (_)) @symbol.class
(struct_specifier name: (qualified_identifier scope: (namespace_identifier) @owner name: (type_identifier) @name) body: (_)) @symbol.struct
(union_specifier name: (type_identifier) @name body: (_)) @symbol.union
(enum_specifier name: (type_identifier) @name body: (_)) @symbol.enum
; Partial and full specializations of a template (`class Box<T *> {…}`, `struct Traits<int> {…}`) are types of their own that carry the name of the template.
(class_specifier name: (template_type name: (type_identifier) @name) body: (_)) @symbol.class
(struct_specifier name: (template_type name: (type_identifier) @name) body: (_)) @symbol.struct
(union_specifier name: (template_type name: (type_identifier) @name) body: (_)) @symbol.union

; Functions. A definition outside a class body is a free function (also as a template), `Class::name`
; a method; the ones inside a class body (also templates) are methods, constructors, destructors and
; operators included. Pointer and reference return types are handled; the class of an out-of-line
; method belongs to its class and carries it in its name (`@owner`, ADR 0042).
(translation_unit (function_definition declarator: [
      (function_declarator declarator: [(identifier) (operator_name)] @name)
      (pointer_declarator (function_declarator declarator: [(identifier) (operator_name)] @name))
      (reference_declarator (function_declarator declarator: [(identifier) (operator_name)] @name))]) @symbol.function)
(translation_unit (template_declaration (function_definition declarator: [
      (function_declarator declarator: [(identifier) (operator_name)] @name)
      (pointer_declarator (function_declarator declarator: [(identifier) (operator_name)] @name))
      (reference_declarator (function_declarator declarator: [(identifier) (operator_name)] @name))]) @symbol.function))
(declaration_list (function_definition declarator: [
      (function_declarator declarator: [(identifier) (operator_name)] @name)
      (pointer_declarator (function_declarator declarator: [(identifier) (operator_name)] @name))
      (reference_declarator (function_declarator declarator: [(identifier) (operator_name)] @name))]) @symbol.function)
(declaration_list (template_declaration (function_definition declarator: [
      (function_declarator declarator: [(identifier) (operator_name)] @name)
      (pointer_declarator (function_declarator declarator: [(identifier) (operator_name)] @name))
      (reference_declarator (function_declarator declarator: [(identifier) (operator_name)] @name))]) @symbol.function))
(function_definition declarator: [
      (function_declarator declarator: (qualified_identifier name: [(identifier) (destructor_name) (operator_name)] @name))
      (pointer_declarator (function_declarator declarator: (qualified_identifier name: [(identifier) (destructor_name) (operator_name)] @name)))
      (reference_declarator (function_declarator declarator: (qualified_identifier name: [(identifier) (destructor_name) (operator_name)] @name)))]) @symbol.method
(field_declaration_list (function_definition declarator: [
      (function_declarator declarator: [(identifier) (field_identifier) (destructor_name) (operator_name)] @name)
      (pointer_declarator (function_declarator declarator: [(identifier) (field_identifier) (destructor_name) (operator_name)] @name))
      (reference_declarator (function_declarator declarator: [(identifier) (field_identifier) (destructor_name) (operator_name)] @name))]) @symbol.method)
(field_declaration_list
  (template_declaration (function_definition declarator: [
      (function_declarator declarator: [(identifier) (field_identifier) (destructor_name) (operator_name)] @name)
      (pointer_declarator (function_declarator declarator: [(identifier) (field_identifier) (destructor_name) (operator_name)] @name))
      (reference_declarator (function_declarator declarator: [(identifier) (field_identifier) (destructor_name) (operator_name)] @name))]) @symbol.method))

; A function with C linkage that is written without a block, `extern "C" inline void f() {…}`.
(linkage_specification body: (function_definition declarator: [
      (function_declarator declarator: (identifier) @name)
      (pointer_declarator (function_declarator declarator: (identifier) @name))
      (reference_declarator (function_declarator declarator: (identifier) @name))]) @symbol.function)

; Conversion operators (`operator bool() const {…}`): the name is the text before the parameters.
(field_declaration_list (function_definition declarator: (operator_cast) @name) @symbol.method)
(field_declaration_list (template_declaration (function_definition declarator: (operator_cast) @name) @symbol.method))

; A method of a nested class written outside it, `Outer::Inner::name() {…}`, belongs to `Inner`.
(function_definition declarator: [
      (function_declarator declarator: (qualified_identifier name: (qualified_identifier scope: (namespace_identifier) @owner name: [(identifier) (destructor_name) (operator_name)] @name)))
      (pointer_declarator (function_declarator declarator: (qualified_identifier name: (qualified_identifier scope: (namespace_identifier) @owner name: [(identifier) (destructor_name) (operator_name)] @name))))
      (reference_declarator (function_declarator declarator: (qualified_identifier name: (qualified_identifier scope: (namespace_identifier) @owner name: [(identifier) (destructor_name) (operator_name)] @name))))]) @symbol.method

; An out-of-line method belongs to the class named before `::`, also a class template (`Box<T>::get`).
(function_definition declarator: [
      (function_declarator declarator: (qualified_identifier scope: [(namespace_identifier) @owner (template_type name: (type_identifier) @owner)] name: [(identifier) (destructor_name) (operator_name)] @name))
      (pointer_declarator (function_declarator declarator: (qualified_identifier scope: [(namespace_identifier) @owner (template_type name: (type_identifier) @owner)] name: [(identifier) (destructor_name) (operator_name)] @name)))
      (reference_declarator (function_declarator declarator: (qualified_identifier scope: [(namespace_identifier) @owner (template_type name: (type_identifier) @owner)] name: [(identifier) (destructor_name) (operator_name)] @name)))]) @symbol.method

; Full tier (ADR 0174). A comment directly above a declaration is its documentation
; (`doc_before_declaration`). Declarations of methods without a body are no symbols (the definition
; is the symbol, and an out-of-line definition names its class), except pure virtual ones, which
; have no definition at all.

; Data members: a declaration with one declarator is the symbol itself (so the comment above it is
; its documentation), with several each declarator is. A `static` member keeps its kind.
(field_declaration_list
  (field_declaration type: (_) . declarator: [
      (field_identifier) @name
      (pointer_declarator declarator: (field_identifier) @name)
      (reference_declarator (field_identifier) @name)
      (array_declarator declarator: (field_identifier) @name)
      (pointer_declarator declarator: (pointer_declarator declarator: (field_identifier) @name))] . ";") @symbol.field)
(field_declaration_list
  (field_declaration "," declarator: [
      (field_identifier) @name
      (pointer_declarator declarator: (field_identifier) @name)
      (reference_declarator (field_identifier) @name)
      (array_declarator declarator: (field_identifier) @name)] @symbol.field))
(field_declaration_list
  (field_declaration declarator: [
      (field_identifier) @name
      (pointer_declarator declarator: (field_identifier) @name)
      (reference_declarator (field_identifier) @name)
      (array_declarator declarator: (field_identifier) @name)] @symbol.field . ","))
; Fields with a default value: `int n = 0;`, `static const int N = 3;`, `Node *head = nullptr;`
(field_declaration_list
  (field_declaration declarator: [
      (field_identifier) @name
      (pointer_declarator declarator: (field_identifier) @name)
      (reference_declarator (field_identifier) @name)] default_value: (_)) @symbol.field)
; A qualifier behind the type, `Type const value;`, and a function pointer that returns a pointer.
(field_declaration_list
  (field_declaration type: (_) (type_qualifier) declarator: (field_identifier) @name) @symbol.field)
(field_declaration_list
  (field_declaration declarator: (pointer_declarator declarator: (function_declarator declarator: (parenthesized_declarator (pointer_declarator declarator: (field_identifier) @name)))) @symbol.field))

; A data member that is a function pointer: `bool (*match)(const T&);`
(field_declaration_list
  (field_declaration declarator: (function_declarator declarator: (parenthesized_declarator (pointer_declarator declarator: (field_identifier) @name)))) @symbol.field)

; Pure virtual methods
(field_declaration_list
  (field_declaration declarator: (function_declarator declarator: (field_identifier) @name) default_value: (number_literal)) @symbol.method)

; Enumerators, `enum class` too
(enumerator name: (identifier) @name) @symbol.enum_member

; Aliases: `using X = Y;` and `typedef`
(alias_declaration name: (type_identifier) @name) @symbol.type_alias
(type_definition type: [(struct_specifier body: (_)) (union_specifier body: (_)) (enum_specifier body: (_)) (class_specifier body: (_))]
  declarator: (type_identifier) @name) @symbol.type_alias
(type_definition type: [(type_identifier) (primitive_type) (sized_type_specifier) (qualified_identifier) (template_type) (dependent_type) (struct_specifier) (union_specifier) (enum_specifier) (class_specifier)]
  declarator: (type_identifier) @name) @symbol.type_alias
; A type that comes from a macro (`typedef REMOVE_REF_(T) Raw;`) leaves an error node in front of the name.
(type_definition (ERROR) declarator: (type_identifier) @name) @symbol.type_alias
; Pointers, references, arrays and function pointers: `typedef T *P;`, `typedef int (*Callback)(int);`.
(type_definition declarator: [
   (pointer_declarator declarator: (type_identifier) @name)
   (pointer_declarator declarator: (pointer_declarator declarator: (type_identifier) @name))
   (reference_declarator (type_identifier) @name)
   (array_declarator declarator: (type_identifier) @name)
   (function_declarator declarator: (type_identifier) @name)
   (function_declarator declarator: (parenthesized_declarator (type_identifier) @name))
   (reference_declarator (function_declarator declarator: (parenthesized_declarator (pointer_declarator declarator: (type_identifier) @name))))
   (function_declarator declarator: (parenthesized_declarator (pointer_declarator declarator: (type_identifier) @name)))
   (pointer_declarator declarator: (function_declarator declarator: (parenthesized_declarator (pointer_declarator declarator: (type_identifier) @name))))]) @symbol.type_alias

; Constants: `const` and `constexpr` objects at file or namespace scope, object-like macros with a value
(translation_unit
  (declaration (type_qualifier ["const" "constexpr"]) declarator: (init_declarator declarator: (identifier) @name)) @symbol.constant)
(declaration_list
  (declaration (type_qualifier ["const" "constexpr"]) declarator: (init_declarator declarator: (identifier) @name)) @symbol.constant)
(translation_unit
  (declaration (storage_class_specifier) (type_qualifier ["const" "constexpr"]) declarator: (init_declarator declarator: (identifier) @name)) @symbol.constant)
; Tables and constant pointers: `constexpr char kName[] = "x";`, `const char *const kText = "x";`,
; `static const char *const kNames[] = {…};`.
(translation_unit
  (declaration (type_qualifier ["const" "constexpr"]) declarator: (init_declarator declarator: (array_declarator declarator: (identifier) @name))) @symbol.constant)
(declaration_list
  (declaration (type_qualifier ["const" "constexpr"]) declarator: (init_declarator declarator: (array_declarator declarator: (identifier) @name))) @symbol.constant)
(translation_unit
  (declaration declarator: (init_declarator declarator: (pointer_declarator (type_qualifier "const") declarator: [(identifier) @name (array_declarator declarator: (identifier) @name)]))) @symbol.constant)
(declaration_list
  (declaration declarator: (init_declarator declarator: (pointer_declarator (type_qualifier "const") declarator: [(identifier) @name (array_declarator declarator: (identifier) @name)]))) @symbol.constant)
; The definition of a constant data member outside its class: `const int Outer::kName = 3;`,
; `const char *const Outer::kText = "x";`.
(translation_unit
  (declaration (type_qualifier ["const" "constexpr"]) declarator: (init_declarator declarator: (qualified_identifier scope: (namespace_identifier) @owner name: (identifier) @name))) @symbol.constant)
(declaration_list
  (declaration (type_qualifier ["const" "constexpr"]) declarator: (init_declarator declarator: (qualified_identifier scope: (namespace_identifier) @owner name: (identifier) @name))) @symbol.constant)
(translation_unit
  (declaration declarator: (init_declarator declarator: (pointer_declarator (type_qualifier "const") declarator: (qualified_identifier scope: (namespace_identifier) @owner name: (identifier) @name)))) @symbol.constant)
(declaration_list
  (declaration declarator: (init_declarator declarator: (pointer_declarator (type_qualifier "const") declarator: (qualified_identifier scope: (namespace_identifier) @owner name: (identifier) @name)))) @symbol.constant)
(preproc_def name: (identifier) @name value: (preproc_arg)) @symbol.constant
