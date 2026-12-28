# Stack trace

You can paste a stack trace from a log, the console or a failed run, and CodeSkimr shows the way of the error through your code: which of the frames are code of your project, where each one lives and what the failing line is. It works from what the scan found. Nothing is built and nothing is run.

CodeSkimr reads stack traces of .NET (C#) and of Java.

## The screen "Stack trace"

![The way of an error through the frames of a stack trace, with the code of the frame that failed](../../screenshots/trace/trace-petrol.png)

The screen maps the text onto a scan of your project. Frames that belong to your project are matched with their symbols and show their code; frames of the framework or of libraries stay in the list, greyed out. The pasted text is foreign input: it stays in the window, it is not stored, not written to the address and not logged, and it is forgotten when you leave the screen or open another project.

### How to open

The item **Stack trace** in the left bar opens the screen for the active project. It needs a scanned project; before the first scan it is off.

### Layout

First you see the input: a field for the text, the choice of the language (by default CodeSkimr recognises it from the text) and the choice of the version, the newest scan or any stored snapshot. Line numbers in a stack trace belong to the version that was built, so for an error of an older release pick that release.

After **Show the way** the result has two sides. On the left the frames run from the entry (top) to the failure (bottom), numbered as the stack trace counts them. Each frame has a state:

- **sure**: the file and the line of the frame lie in a symbol of the scan.
- **probable**: the name fits but the line does not lie in the symbol, or the frame is a helper method that the compiler made.
- **choose**: several overloads have this name and the trace names no parameters.
- **not found**: the scan has no symbol of this name.
- **outside**: code of a framework or a library.

The frame the error comes from in your project is selected first. On the right you see its symbol, the code with the failing line marked, and under it the facts about the symbol: its **layer**, who **calls** it, how many **tests** reach it and when it was **last changed** and by whom (the last two need the Git history of the project).

The switch **List / Diagram** changes the left side. The diagram sorts the same steps into columns by layer, in the order the way meets them, one row per step. The origin of the error is red, code outside the project is grey.

![The same way as a diagram with one column for each layer](../../screenshots/trace/trace-diagram-petrol.png)

### Controls

- **Show the way** reads the text; **Clear** empties the field. **Another stack trace** goes back to the input and keeps the text.
- The arrow keys change the frame in the list. A click on a frame in the list or on a step in the diagram shows its code.
- **Open in the explorer** jumps to the symbol, at the failing line.
- The name next to **Called by** opens the caller in the explorer.
- With **choose**, the overloads are listed and **Show this one** shows the code of the one you pick. If the frame that called the method uses exactly one of the overloads, CodeSkimr takes that one and says why; if it uses none or several, nothing is taken for you.
- With a line that does not lie in the symbol, **Choose another version** goes back to the input, where you pick the version the error happened in.
- On the command line the same is `codeskimr trace`, with the text from a file or from the standard input.

### What you can read

| Question                                   | Answer                                                                                              |
| ------------------------------------------ | --------------------------------------------------------------------------------------------------- |
| Where in my code does the error come from? | The frame that is selected first, with its code and the failing line marked.                        |
| Which layers does the error cross?         | The diagram: the columns from the entry to the failure, and the line "Layers" above them.           |
| How sure is a frame?                       | The state: **sure** only where file and line fit; everything else says what is missing.             |
| Who calls this code, and is it tested?     | The facts under the code: callers, the number of tests that reach it, the last change.              |
| Does the trace come from another version?  | A frame that is **probable** with a line outside the symbol: pick another version and run it again. |

### Example

An order fails with "Sequence contains no matching element". You paste the text. The screen opens on `Shop.Domain.Order.Run`, line 20 is marked, and the facts say the layer is Domain and that the method is called from `Shop.Application.OrderService.Run` and two more places. In the diagram you see that the error entered at the framework, crossed Presentation and Application and failed in Domain.

### Limits

- Only .NET (C#) and Java stack traces are read.
- The text can hold up to 256 KiB, 4,000 lines and 200 frames; a longer text is cut and the screen says so.
- CodeSkimr never opens a file named in the text. The code comes from the scan and from your project folder.
- Without file and line a frame is found by its name alone and the whole symbol is shown, with the note "Line unknown".
- The diagram reads the layer of the first 40 frames from the entry.
