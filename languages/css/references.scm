; `composes: base other from "./b.module.css"` reuses the classes of another CSS module (ADR 0313):
; each name before `from` is a read of the class of that name in the file that the string names.
; `composes: a b` without `from` names classes of the same file and `from global` none, so
; neither is read here.
((declaration
   (property_name) @_property
   (plain_value) @name @of_module
   (plain_value) @_from
   (string_value (string_content) @module)) @reference.read
 (#eq? @_property "composes")
 (#eq? @_from "from"))
