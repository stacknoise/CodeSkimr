# Tests and code

CodeSkimr can tell you which tests reach a piece of code and which code no test reaches. It works from what the scan found: the calls between symbols and the files that hold tests. Nothing is run and no Git history is read.

**This is not line coverage.** "Reached" means that a test calls the code, directly or through other code. It does not mean that the test checks what the code does. Calls through reflection, configuration or injection are not seen, so code that no test reaches may still be tested, and code that a test reaches may still be tested badly.

## The screen "Tests and code"

The screen lists the callables of your production code (functions and methods, not the code in test files) by how near the tests reach them, and shows for a picked symbol the tests that reach it.

### How to open

The item **Tests and code** in the left bar opens the screen for the active project. It needs a scanned project; before the first scan it says so. While the very first scan runs the item is off.

### Layout

Four cards on top show the numbers of the project: the share of callables that a test reaches, how many no test reaches (and how many of those are public), how many a test reaches only over three or more steps, and how many tests there are.

Under the filters a table lists the callables with the columns Symbol, File, Visibility, Usages and State. The state is **reached** (a test is at most two steps away), **only indirect** (three steps or more) or **not reached**. Next to a reached symbol a chip says whether every call on the way from the test is **checked** or at least one is only **assumed**.

On the right a side panel shows the tests that reach the symbol you picked: the nearest first, each with the number of steps, the chip and the first call of its way. Its width can be changed with the handle on its left edge.

### Controls

- **Show** chooses what the table lists: not reached or only indirectly (the start), not reached, only indirectly, or all callables.
- **Visibility** narrows the table to public, internal, protected or private callables.
- **Language** narrows the table to the symbols of one programming language of the project.
- **Only checked calls** counts only ways that are made of checked calls; an assumed way counts as none.
- A click on a column head sorts the whole list, not only what is shown; the handle on the edge of a head changes the width of the column.
- A click on a row picks the symbol for the side panel. A click on the **name** of a symbol shows it in the explorer; the same holds for the name of a test in the panel.

The same questions can be asked from the command line with `codeskimr tests` and by agents with the MCP tool `find_tests` (see the chapters on MCP and on the command line).

### What you can read

| Question                                          | Answer                                                                                           |
| ------------------------------------------------- | ------------------------------------------------------------------------------------------------ |
| How much of the code do the tests reach?          | The first card: the share of callables with a test at any distance.                              |
| Which public code has no test at all?             | Filter **Not reached** and **Visibility** public; the second card says how many there are.       |
| Which code do tests reach only from far away?     | Filter **Only indirectly**; the more steps, the less likely a test looks at the code itself.     |
| Which tests would notice a change to this symbol? | Pick the symbol; the side panel lists the tests, the nearest first, with the first call of each. |
| Can I rely on a way from a test to the code?      | The chip: **checked** means every call on the way is certain, **assumed** means one is probable. |

### Example

You are about to change `Shop.Cart.Remove`. You pick it in the table and the panel lists two tests: `CartTests.RemovesItem` two steps away and `CheckoutTests.Pays` over five steps. The first one is the test to read before you change the method; the second would notice a broken checkout only by chance.

### Limits

- Only callables of production code are counted; code in test files is the starting point, not a result.
- A call that the scan did not find (reflection, configuration, injection, calls between languages without a bridge) is not a way. Such code shows as not reached.
- The ways are followed up to eight steps from a test; code further away counts as not reached.
- A very large project (over four million references) is not counted; the screen says so, and its numbers say nothing about the tests.
- If the count fails after a scan, the screen says so, too, and shows no symbol as reached.
- The numbers belong to the newest scan. After a new scan they are read again.
