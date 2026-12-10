; TypeScript and JavaScript metrics captures (ADR 0015, ADR 0022): comments, decision points,
; Halstead operators and operands. The file is the same for both grammars; the golden test of each
; pack runs it.
; Mapping of the counting rules to nodes:
;   if / else if            if_statement (an `else if` is an if_statement inside the else)
;   conditional expression  ternary_expression
;   loops                   for_statement, for_in_statement (also `for ... of`), while_statement,
;                           do_statement
;   case                    switch_case that has a value and a statement (a label that falls
;                           through to the next one does not count, `default` never does)
;   catch                   catch_clause
;   short circuit           `&&`, `||`, `??` and the compound `&&=`, `||=`, `??=`
; Not counted (ADR 0015): optional chaining `?.`, `try`, `finally`, `default`.
; A call counts as the operator `(` and an index expression as `[`. Identifiers count as operands
; only in value positions, never as type names.

(comment) @comment

; Decision points
(if_statement "if" @decision)
(ternary_expression "?" @decision)
(for_statement "for" @decision)
(for_in_statement "for" @decision)
(while_statement "while" @decision)
(do_statement "do" @decision)
(switch_case . "case" . (_) . (_) @decision)
(catch_clause "catch" @decision)
(binary_expression operator: ["&&" "||" "??"] @decision)
(augmented_assignment_expression operator: ["&&=" "||=" "??="] @decision)

; Operators: tokens that compute, compare, assign, access, call and control the flow
(binary_expression operator: _ @operator)
(assignment_expression "=" @operator)
(augmented_assignment_expression operator: _ @operator)
(unary_expression operator: _ @operator)
(update_expression ["++" "--"] @operator)
(member_expression "." @operator)
(member_expression (optional_chain) @operator)
(ternary_expression ["?" ":"] @operator)
(arrow_function "=>" @operator)
(call_expression arguments: (arguments "(" @operator))
(subscript_expression "[" @operator)
(new_expression "new" @operator)
(if_statement "if" @operator)
(for_statement "for" @operator)
(for_in_statement "for" @operator)
(while_statement "while" @operator)
(do_statement "do" @operator)
(switch_statement "switch" @operator)
(switch_case "case" @operator)
(return_statement "return" @operator)
(throw_statement "throw" @operator)
(try_statement "try" @operator)
(catch_clause "catch" @operator)
(break_statement "break" @operator)
(continue_statement "continue" @operator)
(await_expression "await" @operator)
(yield_expression "yield" @operator)

