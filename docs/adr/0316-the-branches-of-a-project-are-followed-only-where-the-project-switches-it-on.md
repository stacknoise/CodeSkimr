# 0316 – The branches of a project are followed only where the project switches it on

Status: accepted (the coordinator chose this on 2026-12-31 while the product owner was away; the product owner accepted it on 2026-12-31). Label `blueprint-change`, `security-sensitive`. Adds to ADR 0315 (work in progress) and follows the pattern of ADR 0295 (switches per project).

## Context

ADR 0315 switches the area "Work in progress" on for the whole program with `work.enabled` (default off). With it on, the timer of the program polls the remote of **every** Git project that has a clone, each with the credential of its project, every `work.poll_seconds`. A person who wants to watch the agents of one project then also sends a request every minute to the remotes of all the others, and a project that is only read, not worked on, is asked as well. The review of the timer (PR 2564) pointed this out; issue 2565 holds it.

## Decision

- **A project follows branches only if its own switch is on** (`work.follow`, default **off**), in addition to `work.enabled` for the whole program. Both must be on. With `work.enabled` off nothing runs, as before.
- The switch is a setting of the project kept in the database of the project like the MCP tool switches of ADR 0295 (table `instruction_state`, key `work:follow`, value `on` or `off`); no migration. It is **never read from the project file** (`.codeskimr.toml`), so a repository cannot switch on the polling of its own remote or of others.
- The timer asks the catalog for the projects with the switch on and a Git source, and ignores the others; a switch that cannot be read counts as off.
- Command `work.follow_get` and `work.follow_set` (console and REST), written to the log of changes of settings like the other switches. The settings page of the area shows the switch per project with the cost note of ADR 0315 (disk use, scans per hour) before it is switched on.
- **Right and channel.** `work.follow_set` needs the right `scan` (more than `read`), because the switch makes the program send requests to a remote with the credential of the project; `work.follow_get` needs `read`. The right does not tell a browser from a remote client (both hold `scan`), so the protection is the channel: both commands are commands of the HTTP command path of the interface and of the console, and **no MCP tool** (as with the switches of ADR 0295 for the app; the list of the MCP tools names neither). Whoever holds the installation token can set the switch, as for every other command with the right `scan`. Test: neither command is in the list of the MCP tools.
- **Switching off.** The works stay in the list with the phase they had, but nothing is polled, fetched or scanned for the project; their refs in the clone and their states are cleaned up as for ended works only when they end. `work.resume` of a project with the switch off answers `requested` false and leaves no signal.
- The way back after a refused login (`resume`, issue 2566) stays with the commands of ADR 0315, package 2.

## Consequences

- A person who switches the area on sees an empty list until a project is switched on; the page says so and links to the switch.
- One more read per project and round of the timer (a single key of the project database).
- ADR 0315 says that the timer polls all Git projects with a clone; with this ADR it polls only those with the switch on.
- Tests: a project with the switch off is never asked (counter at the test remote), the switch is not read from a project file, an unreadable switch counts as off, `work.follow_set` is refused for the right `read`, and neither command is an MCP tool.

## Not decided here

A switch per branch pattern, or per source of a project with several sources.
