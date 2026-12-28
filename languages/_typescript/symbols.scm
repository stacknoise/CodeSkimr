; TypeScript declarations -> symbol kinds (blueprint 8.1, ADR 0022).
; A declaration may be wrapped in `export` (the keyword is a modifier and gives visibility) and in
; `declare`. A JSDoc comment directly above the declaration, or above its `export`, is its
; documentation. Several matches of one declaration are merged by the adapter.

; Declarations of a module: exported ones, then every other one.
((comment)* @doc
 .
 (export_statement "export" @modifier declaration:
  [(class_declaration name: (type_identifier) @name) @symbol.class
   (abstract_class_declaration name: (type_identifier) @name) @symbol.class
   (interface_declaration name: (type_identifier) @name) @symbol.interface
   (type_alias_declaration name: (type_identifier) @name) @symbol.type_alias
   (enum_declaration name: (identifier) @name) @symbol.enum
   (internal_module name: [(identifier) (nested_identifier)] @name) @symbol.namespace
   (function_declaration name: (identifier) @name return_type: (type_annotation [(type_identifier) (nested_type_identifier)] @return_type)?) @symbol.function
   (generator_function_declaration name: (identifier) @name) @symbol.function
   (ambient_declaration
    [(class_declaration name: (type_identifier) @name) @symbol.class
     (abstract_class_declaration name: (type_identifier) @name) @symbol.class
     (interface_declaration name: (type_identifier) @name) @symbol.interface
     (type_alias_declaration name: (type_identifier) @name) @symbol.type_alias
     (enum_declaration name: (identifier) @name) @symbol.enum
     (internal_module name: [(identifier) (nested_identifier)] @name) @symbol.namespace
     (function_signature name: (identifier) @name return_type: (type_annotation [(type_identifier) (nested_type_identifier)] @return_type)?) @symbol.function])]))
((comment)* @doc
 .
 [(class_declaration name: (type_identifier) @name) @symbol.class
  (abstract_class_declaration name: (type_identifier) @name) @symbol.class
  (interface_declaration name: (type_identifier) @name) @symbol.interface
  (type_alias_declaration name: (type_identifier) @name) @symbol.type_alias
  (enum_declaration name: (identifier) @name) @symbol.enum
  (internal_module name: [(identifier) (nested_identifier)] @name) @symbol.namespace
  (function_declaration name: (identifier) @name return_type: (type_annotation [(type_identifier) (nested_type_identifier)] @return_type)?) @symbol.function
  (generator_function_declaration name: (identifier) @name) @symbol.function
  (ambient_declaration
   [(class_declaration name: (type_identifier) @name) @symbol.class
    (abstract_class_declaration name: (type_identifier) @name) @symbol.class
    (interface_declaration name: (type_identifier) @name) @symbol.interface
    (type_alias_declaration name: (type_identifier) @name) @symbol.type_alias
    (enum_declaration name: (identifier) @name) @symbol.enum
    (internal_module name: [(identifier) (nested_identifier)] @name) @symbol.namespace
    (function_signature name: (identifier) @name return_type: (type_annotation [(type_identifier) (nested_type_identifier)] @return_type)?) @symbol.function])])

; Constants of a module (`const` with a value that is no function) and declared constants.
(program
 (comment)+ @doc
 .
 (lexical_declaration "const" @modifier
  (variable_declarator name: (identifier) @name
   value: [(number) (string) (template_string) (true) (false) (null) (undefined) (array)
            (object) (new_expression) (call_expression) (member_expression)
            (subscript_expression) (identifier) (regex) (unary_expression) (binary_expression)
            (ternary_expression) (await_expression) (as_expression) (satisfies_expression)
            (non_null_expression) (parenthesized_expression) (class)]) @symbol.field))
(program
 (lexical_declaration "const" @modifier
  (variable_declarator name: (identifier) @name
   value: [(number) (string) (template_string) (true) (false) (null) (undefined) (array)
            (object) (new_expression) (call_expression) (member_expression)
            (subscript_expression) (identifier) (regex) (unary_expression) (binary_expression)
            (ternary_expression) (await_expression) (as_expression) (satisfies_expression)
            (non_null_expression) (parenthesized_expression) (class)]) @symbol.field))
