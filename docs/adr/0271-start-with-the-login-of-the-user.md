# 0271 – The program can start with the login of the user

Status: accepted (Anton, 2026-12-22, request in the project thread "Autostart in den Einstellungen wählbar machen"; the details below are the reading of the requesting agent and can be changed in review)

## Context

On Windows and macOS CodeSkimr runs in the system tray (ADR 0067). The product owner wants to choose in the settings whether CodeSkimr starts with the system, so that the server and the tray icon are there after every login without a manual start.

## Decision

1. **A switch in the settings**, tab "Appearance", panel "Start with the system". It is **off by default**: nothing changes for anybody who does not switch it on. On a system without a tray (Linux) the switch is greyed out and says why.
2. **The state lives in the operating system**, not in a file of ours. The switch asks the system and writes to it, so an entry that the user removes in the Task Manager or the system settings shows as off in CodeSkimr as well, and no second source of truth can drift.
   - Windows: the value `CodeSkimr` in `HKCU\Software\Microsoft\Windows\CurrentVersion\Run`, written, read and deleted with the system's `reg.exe` (called by its full path below the Windows folder, without a console window; without the variable `SystemRoot` the call fails with `APP-608` instead of searching for the name). The registry API needs `unsafe`, which rule R-08 keeps out of the program, and a crate for it would be a new dependency for three calls.
   - macOS: the launch agent `~/Library/LaunchAgents/app.codeskimr.start.plist` with `RunAtLoad`. launchd reads it at the next login; the program does not call `launchctl`.
3. **The entry points at the program that is running** (`current_exe`) and passes `--autostart`. No command takes a path. The tray start (not only the start at login) looks at an entry that exists: if it names another program than the running one, because the program was moved or replaced, the entry is written again. A missing entry stays missing; the user switched it off. A program path that is not valid text is refused with `APP-608`. A `%` in the path would be read by Windows as an environment variable; such a path is rare and not handled.
4. **`--autostart` is the bare start without the browser.** It behaves like the tray copy of ADR 0067 but does not open the browser at the start; the menu entry *Open CodeSkimr* still does. A browser window that jumps up at every login would be the wrong surprise. The flag cannot be combined with `--console`; on a system without a tray it falls back to the console like the bare start does.
5. **Two commands:** `autostart.status` (permission `read`) answers `supported` and `enabled`; `autostart.set` (permission `manage`, input `enabled`) switches the entry and answers the same. Both are REST commands of the UI. Whoever holds the right `manage` and the token, also over REST, can switch the entry; the server listens on the loopback address only and the entry lies in the account of the user (`HKCU`, the home folder), so no right is raised.
6. **New error code `APP-608`** `autostart_failed`: the entry could not be read, written or removed, or the system has none. The setting of the system stays as it was.
7. **No new dependency, no `unsafe`.**

## Consequences

- The Windows part and the macOS part cannot run in the Linux CI. The text of the launch agent, the value of the `Run` entry and the file handling are unit tests that run everywhere; the calls of `reg.exe` and the real login are checked by hand on Windows and macOS.
- `reg.exe` is a process per call. The settings tab asks once when it opens, so this costs nothing noticeable.
- Blueprint 10.2 names `--autostart` and the error table gets `APP-608`.
