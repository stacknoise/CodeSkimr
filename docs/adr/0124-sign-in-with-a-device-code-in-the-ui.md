# 0124 – Sign in to GitHub and GitLab with a device code in the UI

Status: accepted (card of the product owner on 2026-11-29: gap "Anmelde-Zugang (C)" and "Variante A" of mock 46; follow-up of ADR 0092; label `security-sensitive`)

## Context

ADR 0092 says that what the console can do, the UI can do. `codeskimr credential login` signs in to GitHub or GitLab with the OAuth device flow (blueprint 12.2, issue #53): it prints a page and a short code, waits until the user has approved in the browser and stores the token and its refresh token in the keystore. The UI can only store a token that the user pasted (`credentials.set`).

The flow blocks until the user has approved, which can take minutes. A request of the UI cannot wait that long, and the code must be shown while the program waits.

## Options

1. **A dialog on the tab "Access" (variant A of mock 46).** A form, then a window with the code and the page, then the result. The sign-in goes on in the background if the window is closed.
2. **A card with three steps on the tab (variant B).** The same inputs, the card stays on the page.
3. **Console only.** Nothing changes; the principle of ADR 0092 stays unmet.

## Decision

Option 1.

1. **A sign-in is a thread of the server, not a request.** `LoginJobs` (in `crates/app/src/login_jobs.rs`) runs `DeviceFlow::sign_in_until` on its own thread. The start answers as soon as the platform has given the code, the page asks for the state, and the thread stores the token itself. The flow gets one new parameter, `cancelled`, which is asked before every poll; the console command is unchanged.
2. **Commands.** `credentials.login_start` (permission `register_project`, like `credentials.set`; input `id`, `provider` `github` or `gitlab`, `client_id`, optional `host`), `credentials.login_list` (permission `read_source`, read only, no input) and `credentials.login_cancel` (permission `register_project`, input `id`). All need the token. The list gives per sign-in `id`, `state` (`waiting`, `done`, `failed`, `cancelled`), and while waiting `user_code`, `verification_uri` and `remaining_secs`; after a failure `error` is the code `NET-601`. The cancel stops a waiting sign-in and forgets an ended one.
3. **What is shown and what is not.** The user code and the page are meant for the eyes of the user (they are useless without the approval in the user's own account) and are shown. The device code, the access token and the refresh token never leave the flow: they are not part of a state, an answer, an event or a log line. The token goes from the flow into the keystore through `refresh::save`, the same function the console uses, so the refresh entry and its link are written the same way.
4. **Input rules.** The name is checked like `credentials.set` (the reserved names, `installation-token` and `*.refresh`, are `API-101`). The client id must not be empty. An address (`host`) must start with `https://`; unlike the console, the UI does not accept plain HTTP, not even to the loopback address, which the tests of the flow use. An HTTPS address to a local or private target (`https://localhost`, `https://10.0.0.5`) is not refused: it needs a valid certificate and only an answer in the format of the device flow is read, and the caller holds the token. This is the same reach as `projects.add` with a Git address; a ban on such targets would need its own decision. An invalid input is `API-101` and sends nothing. A platform that gives no code is `NET-601`. The page of the code, which the platform sends, must pass the same address check as the endpoints (HTTPS, no user info), so it is never a `javascript:` address (it is not tied to the host of the flow: for an own server the user chose the host, and the platform may name another HTTPS page); the page shows it as a link only if it starts with `https://` and opens it with `rel="noopener noreferrer"`.
5. **Limits.** One sign-in per name at a time and at most four waiting at once (`API-101` otherwise); a code lives as long as the platform says, at most the lifetime the flow accepts. An ended sign-in stays in the list until the user closes it, so a window that was closed does not lose the result. A cancel wins over a late approval: the thread checks and writes under the lock of the list, so a cancelled sign-in stores nothing. A sign-in that is replaced or forgotten while its thread still runs cannot change the new one (every run has a generation number).
6. **Remote use.** The sign-in is a server action like `credentials.set`: whoever holds the token can start it. The server contacts the platform (public host or the given HTTPS host) and nothing else. A server for a team has to know that the stored token belongs to the machine of the server, as for `credentials.set`.
7. **The page.** The tab "Access" gets the button "Sign in with GitHub or GitLab" and a list "Sign-ins" with the state and "Open window" and "Cancel" or "Remove". The dialog follows mock 46 variant A: provider, name, client id and optional address; then the code with "Open page" and "Copy code", the state "waiting for approval" with the time left and the note that the token only goes to the keystore; then "Signed in", "Sign-in failed" or "Sign-in cancelled". "Continue in the background" closes the window and the sign-in goes on; the name of a finished sign-in is added to the names the form of a project offers.

## Consequences

- Gap C of ADR 0092 is closed; `scan --watch` and the console scans (gaps D and F) stay with ADR 0120.
- `credentials.login_*` is no MCP tool: an agent does not sign in for the user.
- Tests: the flow against a scripted platform (approved, pending, denied, cancelled, no code, one sign-in per name, no token in any state), the commands (refused inputs, reserved names), the token requirement over HTTP in the security suite, the dialog (vitest) and the screens in three themes (e2e).
- The reviewer of this change is the security agent (label `security-sensitive`).