(program
 (comment)+ @doc
 .
 (export_statement "export" @modifier declaration: (lexical_declaration "const" @modifier
  (variable_declarator name: (identifier) @name
   value: [(number) (string) (template_string) (true) (false) (null) (undefined) (array)
            (object) (new_expression) (call_expression) (member_expression)
            (subscript_expression) (identifier) (regex) (unary_expression) (binary_expression)
            (ternary_expression) (await_expression) (as_expression) (satisfies_expression)
            (non_null_expression) (parenthesized_expression) (class)]) @symbol.field)))
(program
 (export_statement "export" @modifier declaration: (lexical_declaration "const" @modifier
  (variable_declarator name: (identifier) @name
   value: [(number) (string) (template_string) (true) (false) (null) (undefined) (array)
            (object) (new_expression) (call_expression) (member_expression)
            (subscript_expression) (identifier) (regex) (unary_expression) (binary_expression)
            (ternary_expression) (await_expression) (as_expression) (satisfies_expression)
            (non_null_expression) (parenthesized_expression) (class)]) @symbol.field)))
(program
 (comment)+ @doc
 .
 (ambient_declaration (lexical_declaration "const" @modifier
  (variable_declarator name: (identifier) @name) @symbol.field)))
(program
 (ambient_declaration (lexical_declaration "const" @modifier
  (variable_declarator name: (identifier) @name) @symbol.field)))
(program
 (comment)+ @doc
 .
 (export_statement "export" @modifier declaration: (ambient_declaration (lexical_declaration "const" @modifier
  (variable_declarator name: (identifier) @name) @symbol.field))))
(program
 (export_statement "export" @modifier declaration: (ambient_declaration (lexical_declaration "const" @modifier
  (variable_declarator name: (identifier) @name) @symbol.field))))

; Constants inside a namespace body, like the ones of a module above.
(internal_module
 body: (statement_block
 (comment)+ @doc
 . (export_statement "export" @modifier declaration: (lexical_declaration "const" @modifier
  (variable_declarator name: (identifier) @name
   value: [(number) (string) (template_string) (true) (false) (null) (undefined) (array)
            (object) (new_expression) (call_expression) (member_expression)
            (subscript_expression) (identifier) (regex) (unary_expression) (binary_expression)
            (ternary_expression) (await_expression) (as_expression) (satisfies_expression)
            (non_null_expression) (parenthesized_expression) (class)]) @symbol.field))))
(internal_module
 body: (statement_block
 (comment)+ @doc
 . (lexical_declaration "const" @modifier
  (variable_declarator name: (identifier) @name
   value: [(number) (string) (template_string) (true) (false) (null) (undefined) (array)
            (object) (new_expression) (call_expression) (member_expression)
            (subscript_expression) (identifier) (regex) (unary_expression) (binary_expression)
            (ternary_expression) (await_expression) (as_expression) (satisfies_expression)
            (non_null_expression) (parenthesized_expression) (class)]) @symbol.field)))
(internal_module
 body: (statement_block
 (export_statement "export" @modifier declaration: (lexical_declaration "const" @modifier
  (variable_declarator name: (identifier) @name
   value: [(number) (string) (template_string) (true) (false) (null) (undefined) (array)
            (object) (new_expression) (call_expression) (member_expression)
            (subscript_expression) (identifier) (regex) (unary_expression) (binary_expression)
            (ternary_expression) (await_expression) (as_expression) (satisfies_expression)
            (non_null_expression) (parenthesized_expression) (class)]) @symbol.field))))
(internal_module
 body: (statement_block
 (lexical_declaration "const" @modifier
  (variable_declarator name: (identifier) @name
   value: [(number) (string) (template_string) (true) (false) (null) (undefined) (array)
            (object) (new_expression) (call_expression) (member_expression)
            (subscript_expression) (identifier) (regex) (unary_expression) (binary_expression)
            (ternary_expression) (await_expression) (as_expression) (satisfies_expression)
            (non_null_expression) (parenthesized_expression) (class)]) @symbol.field)))