; Operands: literals and names in value positions
[(number) (string) (template_string) (regex) (true) (false) (null) (undefined)] @operand
(variable_declarator name: (identifier) @operand)
(call_expression function: (identifier) @operand)
(member_expression object: (identifier) @operand)
(member_expression property: (property_identifier) @operand)
; One pattern per parent: an alternation in front of the children never matches (issue #77).
(arguments (identifier) @operand)
(return_statement (identifier) @operand)
(throw_statement (identifier) @operand)
(parenthesized_expression (identifier) @operand)
(await_expression (identifier) @operand)
(yield_expression (identifier) @operand)
(template_substitution (identifier) @operand)
(array (identifier) @operand)
(expression_statement (identifier) @operand)
(unary_expression (identifier) @operand)
(update_expression (identifier) @operand)
(spread_element (identifier) @operand)
(subscript_expression (identifier) @operand)
(variable_declarator name: (_) value: (identifier) @operand)
(pair value: (identifier) @operand)
(arrow_function body: (identifier) @operand)
(binary_expression [left: (identifier) @operand right: (identifier) @operand])
(assignment_expression [left: (identifier) @operand right: (identifier) @operand])
(augmented_assignment_expression [left: (identifier) @operand right: (identifier) @operand])
(ternary_expression
  [condition: (identifier) @operand consequence: (identifier) @operand
   alternative: (identifier) @operand])

; Cognitive complexity (ADR 0048). A structure adds one and one more for every nesting level it
; stands in; `else` and a run of the same boolean operator add one at any depth. `else if` is the
; `if_statement` in an `else_clause`: only its `else` counts, and its body is no deeper than the
; first `if`. A function value that is not a declaration of its own (a callback, a returned or
; assigned function) nests what is in it but adds nothing; a `const f = () => ...` is a function of
; its own and starts at depth zero. A labelled `break` or `continue` adds one at any depth. Not
; counted: `try`, `finally`, `case` clauses (the `switch` counts once), `?.`, recursion.
(if_statement) @cognitive
(if_statement) @nesting
(else_clause (if_statement) @continuation)
(else_clause "else" @cognitive_flat)
(ternary_expression) @cognitive
(ternary_expression) @nesting
(for_statement) @cognitive
(for_statement) @nesting
(for_in_statement) @cognitive
(for_in_statement) @nesting
(while_statement) @cognitive
(while_statement) @nesting
(do_statement) @cognitive
(do_statement) @nesting
(switch_statement) @cognitive
(switch_statement) @nesting
(catch_clause) @cognitive
(catch_clause) @nesting
(break_statement label: (statement_identifier)) @cognitive_flat
(continue_statement label: (statement_identifier)) @cognitive_flat
(binary_expression operator: ["&&" "||" "??"] @cognitive_sequence)
(arguments [(arrow_function) (function_expression) (generator_function)] @nesting)
(return_statement [(arrow_function) (function_expression) (generator_function)] @nesting)
(array [(arrow_function) (function_expression) (generator_function)] @nesting)
(parenthesized_expression [(arrow_function) (function_expression) (generator_function)] @nesting)
(await_expression [(arrow_function) (function_expression) (generator_function)] @nesting)
(pair value: [(arrow_function) (function_expression) (generator_function)] @nesting)
(assignment_expression right: [(arrow_function) (function_expression) (generator_function)] @nesting)
(ternary_expression [(arrow_function) (function_expression) (generator_function)] @nesting)
(binary_expression [(arrow_function) (function_expression) (generator_function)] @nesting)

; Parameters, only those of a function of its own: a declaration, a method, and a function value in
; a `const` or in a class field. The parameters of a callback or of a function type are not the
; ones of the function around them. A list holds every child but a comment and the `this` type.
(function_declaration parameters: (formal_parameters (_) @parameter (#not-match? @parameter "^(//|/\\*|this[ :])")))
(generator_function_declaration parameters: (formal_parameters (_) @parameter (#not-match? @parameter "^(//|/\\*|this[ :])")))
(method_definition parameters: (formal_parameters (_) @parameter (#not-match? @parameter "^(//|/\\*|this[ :])")))
(variable_declarator value: (arrow_function parameters: (formal_parameters (_) @parameter (#not-match? @parameter "^(//|/\\*|this[ :])"))))
(variable_declarator value: (function_expression parameters: (formal_parameters (_) @parameter (#not-match? @parameter "^(//|/\\*|this[ :])"))))
(variable_declarator value: (generator_function parameters: (formal_parameters (_) @parameter (#not-match? @parameter "^(//|/\\*|this[ :])"))))
(variable_declarator value: (arrow_function parameter: (identifier) @parameter))
(class_body (_ value: (arrow_function parameters: (formal_parameters (_) @parameter (#not-match? @parameter "^(//|/\\*|this[ :])")))))
(class_body (_ value: (function_expression parameters: (formal_parameters (_) @parameter (#not-match? @parameter "^(//|/\\*|this[ :])")))))
(class_body (_ value: (generator_function parameters: (formal_parameters (_) @parameter (#not-match? @parameter "^(//|/\\*|this[ :])")))))
(class_body (_ value: (arrow_function parameter: (identifier) @parameter)))

; Literals the rule of no literals reports (ADR 0058, R-06): numbers, strings and template strings
; in a function, in the places where they are values. The list of parents keeps out the literals
; of types (`"a" | "b"`), property keys, module names and directives, and is the part of the
; grammar that TypeScript and JavaScript share. `true`, `false`, `null` and `undefined` are no
; literals here. Exceptions: the integers 0 and 1, and a literal that is a direct argument of a
; decorator, and the initialiser of a `const` declaration when it is a literal itself (`const MAX = 99`; the
; parts of `2 * 50` still count).
; Known gaps: the default value of a TypeScript parameter, and a literal behind `as`, `satisfies` or
; `!` are not seen in TypeScript (the grammar of JavaScript, which shares this file, lacks them;
; TSX adds the casts), nor is a literal in JSX in TypeScript.
[
  (arguments [(number) (string) (template_string)] @literal)
  (binary_expression [(number) (string) (template_string)] @literal)
  (unary_expression argument: [(number) (string) (template_string)] @literal)
  (pair value: [(number) (string) (template_string)] @literal)
  (variable_declarator value: [(number) (string) (template_string)] @literal)
  (return_statement [(number) (string) (template_string)] @literal)
  (assignment_expression right: [(number) (string) (template_string)] @literal)
  (augmented_assignment_expression right: [(number) (string) (template_string)] @literal)
  (assignment_pattern right: [(number) (string) (template_string)] @literal)
  (array [(number) (string) (template_string)] @literal)
  (ternary_expression [(number) (string) (template_string)] @literal)
  (parenthesized_expression [(number) (string) (template_string)] @literal)
  (await_expression [(number) (string) (template_string)] @literal)
  (arrow_function body: [(number) (string) (template_string)] @literal)
  (subscript_expression index: [(number) (string) (template_string)] @literal)
  (template_substitution [(number) (string) (template_string)] @literal)
  (spread_element [(number) (string) (template_string)] @literal)
  (yield_expression [(number) (string) (template_string)] @literal)
  (throw_statement [(number) (string) (template_string)] @literal)
  (switch_case value: [(number) (string) (template_string)] @literal)
  (member_expression object: [(number) (string) (template_string)] @literal)
  (object_assignment_pattern right: [(number) (string) (template_string)] @literal)
  (computed_property_name [(number) (string) (template_string)] @literal)
  (for_in_statement right: [(number) (string) (template_string)] @literal)
  (call_expression arguments: (template_string) @literal)]
((number) @literal_exempt (#any-of? @literal_exempt "0" "1"))
(decorator (call_expression arguments: (arguments (_) @literal_exempt)))
(lexical_declaration "const" (variable_declarator value: (_) @literal_exempt))

; Exceptions of the rule of no literals for texts that only describe (ADR 0135): the empty string,
; a string given straight to the error that is thrown (`throw new Error("...")`), to the parent
; constructor (`super("...")`) or to a console call (`console.warn("...")`). A string that is
; computed, compared or returned still counts.
((string) @literal_exempt (#any-of? @literal_exempt "\"\"" "''"))
((template_string) @literal_exempt (#eq? @literal_exempt "``"))
; A template whose fixed parts hold no letter (`${a}${b}`, `${a} ${b}`, `${x}%`, `${a}-${b}`) holds
; no text: it only joins the values (ADR 0135, addendum 2026-12-04).
((template_string) @literal_exempt (#match? @literal_exempt "^`(\\$\\{[^}`]*\\}|[^`$\\\\\\p{L}])*`$"))
; A string key of an object literal names the property; the value is what counts (ADR 0149).
(object (pair key: (string) @literal_exempt))
; The first string argument of a call is no literal when the project lists the call in
; `conventions.exempt_calls` (ADR 0149); the callee is the last name of the call.
(call_expression
  function: [(identifier) @literal_callee (member_expression property: (property_identifier) @literal_callee)]
  arguments: (arguments . [(string) (template_string)] @literal_first_arg))
; A tagged `html` or `svg` template is exempt when it holds only markup and no text of its own (ADR 0149):
; tags with names and with the attributes class, id, role, aria-*, data-*, viewBox and d (numbers
; other than 0 and 1 in a value still count), substitutions, and text without a letter (of any script) or a
; digit other than 0 (punctuation, symbols, spaces). A template with a sentence, a title or a
; size stays a literal.
(call_expression
  function: (identifier) @_tag
  arguments: (template_string) @literal_exempt
  (#any-of? @_tag "html" "svg")
  (#match? @literal_exempt "^`(?:</?[A-Za-z][A-Za-z0-9-]*(?:\\s+(?:[@.?]?[A-Za-z][A-Za-z0-9:_-]*(?:=\\$\\{[^}`]*\\})?|(?:class|id|role|aria-[a-z]+|data-[a-z-]+|viewBox|d)=\"(?:[^\"0-9$]|\\$\\{[^}`]*\\}|[01][^\"0-9$])*[01]?\"))*\\s*/?>|\\$\\{[^}`]*\\}|[^<>`$\\p{L}1-9])*`$"))
; The text a `typeof` is compared with names a type (ADR 0149).
(binary_expression
  left: (unary_expression operator: "typeof")
  operator: ["===" "!==" "==" "!="]
  right: (string) @literal_exempt)
(binary_expression
  left: (string) @literal_exempt
  operator: ["===" "!==" "==" "!="]
  right: (unary_expression operator: "typeof"))
(throw_statement (new_expression arguments: (arguments [(string) (template_string)] @literal_exempt)))
(call_expression function: (super) arguments: (arguments [(string) (template_string)] @literal_exempt))
(call_expression
  function: (member_expression object: (identifier) @_console property: (property_identifier) @_log)
  arguments: (arguments . [(string) (template_string)] @literal_exempt)
  (#eq? @_console "console") (#any-of? @_log "debug" "info" "log" "warn" "error" "trace"))

; Plain statements of a constructor (ADR 0135): a body that holds nothing else only hands its
; parameters on, so a list of them is dependency injection and the constructors of several classes
; look alike. Plain are `this.x = y` (also `= a.b` and a fixed start value: a literal or an empty array or object) and the call of the parent constructor; a body
; without statements (parameter properties) has none to name.
(method_definition name: (property_identifier) @_ctor body: (statement_block (_) @step)
  (#eq? @_ctor "constructor") (#not-match? @step "^(//|/\\*)"))
(method_definition name: (property_identifier) @_ctor
  body: (statement_block (expression_statement
    (assignment_expression left: (member_expression object: (this)) right: [(identifier) (member_expression)
            (number) (string) (true) (false) (null) (array "[" . "]") (object "{" . "}")
            (binary_expression left: (identifier) operator: ["??" "||"] right: (new_expression))])) @step_plain)
  (#eq? @_ctor "constructor"))
(method_definition name: (property_identifier) @_ctor
  body: (statement_block (expression_statement (call_expression function: (super))) @step_plain)
  (#eq? @_ctor "constructor"))

; Plain mappings (ADR 0160): a function, arrow function or method whose body is one object literal
; (`return { ... }` or `=> ({ ... })`), every member of which only copies a name, a field chain (up to
; three deep), a fixed value, a spread of such a name, or the result of a method call on a name with
; names as arguments (`row.get(0)`). It builds a value and decides nothing. Every statement of the body
; is a step, and so is every member of the object; the plain ones are marked. A statement before the
; `return`, a call outside the object or a member that works is not plain. The checks leave a plain
; mapping out of `CHK-102` (never out of the other rules). Constructors have their own rule above.
([(function_declaration body: (statement_block (_) @step)) (function_expression body: (statement_block (_) @step)) (arrow_function body: (statement_block (_) @step))] (#not-match? @step "^(//|/\\*)"))
(method_definition name: (_) @_n body: (statement_block (_) @step) (#not-eq? @_n "constructor") (#not-match? @step "^(//|/\\*)"))
([(function_declaration body: (statement_block (return_statement (object)) @step_plain)) (function_expression body: (statement_block (return_statement (object)) @step_plain)) (arrow_function body: (statement_block (return_statement (object)) @step_plain))])
(method_definition name: (_) @_n body: (statement_block (return_statement (object)) @step_plain) (#not-eq? @_n "constructor"))
(arrow_function body: (parenthesized_expression (object) @step @step_plain))
([(function_declaration body: (statement_block (return_statement (object (_) @step)))) (function_expression body: (statement_block (return_statement (object (_) @step)))) (arrow_function body: (statement_block (return_statement (object (_) @step))))] (#not-match? @step "^(//|/\\*)"))
((arrow_function body: (parenthesized_expression (object (_) @step))) (#not-match? @step "^(//|/\\*)"))
((method_definition name: (_) @_n body: (statement_block (return_statement (object (_) @step)))) (#not-match? @step "^(//|/\\*)") (#not-eq? @_n "constructor"))
([(function_declaration body: (statement_block (return_statement (object (shorthand_property_identifier) @step @step_plain)))) (function_expression body: (statement_block (return_statement (object (shorthand_property_identifier) @step @step_plain)))) (arrow_function body: (statement_block (return_statement (object (shorthand_property_identifier) @step @step_plain))))])
((arrow_function body: (parenthesized_expression (object (shorthand_property_identifier) @step @step_plain))))
((method_definition name: (_) @_n body: (statement_block (return_statement (object (shorthand_property_identifier) @step @step_plain)))) (#not-eq? @_n "constructor"))
([(function_declaration body: (statement_block (return_statement (object (pair value: [(identifier) (this) (number) (string) (true) (false) (null) (undefined) (member_expression object: [(identifier) (this) (member_expression object: [(identifier) (this) (member_expression object: [(identifier) (this)])])])]) @step_plain)))) (function_expression body: (statement_block (return_statement (object (pair value: [(identifier) (this) (number) (string) (true) (false) (null) (undefined) (member_expression object: [(identifier) (this) (member_expression object: [(identifier) (this) (member_expression object: [(identifier) (this)])])])]) @step_plain)))) (arrow_function body: (statement_block (return_statement (object (pair value: [(identifier) (this) (number) (string) (true) (false) (null) (undefined) (member_expression object: [(identifier) (this) (member_expression object: [(identifier) (this) (member_expression object: [(identifier) (this)])])])]) @step_plain))))])
((arrow_function body: (parenthesized_expression (object (pair value: [(identifier) (this) (number) (string) (true) (false) (null) (undefined) (member_expression object: [(identifier) (this) (member_expression object: [(identifier) (this) (member_expression object: [(identifier) (this)])])])]) @step_plain))))
((method_definition name: (_) @_n body: (statement_block (return_statement (object (pair value: [(identifier) (this) (number) (string) (true) (false) (null) (undefined) (member_expression object: [(identifier) (this) (member_expression object: [(identifier) (this) (member_expression object: [(identifier) (this)])])])]) @step_plain)))) (#not-eq? @_n "constructor"))
([(function_declaration body: (statement_block (return_statement (object (pair value: (call_expression function: (member_expression object: [(identifier) (this) (member_expression object: [(identifier) (this) (member_expression object: [(identifier) (this)])])]) arguments: (arguments) @_args)) @step_plain)))) (function_expression body: (statement_block (return_statement (object (pair value: (call_expression function: (member_expression object: [(identifier) (this) (member_expression object: [(identifier) (this) (member_expression object: [(identifier) (this)])])]) arguments: (arguments) @_args)) @step_plain)))) (arrow_function body: (statement_block (return_statement (object (pair value: (call_expression function: (member_expression object: [(identifier) (this) (member_expression object: [(identifier) (this) (member_expression object: [(identifier) (this)])])]) arguments: (arguments) @_args)) @step_plain))))] (#match? @_args "^\\([\\w.,\\s]*\\)$"))
((arrow_function body: (parenthesized_expression (object (pair value: (call_expression function: (member_expression object: [(identifier) (this) (member_expression object: [(identifier) (this) (member_expression object: [(identifier) (this)])])]) arguments: (arguments) @_args)) @step_plain))) (#match? @_args "^\\([\\w.,\\s]*\\)$"))
((method_definition name: (_) @_n body: (statement_block (return_statement (object (pair value: (call_expression function: (member_expression object: [(identifier) (this) (member_expression object: [(identifier) (this) (member_expression object: [(identifier) (this)])])]) arguments: (arguments) @_args)) @step_plain)))) (#match? @_args "^\\([\\w.,\\s]*\\)$") (#not-eq? @_n "constructor"))
([(function_declaration body: (statement_block (return_statement (object (spread_element [(identifier) (this) (number) (string) (true) (false) (null) (undefined) (member_expression object: [(identifier) (this) (member_expression object: [(identifier) (this) (member_expression object: [(identifier) (this)])])])]) @step_plain)))) (function_expression body: (statement_block (return_statement (object (spread_element [(identifier) (this) (number) (string) (true) (false) (null) (undefined) (member_expression object: [(identifier) (this) (member_expression object: [(identifier) (this) (member_expression object: [(identifier) (this)])])])]) @step_plain)))) (arrow_function body: (statement_block (return_statement (object (spread_element [(identifier) (this) (number) (string) (true) (false) (null) (undefined) (member_expression object: [(identifier) (this) (member_expression object: [(identifier) (this) (member_expression object: [(identifier) (this)])])])]) @step_plain))))])
((arrow_function body: (parenthesized_expression (object (spread_element [(identifier) (this) (number) (string) (true) (false) (null) (undefined) (member_expression object: [(identifier) (this) (member_expression object: [(identifier) (this) (member_expression object: [(identifier) (this)])])])]) @step_plain))))
((method_definition name: (_) @_n body: (statement_block (return_statement (object (spread_element [(identifier) (this) (number) (string) (true) (false) (null) (undefined) (member_expression object: [(identifier) (this) (member_expression object: [(identifier) (this) (member_expression object: [(identifier) (this)])])])]) @step_plain)))) (#not-eq? @_n "constructor"))
