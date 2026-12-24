; Names that XAML attributes point into the code behind (ADR 0156, step 1).

; The class of a page or control.
; Only the last segment is the class: `CredentialCleaner.App.Views.Page` has the namespace in front, and
; a segment such as `App` must not be read as a class of that name (ADR 0284).
(Attribute (Name) @_attribute (AttValue) @name @last_name
  (#eq? @_attribute "x:Class")) @reference.type_use

; Event handlers: the attribute is named like an event and the value is a plain name.
(Attribute (Name) @_attribute (AttValue) @name
  (#match? @_attribute "^([A-Za-z]+\\.)?(Click|Tapped|DoubleTapped|RightTapped|Holding|Loaded|Unloaded|Opened|Closed|Opening|Closing|Checked|Unchecked|Indeterminate|Completed|Started|Executed|Invoked|Submitted|Activated|Deactivated|Appearing|Disappearing|Navigated|Drop|DragOver|DragEnter|DragLeave|PointerPressed|PointerReleased|PointerMoved|PointerEntered|PointerExited|KeyDown|KeyUp|GotFocus|LostFocus|[A-Za-z]+Changed|[A-Za-z]+Clicked|[A-Za-z]+Selected|[A-Za-z]+Pressed|[A-Za-z]+Released|[A-Za-z]+Changing|Mouse(Down|Up|Move|Enter|Leave|Wheel|DoubleClick|LeftButtonDown|LeftButtonUp|RightButtonDown|RightButtonUp)|Preview[A-Za-z]+|Touch(Down|Up|Move|Enter|Leave)|Stylus[A-Za-z]+|Manipulation[A-Za-z]+|ItemClick|ItemInvoked|TextInput|TextChanging|Initialized|Navigating|NavigationFailed|NavigationStopped|ContextMenuOpening|ContextMenuClosing|ContextRequested|DragStarting|DropCompleted|SourceUpdated|TargetUpdated|Rendered|Rendering|Tick|Sorting|Sorted|Validating|Validated|DoubleClick|Click)$")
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

; Properties that markup sets, on an element with a prefix of its own (a control or a view of the
; project): the setter is a write of the property. Framework elements are left out.
(STag (Name) @_tag (Attribute (Name) @name)
  (#match? @_tag ":")
  (#not-match? @_tag "^(x|d|mc|sys):")
  (#not-match? @_tag "\\.")
  (#not-match? @name "[:.]")
  (#not-match? @name "^xmlns$")) @reference.write
(EmptyElemTag (Name) @_tag (Attribute (Name) @name)
  (#match? @_tag ":")
  (#not-match? @_tag "^(x|d|mc|sys):")
  (#not-match? @_tag "\\.")
  (#not-match? @name "[:.]")
  (#not-match? @name "^xmlns$")) @reference.write

; A property element of a class of the project (`<local:Card.Header>`) sets that property.
(STag (Name) @name
  (#match? @name "^[A-Za-z0-9_]+:[A-Za-z0-9_]+\\.[A-Za-z0-9_]+$")
  (#not-match? @name "^(x|d|mc|sys):")) @reference.write

; The property a `Setter` sets, also an attached one (`local:Panel.Spacing`).
(EmptyElemTag (Name) @_tag (Attribute (Name) @_attribute (AttValue) @name)
  (#eq? @_tag "Setter")
  (#eq? @_attribute "Property")
  (#not-match? @name "^[\"']\\{")) @reference.write
(STag (Name) @_tag (Attribute (Name) @_attribute (AttValue) @name)
  (#eq? @_tag "Setter")
  (#eq? @_attribute "Property")
  (#not-match? @name "^[\"']\\{")) @reference.write

; An attached property set as an attribute (`local:Panel.Spacing="4"`).
(Attribute (Name) @name
  (#match? @name "^[A-Za-z0-9_]+:[A-Za-z0-9_]+\\.[A-Za-z0-9_]+$")
  (#not-match? @name "^(x|d|mc|xmlns|sys):")) @reference.write

; Members and classes named by markup extensions: `{x:Static local:Limits.Max}` reads a member,
; `{local:Total}` uses a class of the project.
(Attribute (AttValue) @name
  (#match? @name "^[\"']\\{x:Static ")) @reference.read
(Attribute (AttValue) @name
  (#match? @name "^[\"']\\{")
  (#not-match? @name "^[\"']\\{(x:|Binding|StaticResource|DynamicResource|ThemeResource|TemplateBinding|RelativeSource|\\})")) @reference.type_use
