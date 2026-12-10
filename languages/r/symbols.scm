; R declarations -> symbol kinds (basic tier, ADR 0209). A function is a value that a name is
; assigned to; `->` and `assign("f", ...)` are not read.
(binary_operator lhs: (identifier) @name operator: ["<-" "=" "<<-"] rhs: (function_definition)) @symbol.function

; Classes: R6, reference classes and S4, with and without an assignment.
(binary_operator lhs: (identifier) @name operator: ["<-" "=" "<<-"]
  rhs: (call function: (identifier) @_maker (#any-of? @_maker "R6Class" "setRefClass" "setClass"))) @symbol.class
(program (call function: (identifier) @_maker (#any-of? @_maker "setRefClass" "setClass")
  arguments: (arguments . (argument value: (string (string_content) @name)))) @symbol.class)

; Methods of R6 and reference classes: the functions in the lists `public`, `private`, `active`, `methods`.
(call function: (identifier) @_maker (#any-of? @_maker "R6Class" "setRefClass")
  arguments: (arguments (argument name: (identifier) @_list (#any-of? @_list "public" "private" "active" "methods")
    value: (call function: (identifier) @_fn (#eq? @_fn "list")
      arguments: (arguments (argument name: (identifier) @name value: (function_definition)) @symbol.method)))))

; S4 generics and methods; a method belongs to the class it names if the file declares it.
(program (call function: (identifier) @_set (#eq? @_set "setGeneric")
  arguments: (arguments . (argument value: (string (string_content) @name)))) @symbol.function)
(program (call function: (identifier) @_set (#eq? @_set "setMethod")
  arguments: (arguments . (argument value: (string (string_content) @name))
    . (comma) . (argument value: (string (string_content) @owner)))) @symbol.method)
