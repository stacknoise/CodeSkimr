; Names that XAML attributes point into the code behind (ADR 0156, step 1).

; The class of a page or control.
(Attribute (Name) @_attribute (AttValue) @name
  (#eq? @_attribute "x:Class")) @reference.type_use

; Event handlers: the attribute is named like an event and the value is a plain name.
(Attribute (Name) @_attribute (AttValue) @name
  (#match? @_attribute "^(Click|Tapped|DoubleTapped|RightTapped|Holding|Loaded|Unloaded|Opened|Closed|Opening|Closing|Checked|Unchecked|Indeterminate|Completed|Started|Executed|Invoked|Submitted|Activated|Deactivated|Appearing|Disappearing|Navigated|Drop|DragOver|DragEnter|DragLeave|PointerPressed|PointerReleased|PointerMoved|PointerEntered|PointerExited|KeyDown|KeyUp|GotFocus|LostFocus|[A-Za-z]+Changed|[A-Za-z]+Clicked|[A-Za-z]+Selected|[A-Za-z]+Pressed|[A-Za-z]+Released)$")
  (#not-match? @name "^[\"']?\\{")) @reference.call

; Bindings: every name of the path counts as a read.
(Attribute (Name) @_attribute (AttValue) @name
  (#match? @name "^[\"']\\{(x:Bind|Binding|TemplateBinding) ")) @reference.read

; Types named by attributes: styles and templates (`TargetType`, `DataType`) and `{x:Type ...}`.
(Attribute (Name) @_attribute (AttValue) @name
  (#match? @_attribute "^(TargetType|DataType|x:DataType)$")
  (#not-match? @name "^[\"']\\{")) @reference.type_use
(Attribute (AttValue) @name
  (#match? @name "^[\"']\\{x:Type ")) @reference.type_use

; Classes used as elements: a converter, a user control or a view with a namespace prefix of its
; own: not the `x:` of the language, the design-time `d:` and `mc:`, or `sys:` for system types.
; A property element (`<local:Card.Header>`) is skipped: its owner is named by its own element.
(STag (Name) @name
  (#match? @name ":")
  (#not-match? @name "^(x|d|mc|sys):")
  (#not-match? @name "\\.")) @reference.type_use
(EmptyElemTag (Name) @name
  (#match? @name ":")
  (#not-match? @name "^(x|d|mc|sys):")
  (#not-match? @name "\\.")) @reference.type_use
