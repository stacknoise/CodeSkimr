; PHP declarations -> symbol kinds (blueprint 8.1, ADR 0210). A docblock directly above a
; declaration is its documentation (`[doc_block]`: only `/** */` blocks count). Visibility keywords
; and `static` are captured as modifiers; `__construct` is captured as a modifier too, which makes
; the method a constructor (`[modifier_kinds]`). Parameters, local variables and anonymous classes
; are no symbols.
; A namespace without braces holds the rest of the file, so the program closes it.
(namespace_definition name: (namespace_name) @name body: (_)) @symbol.namespace
(program (namespace_definition name: (namespace_name) @name !body) @symbol.namespace) @scope_end

; Types
((comment)? @doc . (class_declaration name: (name) @name) @symbol.class)
((comment)? @doc . (interface_declaration name: (name) @name) @symbol.interface)
((comment)? @doc . (trait_declaration name: (name) @name) @symbol.trait)
((comment)? @doc . (enum_declaration name: (name) @name) @symbol.enum)

; Callables
((comment)? @doc . (function_definition name: (name) @name) @symbol.function)
((comment)? @doc .
 (method_declaration
   [(visibility_modifier) (static_modifier)]* @modifier
   name: (name) @name) @symbol.method)
(method_declaration
  name: (name) @name @modifier (#eq? @name "__construct")) @symbol.method

; Data members. One symbol per element (`public int $a, $b;`).
((comment)? @doc .
 (property_declaration
   [(visibility_modifier) (static_modifier)]* @modifier
   (property_element name: (variable_name (name) @name)) @symbol.property))
; A promoted constructor parameter declares a property.
(property_promotion_parameter
  visibility: (visibility_modifier) @modifier
  name: (variable_name (name) @name)) @symbol.property

; Constants: `const A = 1, B = 2;` in a class, an interface, a trait or at the top of a file, and
; the cases of an enum. Every constant gets the whole declaration as its signature.
((comment)? @doc .
 (const_declaration
   (visibility_modifier)? @modifier
   (const_element (name) @name) @symbol.constant) @signature)
((comment)? @doc . (enum_case name: (name) @name) @symbol.enum_member)
