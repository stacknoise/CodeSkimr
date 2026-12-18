# 0252 – A Git source without a credential has no login

Status: accepted (by the product owner, 2026-12-18, with the card "Systemanmeldung ganz entfernen"). Changes blueprint 12.2 point 1.

## Context

A Git source without a stored credential ("None" in the New project window) left the login to the system's Git credential helper. On a machine whose Git manager holds a GitHub login, a private repository was therefore loaded although the user had chosen no login in CodeSkimr. The product owner found this surprising: what a project may read must be visible in CodeSkimr, in the project's own login choice.

## Decision

- A source without a credential has no login at all. The connection answers every request for a login with "nothing", so the system's credential helper is never asked. This holds for the clone and for the update of an existing copy.
- A remote that needs a login answers such a source with `SRC-401`. A public repository still loads.
- The login choice reads "None (public repository only)" / "Keine (nur öffentliches Repository)".
- Blueprint 12.2 point 1 is adjusted. SSH sources are not touched by this decision.

## Consequences

- Projects that relied on the system login fail with `SRC-401` at the next scan. The fix is a stored credential (`codeskimr credential`, or "Sign in with GitHub or GitLab" in the settings) chosen for the project.
- The test `helper` now checks that the helper is asked neither with nor without a credential; `login` checks that a source without a credential fails with `SRC-401` although the store holds one.
