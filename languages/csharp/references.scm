; C# occurrences -> reference kinds (blueprint 9.2, level 1: names only, the resolver decides).
; Declarations are not occurrences. A base type is reported as `inherit`; the resolver turns it
; into `implement` when the name resolves to an interface.

; Calls. `new Foo()` is reported as a type use of Foo (the `type:` field below).
(invocation_expression function: (identifier) @name arguments: (argument_list) @arguments) @reference.call
(invocation_expression function: (generic_name . (identifier) @name) arguments: (argument_list) @arguments) @reference.call
(invocation_expression function: (member_access_expression name: (identifier) @name) arguments: (argument_list) @arguments) @reference.call
(invocation_expression
  function: (member_access_expression name: (generic_name . (identifier) @name))
  arguments: (argument_list) @arguments) @reference.call
(invocation_expression
  function: (member_binding_expression name: (identifier) @name)
  arguments: (argument_list) @arguments) @reference.call

; Inheritance
(base_list (identifier) @name) @reference.inherit
(base_list (generic_name . (identifier) @name)) @reference.inherit
(base_list (qualified_name name: (identifier) @name)) @reference.inherit

; Overrides: the member name is the target
(method_declaration (modifier "override") name: (identifier) @name) @reference.override
(property_declaration (modifier "override") name: (identifier) @name) @reference.override

; Imports
(using_directive . (identifier) @name .) @reference.import
(using_directive (qualified_name) @name) @reference.import

; Type uses
(_ type: (identifier) @name) @reference.type_use
(_ type: (generic_name . (identifier) @name)) @reference.type_use
(_ type: (qualified_name name: (identifier) @name)) @reference.type_use
(_ returns: (identifier) @name) @reference.type_use
(_ returns: (generic_name . (identifier) @name)) @reference.type_use
(_ returns: (qualified_name name: (identifier) @name)) @reference.type_use
(type_argument_list (identifier) @name) @reference.type_use
(type_argument_list (generic_name . (identifier) @name)) @reference.type_use
(type_parameter_constraint (type (identifier) @name)) @reference.type_use

; Attributes: `[Marker]` names `MarkerAttribute` or `Marker` (ADR 0302)
(attribute name: (identifier) @name @attribute) @reference.type_use
(attribute name: (generic_name . (identifier) @name @attribute)) @reference.type_use
(attribute name: (qualified_name name: (identifier) @name @attribute)) @reference.type_use

; Writes
(assignment_expression left: (identifier) @name) @reference.write
(assignment_expression left: (member_access_expression name: (identifier) @name)) @reference.write
(assignment_expression left: (conditional_access_expression (member_access_expression name: (identifier) @name))) @reference.write
(postfix_unary_expression (identifier) @name) @reference.write
(prefix_unary_expression ["++" "--"] (identifier) @name) @reference.write
(postfix_unary_expression (member_access_expression name: (identifier) @name) ["++" "--"]) @reference.write
(prefix_unary_expression ["++" "--"] (member_access_expression name: (identifier) @name)) @reference.write

