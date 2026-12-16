; ABAP occurrences (basic tier, ADR 0113; receivers and declared types, ADR 0178).
; `PERFORM form`
(statement . (identifier) @_keyword . (identifier) @name
  (#match? @_keyword "^(?i)perform$")) @reference.call

; `CALL METHOD cls=>method` and `CALL METHOD obj->method`
(statement . (identifier) @_call . (identifier) @_method (operator) . (identifier) @name
  (#match? @_call "^(?i)call$")
  (#match? @_method "^(?i)method$")) @reference.call

; `name( ... )`, `cls=>name( ... )` and `obj->name( ... )`: an identifier right before a bracket
(_ (identifier) @name . (parenthesized_group)
  (#not-match? @name "^(?i)(data|final|field-symbol|new|cond|switch|conv|ref|value|reduce|filter|exact|corresponding|boolc|xsdbool|lines|line_exists|line_index|cast|let|for|abs|strlen|to_upper|to_lower)$")) @reference.call

; `cls=>name` and `zif=>name` without a bracket: a static attribute or a constant (a read; with a
; bracket the name is a call, see above).
(_ (identifier) . (operator) @_static . (identifier) @name
  (#match? @_static "^(=>|->)$")) @reference.read

; `CALL FUNCTION 'NAME'`: the function module of that name (the name is the text in the quotes).
(statement . (identifier) @_call . (identifier) @_function . (string) @name
  (#match? @_call "^(?i)call$")
  (#match? @_function "^(?i)function$")) @reference.call

; An implementation overrides the method of a base class or interface that has its name: `METHOD
; zif_x~name` names the interface, `METHOD name` is a redefinition if a base class has the method (a
; method that overrides nothing finds no target and gives no reference).
(method_implementation "~" . (identifier) @name) @reference.override
; The interface in `METHOD zif_x~name` is used by the class.
(method_implementation name: (identifier) @name . "~") @reference.type_use
(method_implementation name: (identifier) @name . "." ) @reference.override

; Types: the class or interface a declaration or statement names (`TYPE name`, `TYPE REF TO name`,
; `TYPE TABLE OF name`, `NEW name( )`, `CAST name( )`, `CREATE OBJECT o TYPE name`, `RAISE EXCEPTION
; TYPE name`, `RAISING name`, `CATCH name`, `FRIENDS name`). A name that is no project type (`i`,
; `string`, a data element) resolves to nothing and is dropped. `BEGIN OF s` is no type use: only a
; name that is a type of the project can resolve here.
(_ (identifier) @_keyword . (identifier) @name
  (#match? @_keyword "^(?i)(type|to|of|new|cast|catch|raising|friends)$")
  (#not-match? @name "^(?i)(ref|standard|sorted|hashed|any|any table|index|table|range|line|data|object|simple|clike|csequence|numeric|string|xstring|i|int8|int4|f|p|c|n|d|t|x|decfloat16|decfloat34|abap_bool|abap_boolean|abap_true|abap_false|sy|lines|length)$")) @reference.type_use

; The constructor that a creation calls (ADR 0206): `NEW zcl_x( )` and `CREATE OBJECT o TYPE zcl_x`
; call the method `constructor` of the class, although the code does not write its name. The
; occurrence stands on the keyword, so that the receiver (the class) is not shared with the type use
; of the class name.
(_ (identifier) @name @implied . (identifier) @receiver.type . (parenthesized_group)
  (#match? @name "^(?i)new$")) @reference.call
(statement . (identifier) @name @implied . (identifier) @_object . (identifier) . (identifier) @_type . (identifier) @receiver.type
  (#match? @name "^(?i)create$")
  (#match? @_object "^(?i)object$")
  (#match? @_type "^(?i)type$")) @reference.call

; Events and handlers (ADR 0206). `RAISE EVENT name` raises an event of the own class, `METHODS m FOR
; EVENT name OF cls` handles the event of another class, and `SET HANDLER obj->m` and
; `SET HANDLER cls=>m` register the method `m`; the method is called by the event, so it is a call.
(statement . (identifier) @_raise @receiver.own . (identifier) @_event . (identifier) @name
  (#match? @_raise "^(?i)raise$")
  (#match? @_event "^(?i)event$")) @reference.call
(method_entry (identifier) @_for . (identifier) @_event . (identifier) @name . (identifier) @_of . (identifier) @receiver.type
  (#match? @_for "^(?i)for$")
  (#match? @_event "^(?i)event$")
  (#match? @_of "^(?i)of$")) @reference.read
(statement . (identifier) @_set . (identifier) @_handler . (identifier) @receiver . (operator) @_op . (identifier) @name
  (#match? @_set "^(?i)set$")
  (#match? @_handler "^(?i)handler$")
  (#match? @_op "^(=>|->)$")) @reference.call

; Programs and includes (ADR 0206): `SUBMIT zprog` runs the program, `INCLUDE zinc` pulls in the
; include of that name, both called by the name of the file. `INCLUDE TYPE x` and `INCLUDE
; STRUCTURE x` are no includes of code. A transaction code (`CALL TRANSACTION 'ZT'`) names no file.
(statement . (identifier) @_keyword . (identifier) @name
  (#match? @_keyword "^(?i)(submit|include)$")
  (#not-match? @name "^(?i)(type|structure|via|and|to|with|using|exporting|sap-spool)$")) @reference.call

; The base class and the interfaces of a class: `INHERITING FROM name`, `INTERFACES name`. An
; interface target is reported as `implement` (ADR 0013, `reported`).
(class_definition (identifier) @_inheriting . (identifier) @_from . (identifier) @name
  (#match? @_inheriting "^(?i)inheriting$")
  (#match? @_from "^(?i)from$")) @reference.inherit
(_ . (identifier) @_keyword . (identifier) @name
  (#match? @_keyword "^(?i)interfaces$")) @reference.inherit

; The class or interface in front of `=>` or `~`: `zcl_x=>run( )`, `zif_x~method`, `zcl_x=>c_const`.
(_ (identifier) @name . (operator) @_qualifier
  (#match? @_qualifier "^(=>|~)$")) @reference.type_use

; ---------------------------------------------------------------------------------------------
; Receivers: what the syntax says about the thing in front of `->`, `=>` and `~` (blueprint 9.2).
; These patterns add facts to the calls above, they create no occurrence. A receiver that is
; written as a structure component (`ls-ref->m( )`) or as a call result is read as it stands.
(_ [(identifier) (field_symbol)] @receiver . (operator) @_arrow . (identifier) @name . (parenthesized_group)
  (#eq? @_arrow "->")
  (#not-match? @receiver "^(?i)(me|super)$"))
(_ (identifier) @receiver.own . (operator) @_arrow . (identifier) @name . (parenthesized_group)
  (#eq? @_arrow "->")
  (#match? @receiver.own "^(?i)me$"))
(_ (identifier) @receiver.base . (operator) @_arrow . (identifier) @name . (parenthesized_group)
  (#eq? @_arrow "->")
  (#match? @receiver.base "^(?i)super$"))
(_ (parenthesized_group) @receiver.other . (operator) @_arrow . (identifier) @name . (parenthesized_group)
  (#eq? @_arrow "->"))
(_ (identifier) @receiver . (operator) @_static . (identifier) @name
  (#eq? @_static "=>"))
; `zif_x~method( )` and `obj->zif_x~method( )`: the interface in front of `~` is the receiver of the
; method, and the object in front of the interface is not.
(_ (identifier) @receiver . (operator) @_tilde . (identifier) @name . (parenthesized_group)
  (#eq? @_tilde "~"))
; A call on the result of a call (`zcl_y=>get( )->m( )`, `get( )->m( )`): the result type of the
; callable `get` tells the type of the receiver (ADR 0206, ADR 0231).
(_ (identifier) @receiver.call . (parenthesized_group) . (operator) @_arrow . (identifier) @name . (parenthesized_group)
  (#eq? @_arrow "->"))
; `CALL METHOD obj->name`, `CALL METHOD cls=>name`
(statement . (identifier) @_call . (identifier) @_method . (identifier) @receiver . (operator) @_op . (identifier) @name
  (#match? @_call "^(?i)call$")
  (#match? @_method "^(?i)method$")
  (#match? @_op "^(=>|->)$"))

; ---------------------------------------------------------------------------------------------
; Scopes: a method, a form, a function and the whole file. The grammar is flat, so a data
; declaration in a method is a direct child of it, and the attributes and parameters that the
; definition of a class declares are visible in the whole file (the implementation is another node).
[(source_file) (method_implementation) (form_definition) (function_definition) (module_definition)] @scope

; Declared names. Every declared name is a `@field`: a data object never hides a symbol of the
; project, and the type it names tells the type of a receiver (`DATA lo TYPE REF TO zcl_c`).
(data_declaration ["data" "class-data" "statics" "field-symbols"]
  (declaration_entry . [(identifier) (field_symbol)] @field))
(data_declaration ["data" "class-data" "statics" "field-symbols"]
  (declaration_entry . [(identifier) (field_symbol)] @field . (identifier) @_type . (identifier) @_ref . (identifier) @_to . (identifier) @declared_type
    (#match? @_type "^(?i)type$")
    (#match? @_ref "^(?i)ref$")
    (#match? @_to "^(?i)to$")))
; Parameters of a method and of a form: `io TYPE REF TO zif_y`, `VALUE(ro) TYPE REF TO zcl_c`.
(method_entry [(identifier) (text_symbol_key)] @field . (identifier) @_type
  (#match? @_type "^(?i)type$"))
(method_entry [(identifier) (text_symbol_key)] @field . (identifier) @_type . (identifier) @_ref . (identifier) @_to . (identifier) @declared_type
  (#match? @_type "^(?i)type$")
  (#match? @_ref "^(?i)ref$")
  (#match? @_to "^(?i)to$"))
(method_entry (parenthesized_group (identifier) @field) . (identifier) @_type
  (#match? @_type "^(?i)type$"))
(method_entry (parenthesized_group (identifier) @field) . (identifier) @_type . (identifier) @_ref . (identifier) @_to . (identifier) @declared_type
  (#match? @_type "^(?i)type$")
  (#match? @_ref "^(?i)ref$")
  (#match? @_to "^(?i)to$"))
(form_definition (identifier) @field . (identifier) @_type . (identifier) @_ref . (identifier) @_to . (identifier) @declared_type
  (#match? @_type "^(?i)type$")
  (#match? @_ref "^(?i)ref$")
  (#match? @_to "^(?i)to$"))
; Inline declarations: `DATA(lo) = NEW zcl_c( )` and `LOOP AT t INTO DATA(ls)`.
(inline_data_statement "(" . (identifier) @field)
(inline_data_statement "(" . (identifier) @field ")" . (operator) @_assign . (identifier) @_new . (identifier) @declared_type
  (#eq? @_assign "=")
  (#match? @_new "^(?i)(new|cast)$"))
; A variable that holds a call result (`DATA(lo) = zcl_y=>get( )`, `DATA(lo) = get( )`,
; `DATA(lo) = lo_a->get( )`): the result type of the callable gives its type (ADR 0206, ADR 0231).
(inline_data_statement "(" . (identifier) @field ")" . (operator) @_assign . (identifier) @declared_call . (parenthesized_group) .
  (#eq? @_assign "="))
(inline_data_statement "(" . (identifier) @field ")" . (operator) @_assign . (identifier) . (operator) @_access . (identifier) @declared_call . (parenthesized_group) .
  (#eq? @_assign "=")
  (#match? @_access "^(=>|->)$"))
(statement (identifier) @_data . (text_symbol_key) @field
  (#match? @_data "^(?i)(data|final)$"))

; A bare name that the same file declares as a constant (`file_bound_kinds` in `language.toml`,
; ADR 0129): `gc_max` inside the class, and `c_style-width` for a component of a structure. The
; adapter keeps the occurrence only if the name is a symbol of the file.
; Not after `OF`: `BEGIN OF s`, `END OF s` and `TYPE TABLE OF t` name no read.
((_) @_before . (identifier) @name @reference.read @file_bound
  (#not-match? @_before "^(?i)of$"))
(_ . (identifier) @name @reference.read @file_bound)
