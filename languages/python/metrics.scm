; Python metrics captures (ADR 0015, ADR 0023): comments, decision points, Halstead operators
; and operands.
; Mapping of the counting rules to nodes (golden test: crates/adapters/parsing/tests/python_metrics.rs):
;   if / elif               if_statement, elif_clause
;   conditional expression  conditional_expression (`a if c else b`)
;   loops                   for_statement, while_statement; a comprehension counts per `for` clause
;                           and per `if` clause (not the guard of a `case`)
;   case                    case_clause, but not the wildcard `case _` (its guard adds nothing)
;   except                  except_clause (`try`, `else`, `finally` do not)
;   short circuit           `and`, `or`
; Not counted (ADR 0015): `else` of if / for / while / try, `assert`, `with`, `not`, the
; walrus operator, `match` itself, a `lambda`. Decorators and default values count for the
; enclosing callable of the `def` line like every expression.

(comment) @comment

; Decision points
(if_statement "if" @decision)
(elif_clause "elif" @decision)
(conditional_expression "if" @decision)
(for_statement "for" @decision)
(while_statement "while" @decision)
(for_in_clause "for" @decision)
[
  (list_comprehension (if_clause "if" @decision))
  (set_comprehension (if_clause "if" @decision))
  (dictionary_comprehension (if_clause "if" @decision))
  (generator_expression (if_clause "if" @decision))]
