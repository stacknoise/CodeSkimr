; CSS module classes -> symbol kind css_class (ADR 0313). The symbol is the name node of a class
; selector, so `.item.big` gives two symbols and not one inside the other; the name of a
; pseudo-class (`:hover`) is also a `class_name` but no child of a class selector. A class is one
; symbol, however often a rule writes it (`unique_kinds`); `symbols_not_inside` drops `:global(.x)`.
(class_selector (class_name (identifier) @name) @symbol.css_class)
