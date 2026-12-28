; Rust declarations -> symbol kinds (blueprint 8.1, ADR 0026). `///` and `/** */` comments directly
; above a declaration (attributes may sit in between) are its documentation; the tokens of a
; visibility modifier (`pub`, `crate`, `super`, `self`, `in`) are the visibility words.
; `impl` blocks are no symbols but containers (ADR 0039): their members belong to the type the block
; names, so a function inside one is a method of that type (`mod::Type::method`; the type is its
; parent if it is declared in the same module). A `for` in the head makes the methods of a trait
; implementation public, see language.toml.

; Declarations that look the same wherever they stand. Documentation is not queried: the adapter
; takes the comments before the declaration (`doc_before_declaration` in language.toml), because a
; quantified comment pattern makes the query slow (issue #107).

[(mod_item
   (visibility_modifier ["pub" "in" (crate) (super) (self)] @modifier)*
   name: (identifier) @name) @symbol.namespace
  (struct_item
   (visibility_modifier ["pub" "in" (crate) (super) (self)] @modifier)*
   name: (type_identifier) @name) @symbol.struct
  (union_item
   (visibility_modifier ["pub" "in" (crate) (super) (self)] @modifier)*
   name: (type_identifier) @name) @symbol.union
  (enum_item
   (visibility_modifier ["pub" "in" (crate) (super) (self)] @modifier)*
   name: (type_identifier) @name) @symbol.enum
  (trait_item
   (visibility_modifier ["pub" "in" (crate) (super) (self)] @modifier)*
   name: (type_identifier) @name) @symbol.trait
  (type_item
   (visibility_modifier ["pub" "in" (crate) (super) (self)] @modifier)*
   name: (type_identifier) @name) @symbol.type_alias
  (associated_type name: (type_identifier) @name) @symbol.type_alias
  (const_item
   (visibility_modifier ["pub" "in" (crate) (super) (self)] @modifier)*
   name: (identifier) @name) @symbol.constant
  (static_item
   (visibility_modifier ["pub" "in" (crate) (super) (self)] @modifier)*
   name: (identifier) @name) @symbol.constant
  (enum_variant name: (identifier) @name) @symbol.enum_member
  (field_declaration
   (visibility_modifier ["pub" "in" (crate) (super) (self)] @modifier)*
   name: (field_identifier) @name
   type: (_) @return_type) @symbol.field]

; Functions. A function directly in a module, a function body or at the top of a file is a
; `function`; in an `impl` or a trait it is a `method`. The adapter merges the matches of one
; declaration, so the name, the visibility and `static` are queried by patterns of their own.

; Functions of a module or a block
[(source_file (function_item name: (identifier) @name ) @symbol.function)
 (mod_item body: (declaration_list (function_item name: (identifier) @name ) @symbol.function))
 (block (function_item name: (identifier) @name ) @symbol.function)]
[(source_file (function_item (visibility_modifier ["pub" "in" (crate) (super) (self)] @modifier)* name: (identifier) @name ) @symbol.function)
 (mod_item body: (declaration_list (function_item (visibility_modifier ["pub" "in" (crate) (super) (self)] @modifier)* name: (identifier) @name ) @symbol.function))
 (block (function_item (visibility_modifier ["pub" "in" (crate) (super) (self)] @modifier)* name: (identifier) @name ) @symbol.function)]

; The entry point of a program (`fn main` at the top of a file) is called by the runtime: the word `main` makes it public
(source_file (function_item name: (identifier) @name @modifier (#eq? @name "main")) @symbol.function)

; Methods of an impl block; a `for` in its head is a trait implementation
(impl_item "for"? @modifier body: (declaration_list (function_item name: (identifier) @name ) @symbol.method))
(impl_item  body: (declaration_list (function_item (visibility_modifier ["pub" "in" (crate) (super) (self)] @modifier)* name: (identifier) @name ) @symbol.method))
(impl_item  body: (declaration_list (function_item name: (identifier) @name parameters: [(parameters . (parameter)) (parameters . "(" . ")")] @static) @symbol.method))

; The associated type of a trait implementation (`type Output = u32;`) is public like its methods: the trait asks for it
(impl_item "for" @modifier body: (declaration_list (type_item name: (type_identifier) @name) @symbol.type_alias))

; Methods of a trait: with a default body or only a signature
(trait_item body: (declaration_list [(function_item name: (identifier) @name ) @symbol.method (function_signature_item name: (identifier) @name ) @symbol.method]))
(trait_item body: (declaration_list [(function_item name: (identifier) @name parameters: [(parameters . (parameter)) (parameters . "(" . ")")] @static) @symbol.method (function_signature_item name: (identifier) @name parameters: [(parameters . (parameter)) (parameters . "(" . ")")] @static) @symbol.method]))

; The type an `impl` block belongs to: `impl Foo`, `impl Trait for Foo`, `impl<T> Foo<T>` and the
; same behind a reference (`impl Trait for &'a mut Foo<T>`, ADR 0310). Other heads
; (`impl Foo<T> for [T]`, a path such as `a::Foo`) have no container; their members stay with the
; enclosing module.
(impl_item type: [(type_identifier) @name
                  (generic_type type: (type_identifier) @name)
                  (reference_type type: [(type_identifier) @name
                                         (generic_type type: (type_identifier) @name)])]) @container