; Reads: names in value positions (not the function of a call, not an assignment target)
; One pattern per parent: an alternation in front of the children never matches (issue #77).
(argument
  !name
  [(identifier) @name
   (member_access_expression name: (identifier) @name)]) @reference.read
; The value of a named argument. The label itself (`Flag` in `Flag: true`) is no read of a variable:
; it names a parameter, see the pattern for object creations below.
(argument
  ":" .
  [(identifier) @name
   (member_access_expression name: (identifier) @name)]) @reference.read
(return_statement
  [(identifier) @name
   (member_access_expression name: (identifier) @name)]) @reference.read
(arrow_expression_clause
  [(identifier) @name
   (member_access_expression name: (identifier) @name)]) @reference.read
(interpolation
  [(identifier) @name
   (member_access_expression name: (identifier) @name)]) @reference.read
(parenthesized_expression
  [(identifier) @name
   (member_access_expression name: (identifier) @name)]) @reference.read
(await_expression
  [(identifier) @name
   (member_access_expression name: (identifier) @name)]) @reference.read
(throw_expression
  [(identifier) @name
   (member_access_expression name: (identifier) @name)]) @reference.read
(attribute_argument
  [(identifier) @name
   (member_access_expression name: (identifier) @name)]) @reference.read
(constant_pattern
  [(identifier) @name
   (member_access_expression name: (identifier) @name)]) @reference.read
(switch_section
  [(identifier) @name
   (member_access_expression name: (identifier) @name)]) @reference.read
(initializer_expression
  [(identifier) @name
   (member_access_expression name: (identifier) @name)]) @reference.read
(anonymous_object_creation_expression
  [(identifier) @name
   (member_access_expression name: (identifier) @name)]) @reference.read
(yield_statement
  [(identifier) @name
   (member_access_expression name: (identifier) @name)]) @reference.read
(cast_expression
  value: [(identifier) @name
          (member_access_expression name: (identifier) @name)]) @reference.read
(lambda_expression
  body: [(identifier) @name
         (member_access_expression name: (identifier) @name)]) @reference.read
(variable_declarator
  name: (_)
  .
  [(identifier) @name
   (member_access_expression name: (identifier) @name)]) @reference.read
(binary_expression
  [left: (identifier) @name
   right: (identifier) @name
   left: (member_access_expression name: (identifier) @name)
   right: (member_access_expression name: (identifier) @name)]) @reference.read
(assignment_expression
  [right: (identifier) @name
   right: (member_access_expression name: (identifier) @name)]) @reference.read
(conditional_expression
  [condition: (identifier) @name
   consequence: (identifier) @name
   alternative: (identifier) @name
   condition: (member_access_expression name: (identifier) @name)
   consequence: (member_access_expression name: (identifier) @name)
   alternative: (member_access_expression name: (identifier) @name)]) @reference.read
; Any other member access in a value position reads the member: `!a.B`, `a.B is null`, `a.B!`,
; `a.B[0]`, `if (a.B)`, `foreach (var x in a.B)`, `switch (a.B)`, `lock (a.B)` (a negated access was
; lost before). A name that is called or written is no read (the extraction keeps call and write only).
(member_access_expression name: (identifier) @name) @reference.read
(prefix_unary_expression ["!" "-" "+" "~" "^"] (identifier) @name) @reference.read
(postfix_unary_expression (identifier) @name "!") @reference.read
(if_statement condition: (identifier) @name) @reference.read
(while_statement condition: (identifier) @name) @reference.read
(foreach_statement right: (identifier) @name) @reference.read
(is_expression left: (identifier) @name) @reference.read
(is_pattern_expression expression: (identifier) @name) @reference.read
(switch_statement value: (identifier) @name) @reference.read
(element_access_expression expression: (identifier) @name) @reference.read
(lock_statement (identifier) @name) @reference.read
(do_statement condition: (identifier) @name) @reference.read
(for_statement condition: (identifier) @name) @reference.read
; The receiver of a member access: a variable or a type
(member_access_expression expression: (identifier) @name) @reference.read
; A member that is itself the receiver of a chain: `Against` in `Guard.Against.Null(x)` (issue #183)
(member_access_expression expression: (member_access_expression name: (identifier) @name)) @reference.read
; Null-conditional access: `a?.B`, `a?.B?.C` and `a?[0]` read the receiver `a` and the member `B`
; (`a?.B()` is a call: the extraction keeps the call only).
(conditional_access_expression condition: (identifier) @name) @reference.read
(conditional_access_expression (member_binding_expression name: (identifier) @name)) @reference.read
; The grammar nests what follows the first `?.`: `a?.B.C` is the access `a` with the member access `.B.C`
; inside, and `a?.B?.C` an access in an access. The member right after the `?.` is read, too.
(conditional_access_expression
  (member_access_expression expression: (member_binding_expression name: (identifier) @name))) @reference.read

; ---------------------------------------------------------------------------------------------
; Receivers: what the syntax says about the thing in front of the dot (blueprint 9.2, step 3).
; These patterns add facts to the occurrences above, they do not create occurrences.
(member_access_expression
  expression: ["this" @receiver.own
               "base" @receiver.base
               (identifier) @receiver
               (object_creation_expression type: (identifier) @receiver.type)
               (member_access_expression name: (identifier) @receiver.call)
               (invocation_expression
                 function: [(identifier) @receiver.call
                            (member_access_expression name: (identifier) @receiver.call)])
               (_) @receiver.other]
  name: [(identifier) @name (generic_name . (identifier) @name)])
(conditional_access_expression
  condition: ["this" @receiver.own
              "base" @receiver.base
              (identifier) @receiver
              (_) @receiver.other]
  [(member_binding_expression name: [(identifier) @name (generic_name . (identifier) @name)])
   (invocation_expression function: (member_binding_expression name: [(identifier) @name (generic_name . (identifier) @name)]))])

(conditional_access_expression
  condition: ["this" @receiver.own
              "base" @receiver.base
              (identifier) @receiver
              (_) @receiver.other]
  (member_access_expression
    expression: (member_binding_expression name: [(identifier) @name (generic_name . (identifier) @name)])))
(conditional_access_expression
  condition: ["this" @receiver.own
              "base" @receiver.base
              (identifier) @receiver
              (_) @receiver.other]
  (conditional_access_expression
    condition: (member_binding_expression name: [(identifier) @name (generic_name . (identifier) @name)])))

; More receivers: `n!`, `(T)x`, `x as T`, `this.field`, `(x)` and `await x?.M()` (the await wraps the
; whole conditional access, so the receiver is a plain condition). An object initializer names members of its type.
(member_access_expression
  expression: (postfix_unary_expression . (identifier) @receiver .)
  name: [(identifier) @name (generic_name . (identifier) @name)])
(member_access_expression
  expression: (parenthesized_expression . (identifier) @receiver .)
  name: [(identifier) @name (generic_name . (identifier) @name)])
(member_access_expression
  expression: [(parenthesized_expression (cast_expression type: [(identifier) @receiver.type (generic_name . (identifier) @receiver.type)]))
               (parenthesized_expression (as_expression right: [(identifier) @receiver.type (generic_name . (identifier) @receiver.type)]))
               (postfix_unary_expression (parenthesized_expression (cast_expression type: [(identifier) @receiver.type (generic_name . (identifier) @receiver.type)])))
               (postfix_unary_expression (parenthesized_expression (as_expression right: [(identifier) @receiver.type (generic_name . (identifier) @receiver.type)])))]
  name: [(identifier) @name (generic_name . (identifier) @name)])
(member_access_expression
  expression: (member_access_expression expression: "this" name: (identifier) @receiver.member)
  name: [(identifier) @name (generic_name . (identifier) @name)])
(conditional_access_expression
  condition: (postfix_unary_expression . (identifier) @receiver .)
  [(member_binding_expression name: [(identifier) @name (generic_name . (identifier) @name)])
   (invocation_expression function: (member_binding_expression name: [(identifier) @name (generic_name . (identifier) @name)]))])
(conditional_access_expression
  condition: (member_access_expression expression: "this" name: (identifier) @receiver.member)
  [(member_binding_expression name: [(identifier) @name (generic_name . (identifier) @name)])
   (invocation_expression function: (member_binding_expression name: [(identifier) @name (generic_name . (identifier) @name)]))])
; The label of a named argument of `new T(..)` names a parameter of T: for a record that is the property
; of the same name (ADR 0276). For any other call the label is no reference.
(object_creation_expression
  type: [(identifier) @receiver.type (generic_name . (identifier) @receiver.type)]
  arguments: (argument_list (argument name: (identifier) @name))) @reference.read
; `new(..)` without a type: the type is unknown, so the label stays a probable read of every property of that name.
(implicit_object_creation_expression
  (argument_list (argument name: (identifier) @name))) @reference.read
; The type of a `new(..)` follows from where it stands (ADR 0286): the return type of a method or
; property whose body it is, or the declared type of the variable it initialises. In a collection
; expression `[new(..), ..]` it is the element type of an array or of a type with one type argument.
(method_declaration
  returns: [(identifier) @receiver.type (generic_name . (identifier) @receiver.type)]
  body: [(arrow_expression_clause (implicit_object_creation_expression (argument_list (argument name: (identifier) @name))))
         (block (return_statement (implicit_object_creation_expression (argument_list (argument name: (identifier) @name)))))]
  (#not-match? @receiver.type "^(Task|ValueTask)$"))
(property_declaration
  type: [(identifier) @receiver.type (generic_name . (identifier) @receiver.type)]
  value: (arrow_expression_clause (implicit_object_creation_expression (argument_list (argument name: (identifier) @name))))
  (#not-match? @receiver.type "^(Task|ValueTask)$"))
(variable_declaration
  type: [(identifier) @receiver.type (generic_name . (identifier) @receiver.type)]
  (variable_declarator (implicit_object_creation_expression (argument_list (argument name: (identifier) @name))))
  (#not-match? @receiver.type "^(Task|ValueTask)$"))
; An async method returns the creation as the value inside its `Task<T>` or `ValueTask<T>`.
(method_declaration
  returns: (generic_name . (identifier) @_task (type_argument_list . (identifier) @receiver.type .))
  body: [(arrow_expression_clause (implicit_object_creation_expression (argument_list (argument name: (identifier) @name))))
         (block (return_statement (implicit_object_creation_expression (argument_list (argument name: (identifier) @name)))))]
  (#match? @_task "^(Task|ValueTask)$"))
(method_declaration
  returns: [(array_type type: (identifier) @receiver.type) (generic_name (type_argument_list . (identifier) @receiver.type .))]
  body: [(arrow_expression_clause (collection_expression (collection_element (expression_element (implicit_object_creation_expression (argument_list (argument name: (identifier) @name)))))))
         (block (return_statement (collection_expression (collection_element (expression_element (implicit_object_creation_expression (argument_list (argument name: (identifier) @name))))))))])
(variable_declaration
  type: [(array_type type: (identifier) @receiver.type) (generic_name (type_argument_list . (identifier) @receiver.type .))]
  (variable_declarator (collection_expression (collection_element (expression_element (implicit_object_creation_expression (argument_list (argument name: (identifier) @name))))))))
(object_creation_expression
  type: [(identifier) @receiver.type (generic_name . (identifier) @receiver.type)]
  initializer: (initializer_expression (assignment_expression left: (identifier) @name)))

; ---------------------------------------------------------------------------------------------
; Scopes: nodes in which a declared name is visible.
([(block) (for_statement) (foreach_statement) (using_statement) (lambda_expression)
  (anonymous_method_expression) (method_declaration) (constructor_declaration)
  (operator_declaration) (local_function_statement) (accessor_declaration) (catch_clause)
  (switch_section) (class_declaration) (struct_declaration) (record_declaration)
  (interface_declaration) (query_expression)] @scope)

; ---------------------------------------------------------------------------------------------
; Type parameters: `where T : IFoo` makes a receiver of type `T` count as an `IFoo` (ADR 0243).
; `class`, `struct`, `new()` and `notnull` name no type and are not matched.
(type_parameter_constraints_clause
  (identifier) @type_param
  (type_parameter_constraint
    type: [(identifier) @type_bound
           (generic_name . (identifier) @type_bound)
           (qualified_name name: (identifier) @type_bound)]))

; ---------------------------------------------------------------------------------------------
; Locals and parameters hide members of the same name (step 1). A declared type, or the type of
; `new Foo()` behind `var`, tells the type of a receiver. A type outside the project is a type
; too; its members are not project symbols. Positional record parameters are properties and are
; not listed here.
(_ parameters: (parameter_list (parameter name: (identifier) @local)))
(_ parameters: (parameter_list
  (parameter
    type: [(identifier) @declared_type
           (generic_name . (identifier) @declared_type)
           (qualified_name name: (identifier) @declared_type)
           (nullable_type [(identifier) @declared_type (generic_name . (identifier) @declared_type) (qualified_name name: (identifier) @declared_type)])
           (predefined_type) @declared_type
           (array_type) @declared_type]
    name: (identifier) @local)))
(class_declaration (parameter_list (parameter name: (identifier) @local)))
(struct_declaration (parameter_list (parameter name: (identifier) @local)))
(indexer_declaration parameters: (bracketed_parameter_list (parameter name: (identifier) @local)))
(lambda_expression parameters: (implicit_parameter) @local)

(local_declaration_statement
  (variable_declaration (variable_declarator name: (identifier) @local)))
(for_statement
  initializer: (variable_declaration (variable_declarator name: (identifier) @local)))
(using_statement
  (variable_declaration (variable_declarator name: (identifier) @local)))
(local_declaration_statement
  (variable_declaration
    type: [(identifier) @declared_type
           (generic_name . (identifier) @declared_type)
           (qualified_name name: (identifier) @declared_type)
           (nullable_type [(identifier) @declared_type (generic_name . (identifier) @declared_type) (qualified_name name: (identifier) @declared_type)])
           (predefined_type) @declared_type
           (array_type) @declared_type]
    (variable_declarator name: (identifier) @local)))
(for_statement initializer:
  (variable_declaration
    type: [(identifier) @declared_type
           (generic_name . (identifier) @declared_type)
           (qualified_name name: (identifier) @declared_type)
           (nullable_type [(identifier) @declared_type (generic_name . (identifier) @declared_type) (qualified_name name: (identifier) @declared_type)])
           (predefined_type) @declared_type
           (array_type) @declared_type]
    (variable_declarator name: (identifier) @local)))
(using_statement
  (variable_declaration
    type: [(identifier) @declared_type
           (generic_name . (identifier) @declared_type)
           (qualified_name name: (identifier) @declared_type)
           (nullable_type [(identifier) @declared_type (generic_name . (identifier) @declared_type) (qualified_name name: (identifier) @declared_type)])
           (predefined_type) @declared_type
           (array_type) @declared_type]
    (variable_declarator name: (identifier) @local)))
; `var x = new T()`, `var x = (T)e` and `var x = e as T`: the initializer names the type.
(variable_declaration
  type: (implicit_type)
  (variable_declarator
    name: (identifier) @local
    [(object_creation_expression
       type: [(identifier) @declared_type
              (generic_name . (identifier) @declared_type)
              (qualified_name name: (identifier) @declared_type)])
     (cast_expression
       type: [(identifier) @declared_type
              (generic_name . (identifier) @declared_type)
              (qualified_name name: (identifier) @declared_type)])
     (as_expression
       right: [(identifier) @declared_type
               (generic_name . (identifier) @declared_type)
               (qualified_name name: (identifier) @declared_type)])]))
(foreach_statement left: (identifier) @local)
(foreach_statement
  type: [(identifier) @declared_type
         (generic_name . (identifier) @declared_type)
         (qualified_name name: (identifier) @declared_type)
         (predefined_type) @declared_type]
  left: (identifier) @local)
(catch_declaration name: (identifier) @local)
(catch_declaration
  type: [(identifier) @declared_type (qualified_name name: (identifier) @declared_type)]
  name: (identifier) @local)
(declaration_pattern name: (identifier) @local)
(declaration_expression name: (identifier) @local)

; Query variables, tuple deconstruction, patterns, `out` declarations and primary constructor
; parameters declare names too; a type, where the syntax names one, tells the type of a receiver.
(from_clause name: (identifier) @local)
(from_clause
  type: [(identifier) @declared_type
           (generic_name . (identifier) @declared_type)
           (qualified_name name: (identifier) @declared_type)
           (nullable_type [(identifier) @declared_type (generic_name . (identifier) @declared_type) (qualified_name name: (identifier) @declared_type)])
           (predefined_type) @declared_type
           (array_type) @declared_type]
  name: (identifier) @local)
(let_clause . (identifier) @local)
(join_clause . (identifier) @local)
(join_into_clause (identifier) @local)
(query_expression (identifier) @local)
(parenthesized_variable_designation name: (identifier) @local)
(recursive_pattern name: (identifier) @local)
(recursive_pattern
  type: [(identifier) @declared_type
           (generic_name . (identifier) @declared_type)
           (qualified_name name: (identifier) @declared_type)
           (nullable_type [(identifier) @declared_type (generic_name . (identifier) @declared_type) (qualified_name name: (identifier) @declared_type)])
           (predefined_type) @declared_type
           (array_type) @declared_type]
  name: (identifier) @local)
(declaration_pattern
  type: [(identifier) @declared_type
           (generic_name . (identifier) @declared_type)
           (qualified_name name: (identifier) @declared_type)
           (nullable_type [(identifier) @declared_type (generic_name . (identifier) @declared_type) (qualified_name name: (identifier) @declared_type)])
           (predefined_type) @declared_type
           (array_type) @declared_type]
  name: (identifier) @local)
(declaration_expression
  type: [(identifier) @declared_type
           (generic_name . (identifier) @declared_type)
           (qualified_name name: (identifier) @declared_type)
           (nullable_type [(identifier) @declared_type (generic_name . (identifier) @declared_type) (qualified_name name: (identifier) @declared_type)])
           (predefined_type) @declared_type
           (array_type) @declared_type]
  name: (identifier) @local)
(class_declaration (parameter_list (parameter
  type: [(identifier) @declared_type
           (generic_name . (identifier) @declared_type)
           (qualified_name name: (identifier) @declared_type)
           (nullable_type [(identifier) @declared_type (generic_name . (identifier) @declared_type) (qualified_name name: (identifier) @declared_type)])
           (predefined_type) @declared_type
           (array_type) @declared_type]
  name: (identifier) @local)))
(struct_declaration (parameter_list (parameter
  type: [(identifier) @declared_type
           (generic_name . (identifier) @declared_type)
           (qualified_name name: (identifier) @declared_type)
           (nullable_type [(identifier) @declared_type (generic_name . (identifier) @declared_type) (qualified_name name: (identifier) @declared_type)])
           (predefined_type) @declared_type
           (array_type) @declared_type]
  name: (identifier) @local)))
(record_declaration (parameter_list (parameter
  type: [(identifier) @declared_type
           (generic_name . (identifier) @declared_type)
           (qualified_name name: (identifier) @declared_type)
           (nullable_type [(identifier) @declared_type (generic_name . (identifier) @declared_type) (qualified_name name: (identifier) @declared_type)])
           (predefined_type) @declared_type
           (array_type) @declared_type]
  name: (identifier) @field)))

; The elements of a variable (ADR 0293): `List<Entry> items` and `Entry[] items` hold `Entry`. The
; variable of `foreach (var x in items)` and the parameter of a lambda that `items.Select(x => ..)`
; and the other methods that pass on the element type are given take that type. Only the
; well-known collection types count: another generic type (`Repository<Entry>`) is no collection. The list of collection names is the same in the four declaration patterns.
(parameter
  type: [(array_type type: (identifier) @declared_element)
         (generic_name . (identifier) @_collection (type_argument_list . (identifier) @declared_element .))]
  name: (identifier) @local
  (#match? @_collection "^(List|IList|IEnumerable|ICollection|IReadOnlyList|IReadOnlyCollection|IQueryable|HashSet|ISet|SortedSet|Queue|Stack|LinkedList|Collection|ReadOnlyCollection|ImmutableList|ImmutableArray|ImmutableHashSet)$"))
(local_declaration_statement
  (variable_declaration
    type: [(array_type type: (identifier) @declared_element)
           (generic_name . (identifier) @_collection (type_argument_list . (identifier) @declared_element .))]
    (variable_declarator name: (identifier) @local))
  (#match? @_collection "^(List|IList|IEnumerable|ICollection|IReadOnlyList|IReadOnlyCollection|IQueryable|HashSet|ISet|SortedSet|Queue|Stack|LinkedList|Collection|ReadOnlyCollection|ImmutableList|ImmutableArray|ImmutableHashSet)$"))
(field_declaration
  (variable_declaration
    type: [(array_type type: (identifier) @declared_element)
           (generic_name . (identifier) @_collection (type_argument_list . (identifier) @declared_element .))]
    (variable_declarator name: (identifier) @field))
  (#match? @_collection "^(List|IList|IEnumerable|ICollection|IReadOnlyList|IReadOnlyCollection|IQueryable|HashSet|ISet|SortedSet|Queue|Stack|LinkedList|Collection|ReadOnlyCollection|ImmutableList|ImmutableArray|ImmutableHashSet)$"))
(property_declaration
  type: [(array_type type: (identifier) @declared_element)
         (generic_name . (identifier) @_collection (type_argument_list . (identifier) @declared_element .))]
  name: (identifier) @field
  (#match? @_collection "^(List|IList|IEnumerable|ICollection|IReadOnlyList|IReadOnlyCollection|IQueryable|HashSet|ISet|SortedSet|Queue|Stack|LinkedList|Collection|ReadOnlyCollection|ImmutableList|ImmutableArray|ImmutableHashSet)$"))
(foreach_statement
  type: (implicit_type)
  left: (identifier) @local
  right: (identifier) @element_of)
(invocation_expression
  function: (member_access_expression
    expression: (identifier) @element_of
    name: (identifier) @_method)
  arguments: (argument_list
    (argument (lambda_expression parameters: (implicit_parameter) @local)))
  (#match? @_method "^(Select|SelectMany|Where|Any|All|First|FirstOrDefault|Single|SingleOrDefault|Last|LastOrDefault|Count|Sum|Min|Max|OrderBy|OrderByDescending|ThenBy|ThenByDescending|GroupBy|ToDictionary|ToLookup|TakeWhile|SkipWhile|Exists|Find|FindAll|FindIndex|FindLast|RemoveAll|ForEach|TrueForAll|Distinct|DistinctBy|MaxBy|MinBy)$"))

; Fields and properties tell the type of a receiver, but an occurrence of them is a reference.
(field_declaration
  (variable_declaration
    type: [(identifier) @declared_type
           (generic_name . (identifier) @declared_type)
           (qualified_name name: (identifier) @declared_type)
           (nullable_type [(identifier) @declared_type (generic_name . (identifier) @declared_type) (qualified_name name: (identifier) @declared_type)])
           (predefined_type) @declared_type
           (array_type) @declared_type]
    (variable_declarator name: (identifier) @field)))
(property_declaration
  type: [(identifier) @declared_type
         (generic_name . (identifier) @declared_type)
         (qualified_name name: (identifier) @declared_type)
         (nullable_type [(identifier) @declared_type (generic_name . (identifier) @declared_type) (qualified_name name: (identifier) @declared_type)])
         (predefined_type) @declared_type
         (array_type) @declared_type]
  name: (identifier) @field)
