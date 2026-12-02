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
  (#match? @name "^[\"']\\{(x:Bind|Binding) ")) @reference.read
