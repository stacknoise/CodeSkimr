# Architecture drift

The screen "Architecture drift" shows how the layer violations, the cycles between modules and the coupling of a project develop from scan to scan. It tells you whether the architecture erodes before it gets expensive to repair.

## Architecture drift

The charts and the table read the figures that every scan of the project stores. The series starts with the first scan after the update to a version that knows this screen; older scans have no figures.

### How to open

Open **Architecture drift** in the left bar (available as soon as a project is open). The same answer is available in the console as `codeskimr drift [project] [--window DAYS] [--group scan|day|week] [--json]`, over REST as the command `stats.drift`, and for agents as the MCP tool `get_drift`.

### Layout

Three charts stand side by side (on a narrow window they wrap into rows): layer violations, cycles between modules and coupling (the sum of the outgoing dependencies). Below them a table lists every figure now, 30 days ago and 6 months ago, with a verdict. A note under the table explains how to read the series.

- A dashed vertical line is a marker: "Version …" where a new program version did the scan, "Rules changed" where the layers, the rules or the baseline changed. A figure can jump at such a line without a change in the code.
- A gap in a line is a scan without a figure; the line is never drawn down to zero there.
- The legend stands under each chart.

### Controls

- **Time span** limits the charts to the last 30 days, 3 months, 6 months, a year or all scans.
- **Put together** shows one point for every scan, or the last scan of each day or week.
- **Markers** shows the versions and the rules, only one of them, or none.
- **Show known violations apart** draws the layer violations that the baseline hides as a line of their own next to the new ones. Switched off, the chart shows one line for all.
- The wheel zooms the time axis around the pointer, a drag with the mouse moves it, and the button **Fit** shows all again.
- A press on a column head of the table sorts it; the columns can be widened by dragging the handle of the head.
- A point shows its time and its value as a tooltip.

### What you can read

| Question                                            | Answer                                                                                                                               |
| --------------------------------------------------- | ------------------------------------------------------------------------------------------------------------------------------------ |
| Does the architecture erode?                        | The column "Development": "better", "worse" or "the same" compared with 30 days ago, or with 6 months ago if the project is younger. |
| Is a jump caused by my code?                        | Look for a dashed line at the jump. A new program version or changed rules can move a figure without a change in the code.           |
| Are the known violations shrinking or only the new? | Switch on "Show known violations apart".                                                                                             |
| Which figures were not measured?                    | A gap in the line and "–" in the table.                                                                                              |

### Example

You see the new layer violations rise from 4 to 12 over three weeks and then stop at a dashed line "Rules changed". The rule was tightened there, so part of the rise is a stricter measure and not new bad code. The table says "worse" for the layer violations and "better" for the cycles, so you look at the layers first.

### Limits

- CodeSkimr reads no Git history: the markers come from the program version and from the rules, not from release tags.
- Figures exist only for scans after the update; a project with a single scan shows one point.
- A full scan after a program update can move a figure; the marker says so.
