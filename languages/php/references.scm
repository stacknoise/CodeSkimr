; PHP occurrences -> reference kinds (blueprint 9.2, level 1: names only, the resolver decides;
; ADR 0210). Declarations are not occurrences. A base class or interface is reported as `inherit`;
; the resolver turns it into `implement` when the name resolves to an interface. `new Foo()` is
; reported as a type use of Foo. A name is written `Foo`, `\Foo` or `A\B\Foo`; the last part is the
; name (`(qualified_name (name) @name .)`). `self`, `static` and `parent` are no names of types.
; Alternatives are always written inside their parent node.

; Calls
(function_call_expression function: [(name) @name (qualified_name (name) @name .)]) @reference.call
(member_call_expression name: (name) @name) @reference.call
(nullsafe_member_call_expression name: (name) @name) @reference.call
(scoped_call_expression name: (name) @name) @reference.call

; Creation, `instanceof`, attributes and every declared type are type uses
(object_creation_expression [(name) @name (qualified_name (name) @name .)]) @reference.type_use
(binary_expression operator: "instanceof" right: [(name) @name (qualified_name (name) @name .)]) @reference.type_use
(attribute [(name) @name (qualified_name (name) @name .)]) @reference.type_use
(named_type [(name) @name (qualified_name (name) @name .)]) @reference.type_use

; The class of a static access: `Foo::bar()`, `Foo::BAR`, `Foo::$bar`, `Foo::class`
(scoped_call_expression scope: [(name) @name (qualified_name (name) @name .)]) @reference.type_use
(scoped_property_access_expression scope: [(name) @name (qualified_name (name) @name .)]) @reference.type_use
(class_constant_access_expression . [(name) @name (qualified_name (name) @name .)]) @reference.type_use

; Inheritance: `extends`, `implements`, `use Trait;`
(base_clause [(name) @name (qualified_name (name) @name .)]) @reference.inherit
(class_interface_clause [(name) @name (qualified_name (name) @name .)]) @reference.inherit
(use_declaration [(name) @name (qualified_name (name) @name .)]) @reference.inherit

; Imports: `use A\B;`, `use A\B as C;`, `use function A\f;`, `use A\{B, C};` (the alias is no name)
(namespace_use_clause . [(name) @name (qualified_name (name) @name .)]) @reference.import

; Reads and writes of properties and constants, by name
(member_access_expression name: (name) @name) @reference.read
(nullsafe_member_access_expression name: (name) @name) @reference.read
(scoped_property_access_expression name: (variable_name (name) @name)) @reference.read
(class_constant_access_expression (_) . (name) @name (#not-eq? @name "class")) @reference.read
(assignment_expression left: (member_access_expression name: (name) @name)) @reference.write
(assignment_expression left: (scoped_property_access_expression name: (variable_name (name) @name))) @reference.write
(augmented_assignment_expression left: (member_access_expression name: (name) @name)) @reference.write
(update_expression argument: (member_access_expression name: (name) @name)) @reference.write

; Files: `require 'x.php';`, `require __DIR__ . '/x.php';`
(include_expression (string (string_content) @name @module)) @reference.import
(include_once_expression (string (string_content) @name @module)) @reference.import
(require_expression (string (string_content) @name @module)) @reference.import
(require_once_expression (string (string_content) @name @module)) @reference.import
(include_expression (binary_expression right: (string (string_content) @name @module))) @reference.import
(include_once_expression (binary_expression right: (string (string_content) @name @module))) @reference.import
(require_expression (binary_expression right: (string (string_content) @name @module))) @reference.import
(require_once_expression (binary_expression right: (string (string_content) @name @module))) @reference.import
