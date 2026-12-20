# Connecting editors

CodeSkimr can be connected to VS Code and Visual Studio, so that the editor shows usages, rules and findings that it does not know by itself. Every editor gets a key of its own for this; the key can only read and can be taken back at any time.

## Editors

The tab "Editors" of the settings connects an editor with a short code and lists the connected editors.

### How to open

Open **Settings** and choose the tab **Editors** next to "MCP".

### Layout

At the top are the title and the button **Connect editor**. Below it, while a pairing runs, the code appears with its remaining time. The table **Connected editors** has the columns Editor, Computer, Connected, Last used and Actions. Without a connected editor it says "No data available". Under the table a note says what an editor may do and what it may not.

### Controls

- **Connect editor** makes a code of eight characters, in two groups of four. The code is valid for 120 seconds and works once; a counter shows the time that is left.
- Enter the code in the editor with the command "CodeSkimr: Connect". As soon as the editor is connected, the code disappears and the editor is in the table.
- **Generate new code** replaces the code. The old code is void then. When the code has expired, make a new one the same way.
- **Close** hides the code; it stays valid until it expires.
- **Disconnect** in a row asks and takes the key of the editor back. The editor loses its access with its next request.
- A click on a column head sorts the table; the columns can be widened at the handle of the head.

### What you can read

| Question                                 | Answer                                                                                                      |
| ---------------------------------------- | ----------------------------------------------------------------------------------------------------------- |
| Which editors may read CodeSkimr?        | The table "Connected editors", one entry per key.                                                           |
| On which computer does an editor run?    | The column "Computer".                                                                                      |
| Is an editor still in use?               | The column "Last used", to the minute; "never" means the editor has not used its key yet.                   |
| How much time is left to type the code?  | The counter under the code.                                                                                 |
| What may a connected editor do?          | The note under the table: read, but change nothing, read no source code and start no scan.                  |

### Example

You work on a new laptop. You press **Connect editor**, read the code "K7QM-29XA" and type it into VS Code. After a few seconds "VS Code 1.9x" is in the table with the name of the laptop. When you hand the laptop back, you press **Disconnect** in that row and confirm the question.

### Limits

- At most 16 editors are connected at the same time; to add one more, disconnect another first.
- After several wrong codes pairing pauses for a few minutes; the message names the error code.
- The key works only for requests on this computer (`127.0.0.1`); remote windows (SSH, WSL, containers) are not supported.
