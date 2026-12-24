; C# declarations -> symbol kinds (blueprint 8.1). One pattern per declaration kind; `///` lines
; directly above a declaration are its documentation, modifiers give visibility and static.

; Namespaces. A file-scoped namespace holds the rest of the file, so the compilation unit closes it.
(namespace_declaration name: (_) @name) @symbol.namespace
(compilation_unit
  (file_scoped_namespace_declaration name: (_) @name) @symbol.namespace) @scope_end

; Types
([(comment) (documentation_comment)]* @doc
 .
 (class_declaration (modifier)* @modifier name: (identifier) @name) @symbol.class)
([(comment) (documentation_comment)]* @doc
 .
 (interface_declaration (modifier)* @modifier name: (identifier) @name) @symbol.interface)
([(comment) (documentation_comment)]* @doc
 .
 (struct_declaration (modifier)* @modifier name: (identifier) @name) @symbol.struct)
([(comment) (documentation_comment)]* @doc
 .
 (record_declaration (modifier)* @modifier name: (identifier) @name) @symbol.record)
([(comment) (documentation_comment)]* @doc
 .
 (enum_declaration (modifier)* @modifier name: (identifier) @name) @symbol.enum)
([(comment) (documentation_comment)]* @doc
 .
 (delegate_declaration (modifier)* @modifier name: (identifier) @name) @symbol.type_alias)

; Positional record parameters are public init properties; the opening parenthesis stands for the
; implicit `public` (see `[visibility.keywords]` in language.toml).
(record_declaration
  (parameter_list "(" @modifier (parameter type: (_) @return_type name: (identifier) @name) @symbol.property))

; Callables
([(comment) (documentation_comment)]* @doc
 .
 (method_declaration (modifier)* @modifier returns: (_) @return_type name: (identifier) @name) @symbol.method)
([(comment) (documentation_comment)]* @doc
 .
 (operator_declaration (modifier)* @modifier operator: _ @name) @symbol.method)
([(comment) (documentation_comment)]* @doc
 .
 (constructor_declaration (modifier)* @modifier name: (identifier) @name) @symbol.constructor)
(local_function_statement (modifier)* @modifier name: (identifier) @name) @symbol.function

; Data members
([(comment) (documentation_comment)]* @doc
 .
 (property_declaration (modifier)* @modifier type: (_) @return_type name: (identifier) @name) @symbol.property)
([(comment) (documentation_comment)]* @doc
 .
 (indexer_declaration (modifier)* @modifier "this" @name) @symbol.property)
([(comment) (documentation_comment)]* @doc
 .
 (event_declaration (modifier)* @modifier name: (identifier) @name) @symbol.event)
([(comment) (documentation_comment)]* @doc
 .
 (event_field_declaration
   (modifier)* @modifier
   (variable_declaration (variable_declarator name: (identifier) @name) @symbol.event)))
([(comment) (documentation_comment)]* @doc
 .
 (field_declaration
   (modifier)* @modifier
   (variable_declaration type: (_) @return_type (variable_declarator name: (identifier) @name) @symbol.field)))
; A `const` field shows its whole declaration (modifiers, type and value) as signature (issue #123).
([(comment) (documentation_comment)]* @doc
 .
 (field_declaration
   (modifier "const")
   (variable_declaration (variable_declarator name: (identifier) @name) @symbol.field)) @signature)
([(comment) (documentation_comment)]* @doc
 .
 (enum_member_declaration name: (identifier) @name) @symbol.enum_member)