(case_clause . "case" . (case_pattern) @decision (#not-eq? @decision "_"))
(except_clause "except" @decision)
(boolean_operator operator: ["and" "or"] @decision)

; Operators: tokens that compute, compare, assign, access, call and control the flow. A call
; counts as the operator `(` and a subscript as `[`.
(binary_operator operator: _ @operator)
(boolean_operator operator: _ @operator)
(comparison_operator operators: _ @operator)
(not_operator "not" @operator)
(unary_operator operator: _ @operator)
(assignment "=" @operator)
(augmented_assignment operator: _ @operator)
(named_expression ":=" @operator)
(attribute "." @operator)
(call arguments: (argument_list "(" @operator))
(subscript "[" @operator)
(conditional_expression ["if" "else"] @operator)
(lambda "lambda" @operator)
(if_statement "if" @operator)
(elif_clause "elif" @operator)
(for_statement "for" @operator)
(while_statement "while" @operator)
(for_in_clause "for" @operator)
[
  (list_comprehension (if_clause "if" @operator))
  (set_comprehension (if_clause "if" @operator))
  (dictionary_comprehension (if_clause "if" @operator))
  (generator_expression (if_clause "if" @operator))]
(match_statement "match" @operator)
(case_clause "case" @operator)
(return_statement "return" @operator)
(raise_statement "raise" @operator)
(try_statement "try" @operator)
(except_clause "except" @operator)
(break_statement) @operator
(continue_statement) @operator
(await "await" @operator)
(yield "yield" @operator)
(with_statement "with" @operator)
(assert_statement "assert" @operator)

; Operands: literals and names in value positions
[(integer) (float) (string) (concatenated_string) (true) (false) (none)] @operand
(assignment left: (identifier) @operand)
(assignment right: (identifier) @operand)
(augmented_assignment left: (identifier) @operand)
(call function: (identifier) @operand)
(attribute object: (identifier) @operand)
(attribute attribute: (identifier) @operand)
[(argument_list (identifier) @operand)
 (return_statement (identifier) @operand)
 (parenthesized_expression (identifier) @operand)
 (await (identifier) @operand)
 (raise_statement (identifier) @operand)
 (expression_statement (identifier) @operand)
 (subscript (identifier) @operand)
 (list (identifier) @operand)
 (tuple (identifier) @operand)
 (set (identifier) @operand)
 (pair (identifier) @operand)]
(binary_operator [left: (identifier) @operand right: (identifier) @operand])
(boolean_operator [left: (identifier) @operand right: (identifier) @operand])
(comparison_operator (identifier) @operand)
(not_operator argument: (identifier) @operand)
(unary_operator argument: (identifier) @operand)
(conditional_expression (identifier) @operand)
(subscript [value: (identifier) @operand subscript: (identifier) @operand])
(if_statement condition: (identifier) @operand)
(elif_clause condition: (identifier) @operand)
(while_statement condition: (identifier) @operand)
(for_statement [left: (identifier) @operand right: (identifier) @operand])
(for_in_clause [left: (identifier) @operand right: (identifier) @operand])
[
  (list_comprehension (if_clause (identifier) @operand))
  (set_comprehension (if_clause (identifier) @operand))
  (dictionary_comprehension (if_clause (identifier) @operand))
  (generator_expression (if_clause (identifier) @operand))]
(lambda body: (identifier) @operand)
(keyword_argument value: (identifier) @operand)

; Cognitive complexity (ADR 0048). A structure adds one and one more for every nesting level it
; stands in; `elif`, `else` of an `if` and a run of the same boolean operator add one at any depth.
; A lambda nests what is in it but adds nothing. Not counted: `with`, `assert`, comprehensions,
; `case` clauses (the `match` counts once), recursion, and the `else` of `for`, `while` and `try`,
; which is a rare construct and is left out on purpose.
(if_statement) @cognitive
(if_statement) @nesting
(elif_clause) @cognitive_flat
(if_statement alternative: (else_clause) @cognitive_flat)
(conditional_expression) @cognitive
(conditional_expression) @nesting
(for_statement) @cognitive
(for_statement) @nesting
(while_statement) @cognitive
(while_statement) @nesting
(except_clause) @cognitive
(except_clause) @nesting
(match_statement) @cognitive
(match_statement) @nesting
(lambda) @nesting
(boolean_operator operator: ["and" "or"] @cognitive_sequence)

; Parameters of a function, without `self` and `cls`
(function_definition parameters: (parameters (identifier) @parameter (#not-any-of? @parameter "self" "cls")))
(function_definition parameters: (parameters [(typed_parameter) (default_parameter) (typed_default_parameter) (list_splat_pattern) (dictionary_splat_pattern)] @parameter))

; Literals the rule of no literals reports (ADR 0058, R-06): numbers and strings in a function.
; Exceptions: the integers 0 and 1, a string that is a statement of its own (a docstring; any such
; statement has no effect, so it is no value to keep elsewhere) and a string inside a type
; annotation. The floats 0.0 and 1.0 and the parts of a concatenation (`"a" "b"` counts two)
; are literals. `True`, `False` and `None` are no literals here.
[(integer) (float) (string)] @literal
((integer) @literal_exempt (#any-of? @literal_exempt "0" "1"))
(expression_statement (string) @literal_exempt)
(type (string) @literal_exempt)

; Exceptions of the rule of no literals for texts that only describe (ADR 0135): the empty string,
; a string given straight to the exception that is raised (`raise ValueError("...")`), to the
; parent constructor (`super().__init__("...")`) or to a logging or warning call (`log.info("...")`).
; A string that is computed, compared or returned still counts. The floats 0.0 and 1.0 are
; exceptions like the integers 0 and 1.
((float) @literal_exempt (#any-of? @literal_exempt "0.0" "1.0"))
((string) @literal_exempt (#any-of? @literal_exempt "\"\"" "''"))
; An f-string whose fixed parts hold no letter (f"{a}{b}", f"{a} {b}", f"{x}%") holds no text: it
; only joins the values (ADR 0135, addendum 2026-12-04).
((string) @literal_exempt (#match? @literal_exempt "^([rR]?[fF]|[fF][rR])(\"|')(\\{[^{}\"']*\\}|[^{}\"'\\\\\\p{L}])*(\"|')$"))
; A string key of a dict literal names the entry; the value is what counts (ADR 0149).
(dictionary (pair key: (string) @literal_exempt))
; The first string argument of a call is no literal when the project lists the call in
; `conventions.exempt_calls` (ADR 0149); the callee is the last name of the call.
(call
  function: [(identifier) @literal_callee (attribute attribute: (identifier) @literal_callee)]
  arguments: (argument_list . (string) @literal_first_arg))
; The type name given to `cast` is a type, not a value (ADR 0149).
(call
  function: [(identifier) @_cast (attribute attribute: (identifier) @_cast)]
  arguments: (argument_list . (string) @literal_exempt)
  (#eq? @_cast "cast"))
(raise_statement (call arguments: (argument_list (string) @literal_exempt)))
(call
  function: (attribute object: (call function: (identifier) @_super) attribute: (identifier) @_init)
  arguments: (argument_list (string) @literal_exempt)
  (#eq? @_super "super") (#eq? @_init "__init__"))
(call
  function: (attribute attribute: (identifier) @_log)
  arguments: (argument_list . (string) @literal_exempt)
  (#any-of? @_log "debug" "info" "warning" "warn" "error" "exception" "critical" "log"))

; Plain statements of a constructor (ADR 0135): a body that holds nothing else only hands its
; parameters on, so a long list of them is dependency injection and the constructors of several
; classes look alike. Plain are `self.x = y` (also `= a.b`, `= y or Default()` and a fixed start value: a literal or an empty list, dict or tuple), a docstring, `pass`, and the call of the
; parent constructor.
(function_definition name: (identifier) @_ctor body: (block (_) @step)
  (#eq? @_ctor "__init__") (#not-match? @step "^#"))
(function_definition name: (identifier) @_ctor
  body: (block (expression_statement
    (assignment left: (attribute object: (identifier) @_self)
      right: [(identifier) (attribute)
              (integer) (float) (string) (true) (false) (none)
              (list "[" . "]") (dictionary "{" . "}") (tuple "(" . ")")
              (boolean_operator left: (identifier) operator: "or" right: (call))])) @step_plain)
  (#eq? @_ctor "__init__") (#eq? @_self "self"))
(function_definition name: (identifier) @_ctor
  body: (block (expression_statement (string)) @step_plain)
  (#eq? @_ctor "__init__"))
(function_definition name: (identifier) @_ctor body: (block (pass_statement) @step_plain)
  (#eq? @_ctor "__init__"))
(function_definition name: (identifier) @_ctor
  body: (block (expression_statement
    (call function: (attribute object: (call function: (identifier) @_super) attribute: (identifier) @_init))) @step_plain)
  (#eq? @_ctor "__init__") (#eq? @_super "super") (#eq? @_init "__init__"))

; Plain mappings (ADR 0160): a function whose body is one returned call or dictionary, every member of which only copies a
; name, a field chain, a fixed value or the result of a method call on a name with names as arguments
; (`row[0]`, `owner.name`, `row.get(a, b)`). It builds a value and decides nothing. Every statement of the body is a step, and so is
; every member; the plain ones are marked. A statement before the `return`, a call outside the value or a
; member that works is not plain. The checks leave a plain mapping out of `CHK-102` (never out of the
; other rules).
(function_definition name: (identifier) @_n body: (block (_) @step) (#not-eq? @_n "__init__") (#not-match? @step "^#"))
(function_definition name: (identifier) @_n body: (block (return_statement [(call) (dictionary)] @step_plain)) (#not-eq? @_n "__init__"))
(function_definition name: (identifier) @_n body: (block (return_statement (call function: [(identifier) (attribute)] arguments: (argument_list (_) @step)))) (#not-eq? @_n "__init__") (#not-match? @step "^#"))
(function_definition name: (identifier) @_n body: (block (return_statement (dictionary (_) @step))) (#not-eq? @_n "__init__") (#not-match? @step "^#"))
(function_definition name: (identifier) @_n body: (block (return_statement (call function: [(identifier) (attribute)] arguments: (argument_list (keyword_argument value: [(identifier) (integer) (float) (string) (true) (false) (none) (attribute object: [(identifier) (attribute object: [(identifier) (attribute object: [(identifier)])])]) (subscript value: [(identifier) (attribute object: [(identifier) (attribute object: [(identifier) (attribute object: [(identifier)])])])] subscript: [(integer) (string)])]) @step_plain)))) (#not-eq? @_n "__init__"))
(function_definition name: (identifier) @_n body: (block (return_statement (call function: [(identifier) (attribute)] arguments: (argument_list (keyword_argument value: (call function: (attribute object: [(identifier) (attribute object: [(identifier) (attribute object: [(identifier) (attribute object: [(identifier)])])])]) arguments: (argument_list) @_args)) @step_plain)))) (#not-eq? @_n "__init__") (#match? @_args "^\\([\\w.,\\s]*\\)$"))
(function_definition name: (identifier) @_n body: (block (return_statement (call function: [(identifier) (attribute)] arguments: (argument_list [(identifier) (integer) (float) (string) (true) (false) (none) (attribute object: [(identifier) (attribute object: [(identifier) (attribute object: [(identifier)])])]) (subscript value: [(identifier) (attribute object: [(identifier) (attribute object: [(identifier) (attribute object: [(identifier)])])])] subscript: [(integer) (string)])] @step_plain)))) (#not-eq? @_n "__init__"))
(function_definition name: (identifier) @_n body: (block (return_statement (call function: [(identifier) (attribute)] arguments: (argument_list (call function: (attribute object: [(identifier) (attribute object: [(identifier) (attribute object: [(identifier) (attribute object: [(identifier)])])])]) arguments: (argument_list) @_args) @step_plain)))) (#not-eq? @_n "__init__") (#match? @_args "^\\([\\w.,\\s]*\\)$"))
(function_definition name: (identifier) @_n body: (block (return_statement (dictionary (pair value: [(identifier) (integer) (float) (string) (true) (false) (none) (attribute object: [(identifier) (attribute object: [(identifier) (attribute object: [(identifier)])])]) (subscript value: [(identifier) (attribute object: [(identifier) (attribute object: [(identifier) (attribute object: [(identifier)])])])] subscript: [(integer) (string)])]) @step_plain))) (#not-eq? @_n "__init__"))
(function_definition name: (identifier) @_n body: (block (return_statement (dictionary (pair value: (call function: (attribute object: [(identifier) (attribute object: [(identifier) (attribute object: [(identifier) (attribute object: [(identifier)])])])]) arguments: (argument_list) @_args)) @step_plain))) (#not-eq? @_n "__init__") (#match? @_args "^\\([\\w.,\\s]*\\)$"))
