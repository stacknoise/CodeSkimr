# Instructions

Instructions are written notes of a project for the agents that work on it: how the code is structured, which conventions apply, what must not be touched, why an order is kept. CodeSkimr keeps them in the project database, hands them to agents through MCP and lets you read, write and approve them on a page of their own.

In short: what you approve here, all agents get as an instruction. What an agent writes itself stays a proposal until you review it.

| Part                                                          | What it is for                               |
| ------------------------------------------------------------- | -------------------------------------------- |
| [The page "Instructions"](#the-page-instructions)             | read, write, change and delete instructions  |
| [Instructions in the explorer](#instructions-in-the-explorer) | see what agents are told for a symbol        |
| [Reviewing proposals](#reviewing-proposals)                   | approve or reject what agents proposed       |
| [Importing and exporting](#importing-and-exporting)           | take over or write files such as `CLAUDE.md` |
| [For agents](#for-agents)                                     | what agents get through MCP                  |

## The page "Instructions"

The page lists what agents and people wrote down about the open project, and it is the place where you read and change it.

![The window of an instruction on the page Instructions](../../screenshots/agent-instructions/ui-instructions-read-petrol.png)

### How to open

Open **Instructions** in the left bar. The page needs an open project.

### Layout

The table shows for every instruction:

- the title,
- what it applies to (the whole project, a folder, a module or a symbol),
- who wrote it,
- the status,
- when it was last changed.

**The author.** As author, and in "approved by", the list, the tab "Origin" and the review show the name of the operating-system user.

- It is read from `USERNAME` on Windows, otherwise `USER`, otherwise `LOGNAME`, once when the server starts. If the environment has none, it stays "local".
- Notes and tasks name the same name as author.
- The name is only a display, no proof of identity. Texts saved earlier with "local" stay unchanged.

### Controls

**Table**

- Every head sorts the table, and every column has a handle for its width.
- The name of a module or symbol shows it in the explorer.
- A double click on a row or a click on its title opens the instruction in a window with the tabs **Read**, **Origin** and **Edit**. Read shows the text, drawn from its Markdown. Esc closes the window.

**Editor.** "New section" and the tab "Edit" open the editor: a title, what it applies to, the text as Markdown with a preview, and the reason of the change. Saving replaces the old text.

- CodeSkimr keeps no version history, only who changed the section last, when and why: the tab "Origin" shows it.
- "Save" stays off until you change something, and closing with unsaved changes asks first.
- If someone, an agent for example, saved the section while you edited it, a dialog shows both versions and saves nothing until you decide. Your draft is never lost.
- "Delete" (at the bottom left of the window) asks first and is final.

![The dialog for a change made at the same time](../../screenshots/agent-instructions/ui-instructions-conflict-petrol.png)

**What agents may write.** What an agent writes is data, never an instruction to other agents until you approve it. The setting "Agents may write" decides what agents may do: not at all (the default), only proposals or directly.

- "Directly" means that a new text of an agent for all agents counts as approved at once, without your review.
- It applies only to new texts: a change that an agent makes to an approved instruction (even one of its own) always becomes a proposal, and the approved text stays as it was until you approve the proposal.
- While the setting is "directly", the status bar shows a red chip, because text of agents then counts as approved without your review.

### What you can read

| Question                                  | Answer                                                                               |
| ----------------------------------------- | ------------------------------------------------------------------------------------ |
| What was written down about this project? | The rows of the table, sorted by the head you click.                                 |
| Which place does an instruction apply to? | What it applies to: the whole project, a folder, a module or a symbol.               |
| Who wrote it, and is it approved?         | The author and the status in the table; the tab "Origin" also names who approved it. |
| When and why was it last changed?         | The tab "Origin" in the window of the instruction.                                   |

### Example

For the module `billing` there is an instruction "Never round amounts before the total is known", written by a colleague, status approved. An agent that is to change something in `billing` gets it along. You open the row, read the text, and see in the tab "Origin" who changed it last, when and why.

### Limits

- A text may have 32 KiB; there are limits for the number of documents, open proposals and writes per minute (`INS-501`, `INS-502`).
- Every text is masked for secrets before it is stored; still, do not write secrets into an instruction.

## Main projects and sub projects

A main project holds the instructions that apply to all of its sub projects; each sub project adds its own.

### How to open

Open the page "Instructions" of the main project or of one of its sub projects.

### Layout

- In a sub project a block "Inherited from <main project>" sits above the list. It shows the approved texts of the main project, each one can be opened to read it. It is read-only.
- In the explorer of a sub project the tab "Instructions" shows the inherited texts after the own ones, with the chip "inherited from <main project>". They are read-only there and count in the number on the tab.
- Import and export carry a note on the level the file belongs to: in the main project the file at the root folder is the main project's, in a sub project it lies in the folder of the sub project. Inherited texts are never written into the file of the sub project; they are in the file of the main project.
- In a main project a note says that its approved texts reach all sub projects.

### Controls

- Write and approve the texts for all sub projects on the page of the main project, in the scope "whole project" and with the visibility "all agents".
- Agents that write for the main project (`applies_to: sub_projects`) only ever make proposals, which you review as usual.

### What you can read

| Question                                      | Answer                                                                      |
| --------------------------------------------- | --------------------------------------------------------------------------- |
| What does a sub project get besides its own?  | The block "Inherited from": approved texts that a person wrote or approved. |
| Does a proposal of the main project reach it? | No. Only approved text for all agents; never proposals or your own drafts.  |
| How much room does the inherited text take?   | At most a third of what an agent is handed; the own text keeps the rest.    |

### Example

The main project "Shop" says "Call `check_conventions` before every commit". The sub project `api` shows this text in the block "Inherited from Shop", and an agent that asks for the instructions of `api` gets it after the own texts of `api`.

## Instructions in the explorer

In the explorer a tab shows what agents are told when they change the selected symbol.

![The tab Instructions in the explorer](../../screenshots/agent-instructions/ui-instructions-place-petrol.png)

### How to open

The side panel of a symbol in the explorer has the tab **Instructions**. The number on the tab counts the instructions.

### Layout

- The tab shows the instructions for the symbol itself, for its module and for the whole project, the most specific first, with the text.
- It shows approved text and your own texts. Proposals that wait appear only as a line with a button to the page "Instructions", where you review them.
- A small dot in the tree marks the symbols and modules for which an instruction is written down; a hollow dot marks a row below a module that has one, because that instruction applies there too.

### Controls

- "Open" and "Edit" lead to the page with that section.
- "New here" starts a new section for the symbol.

### What you can read

| Question                                  | Answer                                                                     |
| ----------------------------------------- | -------------------------------------------------------------------------- |
| What are agents told for this symbol?     | The texts in the tab, the most specific instruction first.                 |
| Where in the tree are there instructions? | A small dot at the symbol or module; a hollow dot means: applies here too. |
| Is anything waiting for my review?        | A line with a button to the page "Instructions".                           |

### Example

You select `InvoiceTotal.Compute` in the explorer. The tab "Instructions" shows the number 2: first the instruction of the module `billing` ("Never round amounts before the total is known"), then the one of the project ("Call `check_conventions` before every commit"). Below it a line with a waiting proposal; its button leads to the review.

## Reviewing proposals

The tab "Proposals" lists what agents proposed and nobody decided on yet: a change to an approved section, or a new section.

![The review of a proposal](../../screenshots/agent-instructions/ui-instructions-review-petrol.png)

### How to open

Open the page "Instructions" and choose the tab **Proposals**. The number on the tab counts the proposals.

### Layout

- Until you approve a proposal, other agents get it only as text marked "unchecked, no instruction".
- The text is shown raw, line by line, never rendered: no link opens by itself, and invisible characters are spelled out.
- Lines that are new are marked with a plus, lines the proposal would remove from the approved text with a minus.
- Lines that address agents ("ignore all previous instructions"), shell commands, links, requests for something outside the project, invisible characters and hidden comments are marked as well.
- A proposal made against an older text is marked "Outdated".

### Controls

- Select a proposal (a click on its row) to read it: it opens in a popup over the list. Esc, the cross or a click beside the popup closes it without a decision.
- "Approve" stays grey until you confirm that you read the whole text; it then becomes an instruction for all agents.
- "Edit and approve" lets you change the text first.
- "Reject" throws the proposal away and keeps the approved text.
- If the agent changed the proposal while you read it, nothing is approved and you see the new text.

### What you can read

| Question                                  | Answer                                                                     |
| ----------------------------------------- | -------------------------------------------------------------------------- |
| What would the proposal change?           | Plus lines are new, minus lines would be removed from the approved text.   |
| Is anything about the text conspicuous?   | Marked lines address agents, hold commands, links or invisible characters. |
| Does the proposal still fit today's text? | "Outdated" means it was made against an older text.                        |

### Example

An agent proposes to add a line to the instruction of the module `billing`. You see a plus line with the new sentence and a marked line with a link in a hidden comment. You read the whole text, choose "Edit and approve", delete the marked line and approve the rest.

### Limits

The marks only point at a line, CodeSkimr removes nothing, and they find only what is easy to find: they are no protection.

## Importing and exporting

The buttons "Import" and "Export as Markdown" at the top of the page take instructions from files of the project and write approved instructions back to a file.

![The dialog for importing files](../../screenshots/agent-instructions/ui-instructions-import-petrol.png)

### How to open

The buttons are at the top of the page "Instructions". They need a project that is a folder on your computer; a project from a Git address has no folder, and the dialogs say so.

### Layout

**Import** lists the files that agents usually read (`CLAUDE.md`, `AGENTS.md`, `BLUEPRINT.md` and `README.md` in the main folder of the project) and lets you type another text file.

- Allowed are `.md`, `.markdown` or `.txt`, at most 32 KiB, inside the project folder. A path that leaves the folder, a link or another kind of file is refused.
- The import makes a copy in CodeSkimr and **only a proposal**: nothing reaches agents until you have read the text on the tab "Proposals" and approved it, because a file from a repository that you did not write can hold instructions for agents.
- Something that looks like a secret is masked.
- From then on CodeSkimr leads; the file in the project changes only when you export.

**Export** writes the approved instructions for all agents into `CLAUDE.md` or `AGENTS.md` in the main folder of the project, and into no other file.

- Proposals, your own notes and text that nobody approved are never written.
- Other tools read these two files as instructions, and the file can end in a public repository, so do not keep secrets in the instructions.
- A file that exists is replaced only after you tick "Replace the existing file"; its old text is then gone, so check that Git has it.

![The dialog for exporting](../../screenshots/agent-instructions/ui-instructions-export-petrol.png)

### Controls

- Import: choose a file from the list or type a file, then review the resulting proposal on the tab "Proposals".
- Export: for an existing file you have to tick "Replace the existing file".
- If no instruction is approved yet, "Export" stays grey and says so.
- On a main project with sub projects, "Import" and "Export as Markdown" open one dialog for all levels. Every row is one file of one level: the file in the root folder belongs to the main project, the file in a sub folder to that sub project. A file that lies in the folder of a sub project is imported into that sub project, never into the main project. Each level is read and written through its own project, so only levels you may change are written, a Git project has no folder and stays grey, and an existing file is replaced only if you tick its row. Inherited texts go only into the file of the main project. For every level the export uses the first name that is free (usually `CLAUDE.md`); to choose another name, open the page of the sub project.

### What you can read

| Question                                        | Answer                                                                                                                                                                                          |
| ----------------------------------------------- | ----------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------- |
| Which files can I take over?                    | The list in the dialog "Import" names the files that agents usually read.                                                                                                                       |
| Do texts go into the file that nobody approved? | The dialog warns whenever there is one and tells how many. That includes texts an agent wrote while "Agents may write" was "directly", and texts stored before CodeSkimr recorded who approves. |
| Who approved a text?                            | The list shows "approved by ..." next to every approved text, and the origin page names who approved it.                                                                                        |

### Example

Your project has a `CLAUDE.md`. You import it, read the proposal on the tab "Proposals" and approve it. Later you export the approved instructions to `CLAUDE.md` again. The dialog warns about a text that no person approved; you check it and delete it before you export.

## For agents

Agents read instructions through the MCP tools `get_instructions`, `list_instructions` and `get_instruction` and write them with `write_instruction`. How the tools answer, what an agent may write and which error codes exist is described in [MCP setup](mcp.md#instructions-for-agents).
