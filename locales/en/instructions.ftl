# The screen "Instructions" of the project: what agents and people wrote down about it (ADR 0153, mocks 56 a, 56 d, 57 a, 57 b).

nav-instructions = Instructions
instr-title = Instructions
instr-subtitle = What agents and people kept about this project. Agents read it through MCP; you read and change it here.
instr-table-label = Instructions of the project
instr-empty = Nothing was written down yet. Agents add text through MCP; you can add a section yourself.
instr-none-match = No instruction matches the filter.
instr-failed = The instructions could not be read.
instr-shown = { $shown } of { $total } instructions
instr-new = New section
instr-export = Export as Markdown
instr-filter-scope = Applies to
instr-filter-status = Status
instr-filter-origin = From
instr-filter-all = all
instr-filter-search = Search in title, name and author
instr-col-title = Title
instr-col-scope = Applies to
instr-col-author = From
instr-col-status = Status
instr-col-changed = Changed
instr-scope-project = Whole project
instr-scope-folder = Folder
instr-scope-module = Module
instr-scope-symbol = Symbol
instr-status-approved = Approved
instr-status-proposed = Proposal
instr-origin-person = Person
instr-origin-agent = Agent
instr-origin-imported = Import
instr-visibility-own = Own
instr-visibility-project = All agents
instr-symbol-hint = Shows it in the explorer.
instr-symbol-gone = The newest scan does not know this name any more. The section stays.
instr-edit = Edit
instr-edit-proposed-hint = A proposal is reviewed first: open the tab Proposals.
instr-origin = Origin
instr-tab-read = Read
instr-popup-tabs-label = Parts of the instruction
instr-popup-close = Close
instr-popup-close-hint = Close (Esc)
instr-open-hint = Opens the instruction. A double click on the row opens it too.
instr-discard-ask = There are unsaved changes. Discard them?
instr-discard-yes = Discard changes
instr-discard-no = Keep editing
instr-save-off = Nothing changed yet. Saving is possible once you change something.
instr-delete = Delete
instr-delete-ask = Delete "{ $title }" for good? There is no history and nothing to bring it back.
instr-delete-yes = Delete for good
instr-delete-no = Keep
instr-applies-to = Applies to
instr-claimed = The name is what the client says it is called. CodeSkimr cannot check it.
instr-changed-at = Changed { $when }
instr-proposals-open = { $count } open proposals for this section. Review them on the tab Proposals.
instr-edit-title = Edit instruction
instr-new-title = New instruction
instr-field-title = Title
instr-field-scope = Applies to
instr-field-name = Name
instr-field-name-folder = Folder, such as src/Shop
instr-field-name-module = Module, such as Shop.Orders
instr-field-name-symbol = Symbol, such as Shop.Orders.Place
instr-field-reason = Reason for the change
instr-tab-write = Write
instr-tab-preview = Preview
instr-tabs-label = Write or preview
instr-field-text = Text (Markdown)
instr-markdown-hint = Markdown: headings, lists, code blocks, bold, italic, code and links.
instr-preview-empty = Nothing to show yet.
instr-discard = Discard
instr-save = Save
instr-saving = Saving
instr-edit-note = The text you save replaces the old one. Only the origin is kept (who, when, why), no history. If someone else changed the section meanwhile, you are asked first.
instr-origin-subtitle = CodeSkimr is the leading source. There is no history of versions, only who changed the section last, when and why.
instr-origin-last-by = Last changed by
instr-origin-created = Created at
instr-origin-changed = Last changed at
instr-origin-reason = Reason of the last change
instr-origin-reason-none = none given
instr-origin-scope = Applies to
instr-origin-visible = Visible to
instr-origin-visible-own = Only the agent that wrote it (it is the agent's own text: every local process with the token can read it)
instr-origin-visible-project = All agents, as approved text
instr-origin-status = Status
instr-origin-source = Imported from
instr-origin-revision = Revision
instr-origin-revision-note = { $revision } (a counter for the check of simultaneous changes, not an old version)
instr-origin-size = Size of the text
instr-origin-size-limit = (at most { $max })
instr-origin-note = Deleting is final and asks first. Making an own section visible to all agents needs a review of proposals, which comes in a later step.
instr-agent-write = Agents may write
instr-agent-write-hint = What agents may do with their writes: not at all, only proposals, or direct.
instr-agent-write-off = not at all
instr-agent-write-proposal = proposals only
instr-agent-write-direct = directly
instr-agent-write-warning = Directly: a new text of an agent counts as approved at once, without your review. A change to an approved text stays a proposal. Choose it only if you trust every agent here.
instr-agent-write-unset = The setting could not be read.
instr-conflict-title = The section was changed while you edited it
instr-conflict-text = You edited revision { $mine }. { $name } saved revision { $theirs } meanwhile. Until you decide, both versions stay on the screen and nothing is saved.
instr-conflict-mine = Your version
instr-conflict-theirs = Version of { $name }
instr-conflict-note = Lines that only one version has are marked. Without a decision nothing is saved.
instr-conflict-cancel = Cancel
instr-conflict-take = Take the other version
instr-conflict-keep = Save my version
instr-conflict-merge = Merge
instr-conflict-merge-hint = Not available yet: merging line by line comes in a later step. Copy what you need into your version.
instr-error-title = The change was not saved
instr-symbol-gone-hide = Hide this note
instr-pages-label = Pages of the instructions
instr-page-all = All instructions
instr-page-review = Proposals
instr-review-table-label = Proposals that wait for a decision
instr-review-col-title = Proposal
instr-review-col-received = Received
instr-review-col-change = Change
instr-review-col-hints = Marks
instr-review-waiting = { $count } proposals wait for you. Until you approve them, other agents get them only as text marked "unchecked, no instruction".
instr-review-limits = At most { $project } proposals can wait in a project, { $author } from one author; more are refused until you decide on some.
instr-review-none = No proposal waits for a decision.
instr-review-raw = Raw text of the proposal
instr-review-reason = Reason: "{ $reason }"
instr-review-bytes = These { $bytes } bytes are what agents are handed after the approval, nothing else and nothing hidden.
instr-review-bytes-limit = A text may have at most { $max } bytes.
instr-review-outdated = Outdated
instr-review-outdated-hint = This proposal was made against an older text than the document has now. Read it against the text that holds now before you approve it.
instr-review-changed = The proposal changed while you looked at it, so nothing was approved. The new text is shown now: read it again.
instr-review-confirm = I read the whole text. After the approval it is an instruction for all agents.
instr-review-approve = Approve
instr-review-approve-hint = Confirm first that you read the whole text.
instr-review-edit = Edit and approve
instr-review-reject = Reject
instr-review-list-separator = ,
instr-review-hint-lines = { $what }: line { $lines }
instr-review-hint-marked-only = CodeSkimr only marked these lines. It removed nothing: check them before you approve.
instr-review-hint-limits = The marks find only what is easy to find. Other languages, encodings, invisible characters and look-alike letters get past them: they are no protection, only a help for your eyes.
instr-hint-agent = Addresses agents
instr-hint-shell = Shell command
instr-hint-link = Link
instr-hint-outside = Asks for something outside the project
instr-hint-invisible = Invisible characters
instr-hint-comment = Hidden comment
instr-agent-write-direct-chip = Agents write directly
instr-agent-write-direct-chip-hint = Text of agents for all agents counts as approved at once, without your review. A click opens the instructions.

instr-import = Import
instr-import-title = Import files of the project
instr-level-main = This is the main project: the file at the root of its folder belongs to it. The texts of the sub projects are written into the files in their own folders.
instr-level-sub = This is a sub project: the file lies in its own folder. The texts inherited from { $main } are not written into it; they stay in the file of the main project.
instr-import-intro = Files of the project folder that agents usually read. The import makes a copy in CodeSkimr; from then on CodeSkimr leads, and the file in the project changes only when you export.
instr-import-none = None of the usual files was found at the root of the project folder. Type another file below.
instr-import-size = { $bytes } bytes
instr-import-already = already imported
instr-import-other = Another file (in the project folder)
instr-import-other-placeholder = docs/RULES.md
instr-import-proposal = An import is only a proposal. Nothing is handed to agents until you have read the text on the page "Proposals" and approved it. A file of a repository that you did not write can hold instructions for agents.
instr-import-submit =
    { $count ->
        [one] Import { $count } file
       *[other] Import { $count } files
    }
instr-import-failed = Not imported: { $path }
instr-transfer-cancel = Cancel
instr-transfer-no-folder = This project comes from a Git address and has no folder on this machine, so no file can be read or written.
instr-export-title = Export the approved instructions
instr-export-intro =
    { $count ->
        [one] Writes the 1 approved instruction for all agents into a file of the project folder.
       *[other] Writes the { $count } approved instructions for all agents into a file of the project folder.
    }
instr-export-warning = Only approved text is written, never proposals, own text or text that nobody approved. Other tools read CLAUDE.md and AGENTS.md as instructions, and the file can end in a public repository, so no secrets belong in it. A file that exists is replaced and its old text is gone; Git remembers it if the file is tracked.
instr-export-file = File in the project folder
instr-export-exists = exists
instr-export-replace = Replace the existing file { $file }
instr-export-submit = Export
instr-export-done =
    { $count ->
        [one] { $file } written with 1 instruction ({ $bytes } bytes).
       *[other] { $file } written with { $count } instructions ({ $bytes } bytes).
    }
instr-export-kept = { $file } exists and was left as it is. Nothing was written.
instr-export-blocked = a link or folder, not writable
instr-export-blocked-hint = This name is taken by a link or a folder. The export never writes through a link or over a folder.
instr-export-empty-hint = Nothing to export: no instruction for all agents is approved yet.
instr-export-unreviewed =
    { $count ->
        [one] 1 of the instructions was not approved by a person: an agent wrote it while the setting "Agents may write" was "directly", or it was stored before CodeSkimr recorded who approves. It still goes into the file. Check it before you export, and delete or edit it if you do not trust it.
       *[other] { $count } of the instructions were not approved by a person: an agent wrote them while the setting "Agents may write" was "directly", or they were stored before CodeSkimr recorded who approves. They still go into the file. Check them before you export, and delete or edit those you do not trust.
    }
instr-approved-by = approved by { $name }
instr-approved-by-none = no person approved it
instr-origin-approved-by = Approved by
instr-origin-approved-by-none = Nobody. A person did not approve this text: an agent wrote it while the setting was "directly", or it was stored before CodeSkimr recorded who approved.
instr-approved-by-unknown = approval not known (stored before this version)
instr-origin-approved-by-unknown = Not known. This text was stored before CodeSkimr recorded who approves, so nobody can tell whether a person approved it. Read it again before you trust it.
instr-place-tab = Instructions
instr-place-title = Instructions
instr-place-count =
    { $count ->
        [one] 1 applies here
       *[other] { $count } apply here
    }
instr-place-new = New here
instr-place-new-hint = Write a section that applies to this symbol
instr-place-intro = What agents should keep in mind when they change { $name }. From the inside out.
instr-place-open = Open
instr-place-edit = Edit
instr-place-empty = Nothing is written down for this place yet. Instructions for the module or the whole project would show here too.
instr-place-loading = Reading the instructions ...
instr-place-failed = The instructions for this place could not be read.
instr-place-proposals =
    { $count ->
        [one] 1 proposal waits for a decision.
       *[other] { $count } proposals wait for a decision.
    }
instr-place-review = Review proposals
instr-place-mark-hint = The dot in the tree shows where something is written down. The full list stays on the page Instructions.
instr-place-mark = Instructions are written down for this place
instr-place-mark-above = An instruction for a module above applies to this place
instr-place-own = only for you
instr-place-inherited = inherited from { $main }
instr-place-inherited-lock = not changeable here

instr-inherit-title = Inherited from the main project
instr-inherit-head = Inherited from { $main }
instr-inherit-hint = These approved texts apply to all sub projects of { $main } and are handed to agents together with the project's own instructions. They are changed in the main project.
instr-inherit-none = The main project has no approved instructions for all sub projects yet.
instr-inherit-by = approved by { $name }
instr-inherit-main = Approved instructions of this main project (visible to the whole project) apply to all of its sub projects. Agents only propose changes here.

instr-levels-export-title = Export instructions of all levels
instr-levels-import-title = Import instructions of all levels
instr-levels-export-intro = Each level goes into its own file: the file in the root folder belongs to the main project, the file in a sub folder to that sub project.
instr-levels-export-note = Inherited instructions are written only into the file of the main project, not into the files of the sub projects. An existing file is replaced only if you tick it.
instr-levels-import-intro = Each file is imported into the level whose folder it lies in. An import only makes proposals: nothing is approved before a person has read it.
instr-levels-main = Main project { $name }
instr-levels-sub = Sub project { $name }
instr-levels-documents =
    { $count ->
        [one] 1 instruction
       *[other] { $count } instructions
    }
instr-levels-exists = exists, tick to replace it
instr-levels-no-folder = no folder (Git project)
instr-levels-blocked = this name is taken by something that is not a file
instr-levels-export-submit =
    { $count ->
        [one] Write 1 file
       *[other] Write { $count } files
    }
instr-levels-import-submit =
    { $count ->
        [one] Create proposals from 1 file
       *[other] Create proposals from { $count } files
    }
instr-levels-import-none = No file to import was found at any level.
instr-levels-done = { $level }: { $file } written.
instr-levels-kept = { $level }: { $file } was left alone.
instr-levels-failed = { $level }: { $path } could not be handled.
