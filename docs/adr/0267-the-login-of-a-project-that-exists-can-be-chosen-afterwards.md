# 0267 – The login of a project that exists can be chosen afterwards

Status: accepted (the product owner asked for it on 2026-12-21 with "Ja bitte" and "Das soll über einen Button und ein Popup möglich sein"). Label `security-sensitive`. Follows up ADR 0253 (a Git source without a credential has no login).

## Context

Since ADR 0253 a Git project without a credential loads public repositories only, and a private repository fails with `SRC-401`. The credential is chosen once, in the window "New project". A project that was added without one (or before ADR 0253, relying on the system login) had no way to get one: the interface offered no change, and the console only sets a credential when a project is added. The user had to remove the project and add it again, which also throws away its scans, layers and notes.

## Decision

- A new command `projects.set_credential` (permission: register projects, like `projects.add`) takes a project id and the optional name of a stored credential. No name, `null` and an empty name mean "no login". Only the name is stored in the project file; the secret stays in the keystore and never passes through this command.
- The command lives in `crates/screens` (ADR 0213) over the ports `ProjectLogins`, `ProjectGroups` and `ScanLocks`; the storage adapter implements `ProjectLogins`.
- The same checks as for a new project: the installation token and the names that end in `.refresh` are refused (`API-101`), because a project must never send them to a Git server. A folder project is refused with `PRJ-101`, an unknown project with `PRJ-201`.
- The credential is not part of the identity of a source (kind, address, branch), so nothing else changes: id, name, scans, layers and the clone stay as they are.
- The sub projects of a main project share its source and its credential (ADR 0256). The command therefore works on the main project and writes the same credential into all its sub projects in the same call; for a sub project alone it answers `PRJ-110`.
- While a scan of the project or of one of its sub projects runs, the command is refused with `PRJ-302`: it takes the scan lock of each of them, because a scan loads the project row and writes it back and would undo the change. The popup greys "Save" out meanwhile.
- The project files are separate databases, so the main project and its sub projects are written one after the other, not in one transaction. If a write fails midway the logins differ until the call is repeated; the same call heals it. This is a known limit.
- `projects.list` names the credential of a Git project (`credential`, a name, never a secret) so that the page can show it.
- The project page (tab "Overview") gets the card "Login" for a Git project that is no sub project: the current name and the button "Choose login". The button opens a popup with a dropdown of the stored logins and "None (public repository only)", a way to the settings (tab "Access") where a login is made, and "Save". Saving is off while a scan of the project runs.
- Existing names are offered as in the window "New project" (names that a project uses plus the ones stored in this browser); an unknown name is not checked against the keystore, as it is not for a new project. A login that does not exist fails at the next scan with `SRC-401`.

## Consequences

- A project that failed with `SRC-401` can be repaired in place.
- No new error code and no new dependency. The command is a REST command like `projects.rename` and no MCP tool.
- Security: the command takes a name and no secret, needs the right to register projects and the installation token, and has the same refusals as `projects.add`. Tests cover the refused names, a folder project, a sub project, a reader without the right, and the sub projects that follow their main project.
