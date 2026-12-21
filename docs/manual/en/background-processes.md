# Background processes

Some work takes a while: a scan, the check of stage 2, loading the statistics, an export, the check of the rules, the deletion of old snapshots after a scan, the request to an AI provider that explains a symbol. The panel **Background processes** shows all of it in one place, whoever started it: the browser, the console (`codeskimr scan`), its watch mode or an agent through MCP.

## The panel

The panel shows what runs or waits right now and what has ended, and lets you cancel and retry jobs.

![The panel with two running jobs](../../screenshots/background-jobs/running-petrol.png)

### How to open

Click the button with the turning symbol in the top bar, or the message about background processes in the status bar.

- The button with the turning symbol sits in the top bar, left of the bell. Its number is how many jobs run or wait.
- When a job failed and you have not looked yet, the number turns red (a red `!` if nothing else runs).
- The status bar says the same ("2 background processes running") and opens the panel with a click.
- `Esc`, the button "Close" or a click on the dimmed screen close it. The panel and the notifications close each other: opening one closes the other.

### Layout

Three tabs:

- **Running** holds what works right now. Each row has the kind of work, its state, the project, the stage it is in, a bar (a moving stripe while the total is not known yet), how long it has run and how far it is.
- **Waiting** holds the scans and level 2 runs that wait in the queue for their turn: because the project is being scanned (also in the console), because as many scans as allowed run already, or because `level2.max_parallel_runs` level 2 runs work already. They run one after the other in the order they were started and start by themselves when their turn comes. "Cancel" takes a waiting scan out of the queue.
- **Ended** holds what is done: finished, skipped, failed, cancelled or lost (a program that died without a word). A failed row shows the error code; see [Error codes](errors.md).

![The tab "Ended"](../../screenshots/background-jobs/ended-petrol.png)

- "Skipped" appears for the check of stage 2 when it did not start, for example because of the pause after the last run; the row names the reason. If stage 2 is not active for a project (off or not confirmed), no row appears at all.
- The deletion of old snapshots runs in the background after a scan and keeps the file of the project busy; other writes to the project can be refused with the error `STO-302` meanwhile and can be repeated afterwards.
- The history of the scans of a project (what was scanned, with which result) stays on the tab "Scan" of the project.

### Controls

**Cancel.** "Cancel" asks a job to stop. It ends at the next safe point; what is saved already stays untouched.

- The button is always there. It is greyed out with the reason as a tooltip when the job cannot be stopped from here: a scan that an agent started through MCP, or a job that is already stopping.
- The check of the rules cannot be cancelled: it has no place at which it could look at a stop; it shows a moving stripe until it is done.
- A cancelled statistics query or a cancelled export delivers no result; the program that asked sees the silent code `JOB-102`, which is not an error.

**Retry.** A job that ended without a result (failed, cancelled or lost) has the button **Retry**.

- A scan starts again (a full scan stays a full scan).
- The check of a language runs again for that language, an export is made again.
- For the statistics or the check of the rules the matching page ("Statistics" or "Rules") of the project opens.
- The button is greyed out while the same work is running.

**Clear list.** "Clear list" on the tab Ended hides the closed jobs; the panel keeps the last 20 of them. Nothing that runs is touched and the history of the scans is not deleted.

### What you can read

| Question                           | Answer                                                                                          |
| ---------------------------------- | ----------------------------------------------------------------------------------------------- |
| What runs now, and who started it? | The tab "Running"; the number on the button in the top bar counts the running and waiting jobs. |
| How far is a job?                  | The bar and the figure for how far it is; a moving stripe means the total is not known yet.     |
| Did something fail?                | A red number on the button; on the tab "Ended" the error code stands in the row.                |
| Why was something skipped?         | The row names the reason, for example the pause after the last run of stage 2.                  |

### Example

You start a scan and meanwhile open the statistics. The panel shows two rows under "Running": the scan with a bar and the statistics, which still waits. You notice you picked the wrong folder and choose "Cancel" on the scan. It stops at the next safe point and then stands under "Finished" as cancelled; with **Retry** you start it again later.
