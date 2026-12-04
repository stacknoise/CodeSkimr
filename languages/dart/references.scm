; Dart occurrences (basic tier: calls and object creation, by name only).
(call_expression function: (identifier) @name) @reference.call
(call_expression function: [(member_expression property: (identifier) @name)
                            (null_aware_member_expression property: (identifier) @name)]) @reference.call
(new_expression type: (type (type_identifier) @name)) @reference.call
(const_object_expression type: (type (type_identifier) @name)) @reference.call