; A function value is a function (its symbol is the function expression, so its body is measured).
; Local ones count too, like local functions.
((comment)* @doc
 .
 (lexical_declaration
  (variable_declarator name: (identifier) @name
   value: [(arrow_function) (function_expression) (generator_function)] @symbol.function)))
((comment)* @doc
 .
 (export_statement "export" @modifier declaration: (lexical_declaration
  (variable_declarator name: (identifier) @name
   value: [(arrow_function) (function_expression) (generator_function)] @symbol.function))))

; Members of a class. Modifiers (`public`, `static`, `readonly`, `abstract`, `async`, `get`, `set`)
; are captured as they come; `get` and `set` make a property, an arrow function value a method.
(class_body
 (comment)+ @doc
 .
 (method_definition
  [(accessibility_modifier) (override_modifier) "static" "override" "async" "get" "set" "*"]* @modifier
  name: [(property_identifier) (private_property_identifier)] @name return_type: (type_annotation [(type_identifier) (nested_type_identifier)] @return_type)?
  (#not-eq? @name "constructor")) @symbol.method)
(class_body
 (comment)+ @doc
 .
 (method_definition
  (accessibility_modifier)? @modifier
  name: (property_identifier) @name return_type: (type_annotation [(type_identifier) (nested_type_identifier)] @return_type)?
  (#eq? @name "constructor")) @symbol.constructor)
(class_body
 (method_definition
  [(accessibility_modifier) (override_modifier) "static" "override" "async" "get" "set" "*"]* @modifier
  name: [(property_identifier) (private_property_identifier)] @name return_type: (type_annotation [(type_identifier) (nested_type_identifier)] @return_type)?
  (#not-eq? @name "constructor")) @symbol.method)
(class_body
 (method_definition
  (accessibility_modifier)? @modifier
  name: (property_identifier) @name return_type: (type_annotation [(type_identifier) (nested_type_identifier)] @return_type)?
  (#eq? @name "constructor")) @symbol.constructor)
((comment)* @doc
 .
 (abstract_method_signature
  [(accessibility_modifier) (override_modifier) "override" "get" "set"]* @modifier
  name: [(property_identifier) (private_property_identifier)] @name return_type: (type_annotation [(type_identifier) (nested_type_identifier)] @return_type)?) @symbol.method)
((comment)* @doc
 .
 (public_field_definition
  [(accessibility_modifier) (override_modifier) "static" "readonly" "override" "abstract" "declare" "accessor"]* @modifier
  name: [(property_identifier) (private_property_identifier)] @name
  value: [(number) (string) (template_string) (true) (false) (null) (undefined) (array)
          (object) (new_expression) (call_expression) (member_expression)
          (subscript_expression) (identifier) (regex) (unary_expression) (binary_expression)
          (ternary_expression) (await_expression) (as_expression) (satisfies_expression)
          (non_null_expression) (parenthesized_expression) (class)]) @symbol.field)
((comment)* @doc
 .
 (public_field_definition
  [(accessibility_modifier) (override_modifier) "static" "readonly" "override" "abstract" "declare" "accessor"]* @modifier
  name: [(property_identifier) (private_property_identifier)] @name
  !value) @symbol.field)
((comment)* @doc
 .
 (public_field_definition
  [(accessibility_modifier) (override_modifier) "static" "override"]* @modifier
  name: [(property_identifier) (private_property_identifier)] @name
  value: [(arrow_function) (function_expression) (generator_function)] @symbol.method))

; Parameter properties of a constructor declare a field of the class (ADR 0083). The field is
; written inside the constructor, `@lift` makes it a member of the class.
(formal_parameters
 [(required_parameter (accessibility_modifier) @modifier pattern: (identifier) @name) @symbol.field
  (required_parameter "readonly" @modifier pattern: (identifier) @name) @symbol.field
  (optional_parameter (accessibility_modifier) @modifier pattern: (identifier) @name) @symbol.field
  (optional_parameter "readonly" @modifier pattern: (identifier) @name) @symbol.field
  (required_parameter (override_modifier) @modifier pattern: (identifier) @name) @symbol.field
  (optional_parameter (override_modifier) @modifier pattern: (identifier) @name) @symbol.field] @lift)

; Members of an interface and of a declared class, and the members of an enum.
(interface_body
 (comment)+ @doc
 .
 (method_signature name: (property_identifier) @name return_type: (type_annotation [(type_identifier) (nested_type_identifier)] @return_type)?) @symbol.method)
(interface_body
 (method_signature name: (property_identifier) @name return_type: (type_annotation [(type_identifier) (nested_type_identifier)] @return_type)?) @symbol.method)
(interface_body
 (comment)+ @doc
 .
 (property_signature "readonly"? @modifier name: (property_identifier) @name) @symbol.property)
(interface_body
 (property_signature "readonly"? @modifier name: (property_identifier) @name) @symbol.property)
(enum_body
 (comment)+ @doc
 .
 [(property_identifier) @name @symbol.enum_member (enum_assignment name: (property_identifier) @name) @symbol.enum_member])
(enum_body
 [(property_identifier) @name @symbol.enum_member (enum_assignment name: (property_identifier) @name) @symbol.enum_member])
(ambient_declaration
 (class_declaration
  body: (class_body
   (comment)+ @doc
   .
   (method_signature
    [(accessibility_modifier) (override_modifier) "static" "get" "set"]* @modifier
    name: (property_identifier) @name return_type: (type_annotation [(type_identifier) (nested_type_identifier)] @return_type)?) @symbol.method)))
(ambient_declaration
 (class_declaration
  body: (class_body
   (method_signature
    [(accessibility_modifier) (override_modifier) "static" "get" "set"]* @modifier
    name: (property_identifier) @name return_type: (type_annotation [(type_identifier) (nested_type_identifier)] @return_type)?) @symbol.method)))

; Test cases of a test framework (`it("adds up", () => { ... })`, also `test`, `specify` and their
; `.only` and `.skip` forms): the callback has no name, so the title of the case names the test and
; the call is its body. Without it the calls inside the callback belong to the module and no test
; reaches the code they call.
(call_expression
  function: (identifier) @_runner
  arguments: (arguments
    . (string (string_fragment) @name)
    . [(arrow_function) (function_expression)])
  (#match? @_runner "^(it|test|specify)$")) @symbol.function
(call_expression
  function: (member_expression
    object: (identifier) @_runner
    property: (property_identifier) @_variant)
  arguments: (arguments
    . (string (string_fragment) @name)
    . [(arrow_function) (function_expression)])
  (#match? @_runner "^(it|test|specify)$")
  (#match? @_variant "^(only|skip|concurrent)$")) @symbol.function
; A title in a template string without a substitution (`it(`adds up`, () => {})`) and a table test
; (`it.each(rows)("adds %i", (n) => {})`, the title keeps its `%` placeholders) are test cases too.
(call_expression
  function: (identifier) @_runner
  arguments: (arguments
    . (template_string . (string_fragment) @name .)
    . [(arrow_function) (function_expression)])
  (#match? @_runner "^(it|test|specify)$")) @symbol.function
(call_expression
  function: (call_expression
    function: (member_expression
      object: (identifier) @_runner
      property: (property_identifier) @_each))
  arguments: (arguments
    . (string (string_fragment) @name)
    . [(arrow_function) (function_expression)])
  (#match? @_runner "^(it|test|specify)$")
  (#eq? @_each "each")) @symbol.function

; A `describe` block (also `context` and `suite`, and their `.only` and `.skip` forms) groups test
; cases. Its title names a class-like symbol that holds the cases, so two cases with the same title in
; different blocks have different paths and a name alone no longer leads to the first one only.
(call_expression
  function: (identifier) @_runner
  arguments: (arguments
    . [(string (string_fragment) @name)
       (template_string . (string_fragment) @name .)]
    . [(arrow_function) (function_expression)])
  (#match? @_runner "^(describe|context|suite)$")) @symbol.class
(call_expression
  function: (member_expression
    object: (identifier) @_runner
    property: (property_identifier) @_variant)
  arguments: (arguments
    . [(string (string_fragment) @name)
       (template_string . (string_fragment) @name .)]
    . [(arrow_function) (function_expression)])
  (#match? @_runner "^(describe|context|suite)$")
  (#match? @_variant "^(only|skip)$")) @symbol.class
