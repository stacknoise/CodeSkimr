; Swift declarations -> symbol kinds (basic tier, ADR 0208).
; The keyword in front of the name tells the kind of a `class_declaration`. Of the modifiers all
; are captured: the pack decides in language.toml which ones are visibility and `static`.
(class_declaration (modifiers (_) @modifier)? declaration_kind: ["class" "actor"] name: (type_identifier) @name) @symbol.class
(class_declaration (modifiers (_) @modifier)? declaration_kind: "struct" name: (type_identifier) @name) @symbol.struct
(class_declaration (modifiers (_) @modifier)? declaration_kind: "enum" name: (type_identifier) @name) @symbol.enum
(protocol_declaration (modifiers (_) @modifier)? name: (type_identifier) @name) @symbol.trait
(typealias_declaration (modifiers (_) @modifier)? name: (type_identifier) @name) @symbol.type_alias

; A case line may declare several cases (`case a, b(Int)`): each name is a symbol of its own.
(enum_entry name: (simple_identifier) @name @symbol.enum_member)

; An extension adds members to a type that is declared elsewhere: it is a container, not a symbol.
(class_declaration declaration_kind: "extension" name: (user_type (type_identifier) @name)) @container

; Functions: at the top of a file functions, in a type or protocol methods. The name of an
; operator function is the operator. Two patterns: one query with the identifier and the
; operator tokens together took about a minute to compile (issue 2121). The `name` field also
; holds a return type, so the operators are picked by their text.
(source_file (function_declaration (modifiers (_) @modifier)? name: [(simple_identifier) (custom_operator) (bang)] @name) @symbol.function)
(source_file (function_declaration (modifiers (_) @modifier)? name: _ @name (#any-of? @name "==" "!=" "===" "!==" "<" ">" "<=" ">=" "+" "-" "*" "/" "%" "&" "|" "^" "~" "<<" ">>" "++" "--" "+=" "-=" "*=" "/=" "%=" "=")) @symbol.function)
(class_body (function_declaration (modifiers (_) @modifier)? name: [(simple_identifier) (custom_operator) (bang)] @name) @symbol.method)
(class_body (function_declaration (modifiers (_) @modifier)? name: _ @name (#any-of? @name "==" "!=" "===" "!==" "<" ">" "<=" ">=" "+" "-" "*" "/" "%" "&" "|" "^" "~" "<<" ">>" "++" "--" "+=" "-=" "*=" "/=" "%=" "=")) @symbol.method)
(enum_class_body (function_declaration (modifiers (_) @modifier)? name: [(simple_identifier) (custom_operator) (bang)] @name) @symbol.method)
(enum_class_body (function_declaration (modifiers (_) @modifier)? name: _ @name (#any-of? @name "==" "!=" "===" "!==" "<" ">" "<=" ">=" "+" "-" "*" "/" "%" "&" "|" "^" "~" "<<" ">>" "++" "--" "+=" "-=" "*=" "/=" "%=" "=")) @symbol.method)
(protocol_body (protocol_function_declaration (modifiers (_) @modifier)? name: [(simple_identifier) (custom_operator) (bang)] @name) @symbol.method)
(protocol_body (protocol_function_declaration (modifiers (_) @modifier)? name: _ @name (#any-of? @name "==" "!=" "===" "!==" "<" ">" "<=" ">=" "+" "-" "*" "/" "%" "&" "|" "^" "~" "<<" ">>" "++" "--" "+=" "-=" "*=" "/=" "%=" "=")) @symbol.method)
(init_declaration (modifiers (_) @modifier)? "init" @name) @symbol.constructor

; Properties. In a type: a computed one is a property, `let` with a value a constant, any other
; stored one a field. At the top of a file: `let` with a value is a constant, any other a property.
(class_body (property_declaration (modifiers (_) @modifier)? name: (pattern bound_identifier: (simple_identifier) @name) computed_value: (_)) @symbol.property)
(class_body (property_declaration (modifiers (_) @modifier)? (value_binding_pattern mutability: "let") name: (pattern bound_identifier: (simple_identifier) @name) value: (_)) @symbol.constant)
(class_body (property_declaration (modifiers (_) @modifier)? (value_binding_pattern mutability: "let") name: (pattern bound_identifier: (simple_identifier) @name) !value !computed_value) @symbol.field)
(class_body (property_declaration (modifiers (_) @modifier)? (value_binding_pattern mutability: "var") name: (pattern bound_identifier: (simple_identifier) @name) !computed_value) @symbol.field)
(enum_class_body (property_declaration (modifiers (_) @modifier)? name: (pattern bound_identifier: (simple_identifier) @name) computed_value: (_)) @symbol.property)
(enum_class_body (property_declaration (modifiers (_) @modifier)? (value_binding_pattern mutability: "let") name: (pattern bound_identifier: (simple_identifier) @name) value: (_)) @symbol.constant)
(enum_class_body (property_declaration (modifiers (_) @modifier)? (value_binding_pattern mutability: "let") name: (pattern bound_identifier: (simple_identifier) @name) !value !computed_value) @symbol.field)
(enum_class_body (property_declaration (modifiers (_) @modifier)? (value_binding_pattern mutability: "var") name: (pattern bound_identifier: (simple_identifier) @name) !computed_value) @symbol.field)
(source_file (property_declaration (modifiers (_) @modifier)? name: (pattern bound_identifier: (simple_identifier) @name) computed_value: (_)) @symbol.property)
(source_file (property_declaration (modifiers (_) @modifier)? (value_binding_pattern mutability: "let") name: (pattern bound_identifier: (simple_identifier) @name) value: (_) !computed_value) @symbol.constant)
(source_file (property_declaration (modifiers (_) @modifier)? (value_binding_pattern mutability: "var") name: (pattern bound_identifier: (simple_identifier) @name) !computed_value) @symbol.property)
(protocol_body (protocol_property_declaration (modifiers (_) @modifier)? name: (pattern bound_identifier: (simple_identifier) @name)) @symbol.property)
