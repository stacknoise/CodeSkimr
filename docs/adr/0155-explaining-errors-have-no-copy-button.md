# 0155 – Errors that only explain have no "Copy details" button

Status: proposed (label `blueprint-change`)

## Context

Blueprint 11.5 says that every error in the UI shows its code and the button "Copy details". On the screen "Change" the code `CMP-301` (the two scans used different naming rules) is not a fault that needs a report: the message already says what to do, a full scan. Since release 1.1.0-rc.10 (naming rules revision 8) the code appears more often, and the button there is noise.

## Decision

1. An error that only explains what the user can do next is marked in the shared UI constant `EXPLAINING_CODES`. It shows its code in small monospace type, but no button "Copy details". All other errors keep the button.
2. `CMP-301` is the first explaining code. Where it is shown on the screen "Change", the note offers the button "Start full scan" (the full scan of the project, like "Full scan" on the project page). The button is greyed out with the reason while a scan of the project runs.
3. A new code joins the list only by a change of the constant in a pull request that names the reason.

## Consequences

Blueprint 11.5 (table "Where the code appears") and `docs/ui.md` name the exception. The manual (errors) says so as well. No change to REST, CLI, MCP or logs.
