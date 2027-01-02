# Work in progress

An agent that works on your project pushes its work as a branch. The page **Work in progress** lists these branches, shows what each one changed against the commit it branched from, and lets you check the changes, object to them and approve a plan before the agent starts. CodeSkimr reads only what the remote and your scans give it. Nothing of the branch is run.

## Switching it on

The area is off by default, in two steps.

1. **For the program:** the setting `work.enabled` (see [Parameters](parameters.md)) switches the area on. It takes effect after a restart. Until then the page explains that it is off and the menu item is hidden.
2. **For each project:** open the page with the project active. A project that is not followed shows a box that explains the cost: CodeSkimr asks the remote of the project for its branches at regular intervals, with the credential of the project, keeps the states on disk and scans them. **Follow branches** switches it on for this project. **Stop following** under the list switches it off again; the works stay listed.

CodeSkimr follows the branches that fit the pattern `claude/*`. Every new push of such a branch is read as a new state of the work. You see a push with a small delay.

### How to open

The last button of the upper part of the left bar. It needs a project.

## The list

The list shows one row per work: the branch or folder, its source, its phase (**Plan**, **Work**, **Review**, **Done**, **Dropped**), when it changed last, how far the review is and what is notable. The tabs **All**, **Waiting for me**, **Running** and **Ended** filter the rows; a field searches the names, a dropdown chooses the source.

- **Review** reads "5 of 7 checked", or "not started" while nobody has looked.
- **Notable** counts three things, once for each new state: the symbols of the level _high_ that you have not yet checked, the symbols that a new layer break touches, and the items that you checked and that changed again afterwards. "Not counted yet" stands until that count was made. When you check an item, the number changes with the next count, not at once.
- **Drop** (on a running work) ends it without a merge. A question asks first; the branch is not followed again, even if it shows up again. If a work is done instead (its branch is gone) and the same branch name comes back later with another tip, a new work starts with a review of its own; the old one stays in the list.
- If the remote refused the login, a box says that asking is paused. Check the credential of the project first, then **Resume asking**: CodeSkimr makes one attempt in its next round, however often you press.

Click a row to open the page of the work.

## The page of a work

Tabs: **Task**, **Plan**, **Changes**, **Review**, **History**.

- **Task.** The task of the agent. It comes from the file `.codeskimr/task.md` in the branch (a free first paragraph, then lines `module: Name` or `symbol: Name`), or a person or an agent typed it. The page sorts the changed symbols into _inside the task_, _beyond the task_ and _expected, but not changed_. The text is shown as plain text and is never run.
- **Plan.** The plan that the agent handed in (see below).
- **Changes.** What the work changed against its fork point, with the new layer breaks on top. **Since I last looked** compares with the state you marked by **Mark as seen**, so you see only what came after.
- **Review.** A list of the changed symbols and files. Tick an item when you have looked at it; put it on _Later_ if it waits. The cards on top show how many are checked, objected and changed again. **Working mode** walks through the open items one by one, most important first: the queue on the left, the symbol with the reasons for its place and its code before and after on the right; Enter ticks and goes on, J and K walk. The queue is ordered by level (“Look at first”, “Look at next”, “Routine”); objected symbols come last, because they wait for the agent. Under the code you can **object** to the symbol (kind and reason) or take the objection back. A reason that is half written is kept when you go on to the next symbol, for as long as the page of the work stays open. **Overview** goes back to the table.
- **History.** The scanned states of the work, the newest first and the fork point last, with commit, time, symbols and files.

## Checking and objecting

Tick an item to check it. If the symbol changes again in a later push, the tick does not hold: the item shows **Changed again** and no longer counts as done. If a function that a checked item calls changed, the item shows **Environment changed** (the depth is the setting `work.env_depth`, one step by default).

The mark **Environment changed** has three limits:

- At most the first 200 checked items are examined each time the review is read; further ones count as unchanged.
- If an item calls more than 200 places, the first 200 in the order in which CodeSkimr reads them count.
- An item that called nothing when it was checked never reports "Environment changed" later, even if it gets new calls afterwards.

Reading costs in the order of 0.1 s (measured on an example project with 400 items of which 300 were checked, in a debug build).

**Object** opens a small form: the kind (_wrong_, _not wanted_, _test missing_, _unclear_, _other_) and the reason in one line. Checking an item takes the objection back. **Text for an agent** shows exactly the text that is copied for the agent; it holds no names of people. **Take back** removes an objection.

## Plan through MCP

An agent on this computer can hand in its plan before it works. It uses the MCP tool `submit_plan`; with `get_work_feedback` it reads your answer and the open objections. These two tools form the group _Work in progress_ of the [MCP setup](mcp.md). The group is off until you switch it on in the app and in the project, and the project must follow its branches.

On the tab **Plan** you read the plan as plain text and choose **Approve the plan** or **Ask for changes**, with a comment for the agent. An approval moves the work from the phase _Plan_ to _Work_. If the agent hands in a new plan, the decision starts again, also after an approval ("changed after approval"). An agent cannot approve its own plan.

## Example

The branch `claude/add-invoice-export` of the project `Shop` shows in the list with phase _Review_ and "2 of 9 checked". The column _Notable_ reads "1 high open, 0 layer breaks, 1 changed again". On the tab **Review** you tick the small items, find the symbol `InvoiceExporter.Write` with the level high, object to it with "Test missing" and copy the text for the agent. The agent pushes a fix; the item shows _Changed again_, you look and tick it.

## Limits

- Only branches of the remote with the pattern `claude/*` are followed; an agent on another computer is not.
- The count of the column _Notable_ belongs to the newest state that the timer has compared; a work waits for its turn (at most one work per project in each round).
- The fork point can be an approximation: the clone of the project is shallow, and if it shows no common commit with the branch, the tip of the project branch stands in. The page says so under its title, and CodeSkimr asks again with each new push until it finds the real one; if the project branch has moved on since, the comparison also shows differences that come from it.
- The comparison knows direct usages only, like the rest of CodeSkimr.
- A task, a plan and a branch name are text from outside; CodeSkimr shows them and never runs or trusts them.
