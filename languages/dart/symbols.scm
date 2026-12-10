; Dart declarations -> symbol kinds (basic tier, ADR 0175).
(class_declaration name: (identifier) @name) @symbol.class
(class_declaration (mixin_application_class . (identifier) @name)) @symbol.class
(mixin_declaration name: (identifier) @name) @symbol.trait
(enum_declaration name: (identifier) @name) @symbol.enum
(enum_entry name: (identifier) @name) @symbol.enum_member
(extension_declaration name: (identifier) @name) @symbol.class
(extension_type_declaration name: (extension_type_name (identifier) @name)) @symbol.class
(type_alias . (type_identifier) @name) @symbol.type_alias
(type_alias (type) . (type_identifier) @name) @symbol.type_alias

; Functions: top-level and local ones are functions, the ones in a type methods.
(source_file (function_declaration signature: (function_signature name: (identifier) @name)) @symbol.function)
(source_file (getter_declaration signature: (getter_signature name: (identifier) @name)) @symbol.function)
(method_declaration signature: (method_signature (function_signature name: (identifier) @name))) @symbol.method
(method_declaration signature: (method_signature (operator_signature operator: (_) @name))) @symbol.method
(method_declaration signature: (method_signature (getter_signature name: (identifier) @name))) @symbol.property
(declaration (function_signature name: (identifier) @name)) @symbol.method
(declaration (getter_signature name: (identifier) @name)) @symbol.property

; Constructors: the name is the last identifier in front of the parameters (`A.named` is `named`).
(method_declaration signature: (method_signature (factory_constructor_signature name: (identifier) @name . parameters: (formal_parameter_list)))) @symbol.constructor
(declaration [(constructor_signature name: (identifier) @name . parameters: (formal_parameter_list))
              (constant_constructor_signature name: (identifier) @name . parameters: (formal_parameter_list))
              (redirecting_factory_constructor_signature name: (identifier) @name . parameters: (formal_parameter_list))]) @symbol.constructor

; Fields and variables. `final` and `const` with a value are constants.
(member_declaration (declaration (static_final_declaration_list (static_final_declaration name: (identifier) @name) @symbol.constant)))
(member_declaration (declaration (initialized_identifier_list (initialized_identifier name: (identifier) @name) @symbol.field)))
(top_level_variable_declaration (static_final_declaration_list (static_final_declaration name: (identifier) @name) @symbol.constant))
(top_level_variable_declaration (initialized_identifier_list (initialized_identifier name: (identifier) @name) @symbol.property))
