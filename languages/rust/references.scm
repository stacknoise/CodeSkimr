; Rust occurrences -> reference kinds (blueprint 9.2, level 1: names only, the resolver decides).
; Declarations are not occurrences. `impl` blocks are containers (ADR 0039), so the occurrences in
; the head of an `impl` (the trait that is implemented, the type) belong to the type if it is
; declared in the same module (else to the enclosing module), and those in a function to the function. A supertrait is reported as `inherit` from the trait, a
; trait that is implemented as `implement`; a function of a trait implementation is an `override`
; of the trait function of that name. `Foo::new()` is a call with the receiver `Foo`, `Foo { .. }`
; a type use of Foo.

; Calls
(call_expression function: (identifier) @name) @reference.call
(call_expression function: (field_expression field: (field_identifier) @name)) @reference.call
(call_expression function: (scoped_identifier name: (identifier) @name)) @reference.call
(call_expression
  function: (generic_function
    function: [(identifier) @name
               (field_expression field: (field_identifier) @name)
               (scoped_identifier name: (identifier) @name)])) @reference.call

; Calls in the arguments of a macro (`vec![a()]`, `params![x.b()]`): the arguments are a flat run of
; tokens, so a call is a name followed by a group in parentheses. A name followed by `!` is a nested
; macro, not a call; `self`, a name and `::` in front of the name give the receiver as in an
; expression. The name of a nested macro (`name!(..)`) and a name behind `fn` are no call: `@not_reference` takes them out.
(token_tree (identifier) @not_reference . "!")
; A name behind `fn` in the template of a `macro_rules!` is a declaration of the generated code, no call.
(token_tree "fn" . (identifier) @not_reference)
(token_tree
  (identifier) @name
  .
  (token_tree) @_group
  (#match? @_group "^\\(")
  ) @reference.call
(token_tree
  "." @receiver.other
  .
  (identifier) @name
  .
  (token_tree) @_group
  (#match? @_group "^\\(")) @reference.call
(token_tree
  [(self) @receiver.own (identifier) @receiver]
  .
  "."
  .
  (identifier) @name
  .
  (token_tree) @_group
  (#match? @_group "^\\(")) @reference.call
(token_tree
  (identifier) @receiver
  .
  "::"
  .
  (identifier) @name
  .
  (token_tree) @_group
  (#match? @_group "^\\(")) @reference.call

; Paths in macro arguments (`vec![Style::Plain]`): the type or module in front and the name behind it.
(token_tree (identifier) @name . "::") @reference.read
(token_tree (identifier) @receiver . "::" . (identifier) @name) @reference.read

; A function that a `serde` attribute names (`#[serde(default = "name")]`) is called by the derive
(attribute_item
  (attribute
    (identifier) @_attribute
    arguments: (token_tree
      _ @_key
      .
      "="
      .
      (string_literal (string_content) @name)))
  (#eq? @_attribute "serde")
  (#match? @_key "^(default|skip_serializing_if|serialize_with|deserialize_with|from|into|try_from)$")
  (#match? @name "^[A-Za-z_][A-Za-z0-9_]*$")) @reference.call

; Inheritance and implementation
(trait_item
  bounds: (trait_bounds [(type_identifier) @name
                         (generic_type type: (type_identifier) @name)
                         (scoped_type_identifier name: (type_identifier) @name)])) @reference.inherit
(impl_item
  trait: [(type_identifier) @name
          (generic_type type: (type_identifier) @name)
          (scoped_type_identifier name: (type_identifier) @name)]) @reference.implement
(impl_item "for" body: (declaration_list (function_item name: (identifier) @name) @reference.override))
; The associated type of a trait implementation (`type Output = u32;`) stands in for that of the trait
(impl_item "for" body: (declaration_list (type_item name: (type_identifier) @name) @reference.override))

; Imports: the imported names (`use a::B`, `use a::{B, c::D}`, `use a::B as E`)
(use_declaration argument: (identifier) @name) @reference.import
(use_declaration argument: (scoped_identifier name: (identifier) @name)) @reference.import
(use_declaration argument: (use_as_clause path: (identifier) @name)) @reference.import
(use_declaration
  argument: (use_as_clause path: (scoped_identifier name: (identifier) @name))) @reference.import
(use_declaration
  argument: (scoped_use_list
    list: (use_list [(identifier) @name
                     (scoped_identifier name: (identifier) @name)
                     (use_as_clause path: (identifier) @name)
                     (use_as_clause path: (scoped_identifier name: (identifier) @name))]))) @reference.import

; The first segment of the path of an import (`codeskimr_codes` in `use codeskimr_codes::ErrorCode`)
; is the receiver of the imported name: it tells from which package of the workspace the name comes
; (ADR 0136). `crate`, `self` and `super` are no identifiers, so they give no receiver.
(use_declaration argument: [
    (scoped_identifier path: (identifier) @receiver.root name: (identifier) @name)
    (scoped_identifier path: (scoped_identifier path: (identifier) @receiver.root) name: (identifier) @name)
    (scoped_identifier path: (scoped_identifier path: (scoped_identifier path: (identifier) @receiver.root)) name: (identifier) @name)
    (use_as_clause path: (scoped_identifier path: (identifier) @receiver.root name: (identifier) @name))
    (use_as_clause path: (scoped_identifier path: (scoped_identifier path: (identifier) @receiver.root) name: (identifier) @name))]) @reference.import
(use_declaration
  argument: (scoped_use_list
    path: [(identifier) @receiver.root
           (scoped_identifier path: (identifier) @receiver.root)
           (scoped_identifier path: (scoped_identifier path: (identifier) @receiver.root))]
    list: (use_list [(identifier) @name
                     (scoped_identifier name: (identifier) @name)
                     (use_as_clause path: (identifier) @name)
                     (use_as_clause path: (scoped_identifier name: (identifier) @name))]))) @reference.import

; Type uses: annotations, field and return types, generic arguments, struct expressions, the type
; of an `impl` and the bounds of a type parameter. The name of a generic type (`Vec` in
; `Vec<Foo>`) counts as well; the traits of `impl` and of supertrait lists have patterns of their own.
[(parameter type: [(type_identifier) @name (scoped_type_identifier name: (type_identifier) @name) (generic_type type: (type_identifier) @name)])
 (field_declaration type: [(type_identifier) @name (scoped_type_identifier name: (type_identifier) @name) (generic_type type: (type_identifier) @name)])
 (let_declaration type: [(type_identifier) @name (scoped_type_identifier name: (type_identifier) @name) (generic_type type: (type_identifier) @name)])
 (const_item type: [(type_identifier) @name (scoped_type_identifier name: (type_identifier) @name) (generic_type type: (type_identifier) @name)])
 (static_item type: [(type_identifier) @name (scoped_type_identifier name: (type_identifier) @name) (generic_type type: (type_identifier) @name)])
 (type_item type: [(type_identifier) @name (scoped_type_identifier name: (type_identifier) @name) (generic_type type: (type_identifier) @name)])
 (impl_item type: [(type_identifier) @name (scoped_type_identifier name: (type_identifier) @name) (generic_type type: (type_identifier) @name)])
 (reference_type type: [(type_identifier) @name (scoped_type_identifier name: (type_identifier) @name) (generic_type type: (type_identifier) @name)])
 (pointer_type type: [(type_identifier) @name (scoped_type_identifier name: (type_identifier) @name) (generic_type type: (type_identifier) @name)])
 (ordered_field_declaration_list type: [(type_identifier) @name (scoped_type_identifier name: (type_identifier) @name) (generic_type type: (type_identifier) @name)])
 (qualified_type type: [(type_identifier) @name (scoped_type_identifier name: (type_identifier) @name) (generic_type type: (type_identifier) @name)])
 (type_cast_expression type: [(type_identifier) @name (scoped_type_identifier name: (type_identifier) @name) (generic_type type: (type_identifier) @name)])
 (function_item return_type: [(type_identifier) @name (scoped_type_identifier name: (type_identifier) @name) (generic_type type: (type_identifier) @name)])
 (function_signature_item return_type: [(type_identifier) @name (scoped_type_identifier name: (type_identifier) @name) (generic_type type: (type_identifier) @name)])
 (closure_expression return_type: [(type_identifier) @name (scoped_type_identifier name: (type_identifier) @name) (generic_type type: (type_identifier) @name)])
 (type_arguments [(type_identifier) @name (scoped_type_identifier name: (type_identifier) @name) (generic_type type: (type_identifier) @name)])
 (array_type element: [(type_identifier) @name (scoped_type_identifier name: (type_identifier) @name) (generic_type type: (type_identifier) @name)])
 (tuple_type [(type_identifier) @name (scoped_type_identifier name: (type_identifier) @name) (generic_type type: (type_identifier) @name)])
 (dynamic_type trait: [(type_identifier) @name (scoped_type_identifier name: (type_identifier) @name) (generic_type type: (type_identifier) @name)])
 (abstract_type trait: [(type_identifier) @name (scoped_type_identifier name: (type_identifier) @name) (generic_type type: (type_identifier) @name)])
 (type_parameter bounds: (trait_bounds [(type_identifier) @name (scoped_type_identifier name: (type_identifier) @name) (generic_type type: (type_identifier) @name)]))
 (where_predicate bounds: (trait_bounds [(type_identifier) @name (scoped_type_identifier name: (type_identifier) @name) (generic_type type: (type_identifier) @name)]))
 (struct_expression name: [(type_identifier) @name (scoped_type_identifier name: (type_identifier) @name) (generic_type type: (type_identifier) @name)])] @reference.type_use

; A generic type in front of `::` (`Foo::<u8>::new()`)
(scoped_identifier path: (generic_type type: (type_identifier) @name)) @reference.type_use

; Writes
(assignment_expression left: (identifier) @name) @reference.write
(assignment_expression left: (field_expression field: (field_identifier) @name)) @reference.write
(compound_assignment_expr left: (identifier) @name) @reference.write
(compound_assignment_expr left: (field_expression field: (field_identifier) @name)) @reference.write

; Reads: names in value positions (not the function of a call, not an assignment target)
[(arguments [(identifier) @name (field_expression field: (field_identifier) @name)])
 (return_expression [(identifier) @name (field_expression field: (field_identifier) @name)])
 (parenthesized_expression [(identifier) @name (field_expression field: (field_identifier) @name)])
 (try_expression [(identifier) @name (field_expression field: (field_identifier) @name)])
 (await_expression [(identifier) @name (field_expression field: (field_identifier) @name)])
 (array_expression [(identifier) @name (field_expression field: (field_identifier) @name)])
 (tuple_expression [(identifier) @name (field_expression field: (field_identifier) @name)])
 (unary_expression [(identifier) @name (field_expression field: (field_identifier) @name)])
 (index_expression [(identifier) @name (field_expression field: (field_identifier) @name)])
 (expression_statement [(identifier) @name (field_expression field: (field_identifier) @name)])
 (binary_expression left: [(identifier) @name (field_expression field: (field_identifier) @name)])
 (let_declaration value: [(identifier) @name (field_expression field: (field_identifier) @name)])
 (reference_expression value: [(identifier) @name (field_expression field: (field_identifier) @name)])
 (match_expression value: [(identifier) @name (field_expression field: (field_identifier) @name)])
 (for_expression value: [(identifier) @name (field_expression field: (field_identifier) @name)])
 (field_initializer value: [(identifier) @name (field_expression field: (field_identifier) @name)])
 (match_arm value: [(identifier) @name (field_expression field: (field_identifier) @name)])
 (closure_expression body: [(identifier) @name (field_expression field: (field_identifier) @name)])
 (_ right: [(identifier) @name (field_expression field: (field_identifier) @name)])
 (_ condition: [(identifier) @name (field_expression field: (field_identifier) @name)])] @reference.read
(shorthand_field_initializer (identifier) @name) @reference.read
; `Foo { a }` names the field `a` of `Foo`, not a bare name (also if a local `a` exists).
(struct_expression
  name: [((type_identifier) @receiver.own (#eq? @receiver.own "Self"))
         (type_identifier) @receiver.type
         (_) @receiver.other]
  body: (field_initializer_list (shorthand_field_initializer (identifier) @name)))
; `Foo { a: 1 }` writes the field `a` of `Foo`.
(field_initializer field: (field_identifier) @name) @reference.write
(struct_expression
  name: [((type_identifier) @receiver.own (#eq? @receiver.own "Self"))
         (type_identifier) @receiver.type
         (_) @receiver.other]
  body: (field_initializer_list (field_initializer field: (field_identifier) @name)))
; A path in a value position (`Style::Plain`, `limits::MAX`) reads its last name and the type or
; module in front of it
[(arguments (scoped_identifier [path: (identifier) @name name: (identifier) @name]))
 (let_declaration value: (scoped_identifier [path: (identifier) @name name: (identifier) @name]))
 (return_expression (scoped_identifier [path: (identifier) @name name: (identifier) @name]))
 (match_arm
   pattern: (match_pattern (scoped_identifier [path: (identifier) @name name: (identifier) @name])))
 (call_expression
   function: (scoped_identifier path: (identifier) @name (#not-eq? @name "Self")))
 (binary_expression
   [left: (scoped_identifier [path: (identifier) @name name: (identifier) @name])
    right: (scoped_identifier [path: (identifier) @name name: (identifier) @name])])] @reference.read
; Paths in patterns (`Receiver::Own`, `Self::Failed(_)`, `Kind::A | Kind::B`): the last name and the
; type in front of it
[(tuple_struct_pattern type: (scoped_identifier name: (identifier) @name))
 (struct_pattern type: (scoped_type_identifier name: (type_identifier) @name))
 (tuple_pattern (scoped_identifier name: (identifier) @name))
 (or_pattern (scoped_identifier name: (identifier) @name))
 (match_pattern (or_pattern (scoped_identifier name: (identifier) @name)))
 (tuple_struct_pattern (tuple_pattern (scoped_identifier name: (identifier) @name)))
 (tuple_struct_pattern (scoped_identifier name: (identifier) @name))] @reference.read
; the type in front (not `Self`, which is a use of the type of its own, below)
[(tuple_struct_pattern type: (scoped_identifier path: (identifier) @name (#not-eq? @name "Self")))
 (struct_pattern type: (scoped_type_identifier path: (identifier) @name (#not-eq? @name "Self")))
 (tuple_pattern (scoped_identifier path: (identifier) @name (#not-eq? @name "Self")))
 (or_pattern (scoped_identifier path: (identifier) @name (#not-eq? @name "Self")))
 (match_pattern (or_pattern (scoped_identifier path: (identifier) @name (#not-eq? @name "Self"))))
 (tuple_struct_pattern (tuple_pattern (scoped_identifier path: (identifier) @name (#not-eq? @name "Self"))))
 (tuple_struct_pattern (scoped_identifier path: (identifier) @name (#not-eq? @name "Self")))] @reference.read
; The type in front of the name of a struct pattern (`Shape::Area { width }`) is its receiver.
(struct_pattern
  type: (scoped_type_identifier
    path: [(identifier) @receiver
           (scoped_identifier name: (identifier) @receiver)]
    name: (type_identifier) @name))
; `Self` is the type that holds it: in a type position and in front of `::`
((type_identifier) @name @receiver.own (#eq? @name "Self")) @reference.type_use
(scoped_identifier path: ((identifier) @name @receiver.own (#eq? @name "Self"))) @reference.type_use
; The receiver of a member access: a variable or a type
(field_expression value: (identifier) @name) @reference.read
; A field in front of another member (`self.store.persist()`, `row.meta.id`) is read as well
(field_expression value: (field_expression field: (field_identifier) @name)) @reference.read

; ---------------------------------------------------------------------------------------------
; Receivers: what the syntax says about the thing in front of the dot or the `::` (blueprint 9.2,
; step 3). These patterns add facts to the occurrences above, they do not create occurrences.
; `self` and `Self` are the enclosing object.
(field_expression
  value: [(self) @receiver.own
          (identifier) @receiver
          (call_expression function: (scoped_identifier path: (identifier) @receiver.type))
          (struct_expression name: (type_identifier) @receiver.type)
          (field_expression field: (field_identifier) @receiver.call)
          (_) @receiver.other]
  field: (field_identifier) @name)
(scoped_identifier
  path: [((identifier) @receiver.own (#eq? @receiver.own "Self"))
         (identifier) @receiver
         (scoped_identifier name: (identifier) @receiver)
         (generic_type type: (type_identifier) @receiver)
         (_) @receiver.other]
  name: (identifier) @name)

; ---------------------------------------------------------------------------------------------
; Type parameters: `T: Foo` and `where T: Foo` make a receiver of type `T` count as a `Foo`
; (ADR 0243).
(type_parameter
  name: (type_identifier) @type_param
  bounds: (trait_bounds [(type_identifier) @type_bound
                  (generic_type type: (type_identifier) @type_bound)
                  (scoped_type_identifier name: (type_identifier) @type_bound)]))
(where_predicate
  left: (type_identifier) @type_param
  bounds: (trait_bounds [(type_identifier) @type_bound
                  (generic_type type: (type_identifier) @type_bound)
                  (scoped_type_identifier name: (type_identifier) @type_bound)]))

; ---------------------------------------------------------------------------------------------
; Scopes: nodes in which a declared name is visible.
[(function_item) (impl_item) (trait_item) (closure_expression) (block) (for_expression) (match_arm) (if_expression)
 (while_expression)] @scope

; ---------------------------------------------------------------------------------------------
; Locals and parameters hide members of the same name (step 1). A declared type, a creation with
; `Foo::new()` or a struct expression tells the type of a receiver.
(parameter pattern: (identifier) @local)
(parameter
  pattern: (identifier) @local
  type: [(type_identifier) @declared_type
         (generic_type type: (type_identifier) @declared_type)
         (reference_type type: [(type_identifier) @declared_type
                                (generic_type type: (type_identifier) @declared_type)])])
(closure_parameters (identifier) @local)
(closure_parameters (parameter pattern: (identifier) @local))
(let_declaration pattern: (identifier) @local)
(let_declaration
  pattern: (identifier) @local
  type: [(type_identifier) @declared_type
         (generic_type type: (type_identifier) @declared_type)
         (reference_type type: [(type_identifier) @declared_type
                                (generic_type type: (type_identifier) @declared_type)])])
(let_declaration
  pattern: (identifier) @local
  value: (call_expression function: (scoped_identifier path: (identifier) @declared_type)))
(let_declaration
  pattern: (identifier) @local
  value: (struct_expression name: (type_identifier) @declared_type))
(let_declaration pattern: (mut_pattern (identifier) @local))
(for_expression pattern: (identifier) @local)
(for_expression pattern: (mut_pattern (identifier) @local))

; Names bound by a pattern in any position (`let`, `for`, `if let`, `while let`, `match` arms):
; inside tuple, tuple-struct, struct, slice, reference, `mut`, `ref`, `@` and or patterns. Where a
; bare identifier can also be a variant or a constant (`None`, `FOO`), only a lower case start counts.
(match_pattern (identifier) @local (#match? @local "^[a-z_]"))
(tuple_pattern (identifier) @local (#match? @local "^[a-z_]"))
(tuple_struct_pattern type: (_) (identifier) @local (#match? @local "^[a-z_]"))
(slice_pattern (identifier) @local (#match? @local "^[a-z_]"))
(or_pattern (identifier) @local (#match? @local "^[a-z_]"))
(mut_pattern (identifier) @local)
(ref_pattern (identifier) @local)
(reference_pattern (identifier) @local (#match? @local "^[a-z_]"))
; `name @ pattern`: the first name is always the binding
(captured_pattern . (identifier) @local)
(field_pattern name: (shorthand_field_identifier) @local)
(field_pattern pattern: (identifier) @local (#match? @local "^[a-z_]"))

; Fields tell the type of a receiver, but an occurrence of them is a reference.
(field_declaration
  name: (field_identifier) @field
  type: [(type_identifier) @declared_type
         (generic_type type: (type_identifier) @declared_type)
         (reference_type type: [(type_identifier) @declared_type
                                (generic_type type: (type_identifier) @declared_type)])])
