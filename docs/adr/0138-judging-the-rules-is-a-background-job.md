# 0138 – Judging the rules is a job of the list of background processes

Status: accepted (request of the product owner of 2026-11-30: reading the rules of a large project takes long and must show in the list of background processes, like the other long calls). Amends ADR 0123.

## Context

`rules.show` judges the rules of a project against every certain reference of its newest scan. On a large project (the Visual Studio Code sources) that is a walk over millions of references, and the screen "Rules" showed nothing while it ran: its buttons were off without a reason. ADR 0123 lists the kinds of a job (`scan`, `level2`, `stats`, `export`) and says that a command that takes long reports itself through a handle. The judgement of the rules is such a command and has no kind.

## Options

1. Leave it to the hint "Still loading" on the screen. Rejected: other windows and the panel stay blind, and the principle of ADR 0123 is one list for everything that takes time.
2. Report the judgement with the kind `stats`. Rejected: the panel names the kind and offers "retry" by kind; a wrong kind misleads.
3. A new kind `rules`, reported like statistics. Chosen.

## Decision

`JobKind` gets the member `Rules` (label `rules`). `rules.show` opens a row for the project when it starts and closes it with the result. The walk has no loop that can look at a stop, so the row is not cancelable (`cancelable` false); no progress is reported (`total` stays 0, the panel draws the running bar). A judgement that ended well and fast is not kept, like statistics and export (`JOB_QUICK_MS`); a failed or slow one stays. The panel names the kind "Check rules" and "retry" opens the screen "Rules" of the project.

The wire vocabulary of `jobs.list` and `job_changed` (`kind`) widens by `rules`; `docs/server.md` says so.

## Consequences

- The list shows a long judgement of the rules, in every window.
- No new command, no new error code, no new dependency. The judgement itself is unchanged; without any rule to judge it no longer walks the references at all (a separate fix).
- A judgement cannot be stopped from the list; if it should be, the walk needs a place to ask for the stop first.
