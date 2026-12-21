# Secrets adapter (`codeskimr_secrets`)

Implements blueprint section 12 for 1.0. Depends on `application`, `domain` and `codes` only; the MCP crate never uses it.

## What it does

| Part | Purpose |
|---|---|
| `CredentialStore` (port in `application`) | `with_credential` lends a `Credential` to a closure (loan pattern, 12.3), `store` and `delete` manage entries. Not `Clone`, `Debug` or `Serialize`; the texts are `SecretString` and wiped on drop. |
| `KeystoreCredentials<K: Keystore>` | The port on top of a keystore. Reads the entry right before each use, decodes it, lends it, wipes it. Every call reads again. |
| `OsKeystore` | Windows Credential Manager, macOS Keychain, Linux Secret Service through `keyring-core` and the native stores (ADR 0018). Entries are filed under the service name `codeskimr`, named by the `CredentialId`. |
| Stored form | user name, a zero byte, secret. A user name with a zero byte is refused. A damaged entry is `SEC-202`, distinct from a missing one (`SEC-201`). |

The database stores only the `CredentialId` (`projects.credential`). `SourceFetcher` lends the credential to the Git login (see `source-adapter.md`).

## Installation token of the local server

The token that protects state-changing requests to the local server (`csk_` plus 64 hex digits) is kept in the same credential store, under the name `installation-token`, and created at the first `codeskimr serve`. The server holds only its digest. See `docs/server.md` and ADR 0024.

## OAuth device flow (WP-73)

`DeviceFlow` (RFC 8628) signs in to GitHub or GitLab without a password: it asks the platform for a code, hands the page and the short code to the caller, polls the token endpoint (honouring `interval` and `slow_down`) and returns the token as a `Credential` for the store. `Provider` knows the endpoints and the minimal scope (GitHub `repo`, GitLab `read_repository`); `--host` replaces the public host for a self-managed installation. Rules: only HTTPS (plain HTTP only for `127.0.0.1`, for the tests), redirects are not followed (the device code would follow), the answers are limited to 64 KiB, nothing of the flow is logged and every failure is `NET-601` without a reason. The HTTP client is `reqwest` with the same TLS backend that `gix` already uses; the answers and the request body are wiped on our side, `reqwest` keeps its own copy for the duration of the request (residual risk, blueprint 15).

A source without a credential has no login: the system's Git credential helper is never asked (ADR 0253, it was the default before). A terminal prompt is always off.

## Token refresh (WP-76, #161)

A GitLab token from the device flow lives for two hours. `credential login` therefore keeps the refresh token the platform sends in a second keystore entry, named like the credential plus `.refresh`. The user field of that entry says where to renew (platform, application id, host); it holds no secret, the refresh token is the secret. Rules:

- Renewal happens in the composition root (`refresh.rs`): `RefreshingSource` wraps the Git fetcher. Only a clone that fails with `SEC-401` (credential rejected) triggers it, once per fetch: the refresh token is traded at the token endpoint (`grant_type=refresh_token`, public client, no client secret), both entries are stored (a rotated refresh token replaces the old one, a platform that sends none keeps it) and the fetch is repeated. If the platform refuses the refresh token, the first rejection stays the answer and nothing is changed.
- A credential without refresh entry (a pasted token) is never renewed.
- Entries ending in `.refresh` are not credentials a user manages or a project may name: `credentials.set`, `credentials.delete`, `credential set/delete`, `projects.add` refuse them and the store the fetcher sees lends nothing under such a name. Replacing a credential by hand (CLI or server) first removes its refresh entry and deleting removes both, so an old refresh token does not overwrite a new secret later. A refresh that is already running when the secret is replaced can still write its result once (residual risk).
- One refresh runs at a time per process (a rotated token dies on first use). If a rotated refresh token cannot be stored (keystore failure), the old one is spent: sign in again with `credential login`. The retried fetch sends the renewed access token to the address of the project, as every fetch with a credential does; a project cannot choose where the refresh token is sent, the platform comes from the stored entry. A cancelled fetch is not renewed.\n- Nothing of the exchange is logged; a failed refresh is `NET-601` without reason. The device flow from the UI is ADR 0124 (see below).

## Credentials in the server (WP-76)

The browser UI and other REST callers manage logins with three commands (blueprint 12.4; `docs/server.md`):

- `credentials.set` takes `id`, `user` and `secret` and stores them in the keystore of the system. The secret travels in this one request (it needs the installation token), is wrapped in a `SecretString` at once and is wiped after storing (the request body and the JSON value it came from are not wiped: residual risk, blueprint 15). The answer holds the name only. An empty name, user or secret and the name `installation-token` are refused with `API-101`; a body that does not parse is `API-101` as well and never echoes the value (checked over HTTP in the security suite).
- `credentials.delete` takes `id`; a missing credential is not an error.
- `projects.set_credential` (register_project, ADR 0267) takes a project id and the optional `credential`, the name of a stored login; none, `null` or an empty name takes the login away. Only the name is stored in the project file, never a secret. The installation token and the names ending in `.refresh` are refused with `API-101`, a folder project with `PRJ-101`, an unknown project with `PRJ-201`, a running scan of the project or of a sub project with `PRJ-302`, a sub project with `PRJ-110` (it uses the login of its main project, which passes it on to all its sub projects in the same call). `projects.list` names the login of a Git project as `credential`.
- `credentials.login_start`, `credentials.login_list` and `credentials.login_cancel` (ADR 0124) sign in with the device flow from the UI. `login_start` (register_project, token) takes `id`, `provider` (`github` or `gitlab`), `client_id` and an optional `host`; the host must be an `https://` address (no plain HTTP, not even to the loopback address; local and private HTTPS targets are not refused, as for a Git address of `projects.add`) and the name must not be `installation-token` or end in `.refresh`, else `API-101`. It runs the flow on a thread of the server, answers once the platform has given the code, and stores the token and the refresh entry itself (`refresh::save`, as the console does); a platform that gives no code is `NET-601`. The answer and the list (`login_list`, read_source, token) carry the state of each sign-in (`waiting`, `done`, `failed`, `cancelled`), the user code, the page and the seconds left while waiting, and the code `NET-601` after a failure; never a device code or a token. The page of the code must be an HTTPS address. One sign-in per name and at most four at once (`API-101`); `login_cancel` stops a waiting one (it stores nothing, even if the platform approves late) or forgets an ended one. The thread logs only the name and `done` or `failed`.
- `credentials.list` names the credentials that the Git projects name (not every entry of the keystore) and whether the keystore holds each (`stored`, through `CredentialStore::exists`, which decodes and lends nothing; the OS keystores answer it from the attributes of the entry, a store that cannot falls back to reading and wiping the bytes). It never shows a secret. Because the names tell which logins this machine holds, it needs the installation token and the right to read source text.
- `projects.add` takes `credential` for a Git source. The project row holds the name only.

The scanner and the commands share one credential store (`wiring::Secrets`). The fetcher of Git sources sees it through `wiring::ForRemotes`, which hides the installation token: a project row that names `installation-token` cannot make a clone send it to a remote (`SEC-201`).

## Errors

`SEC-201` not found, `SEC-202` entry damaged, `SEC-401` rejected, `SEC-402` access denied, `SEC-601` keystore unavailable. Keystore errors are mapped by variant and dropped unread, because some of them carry the bytes of the entry.

## Limits of this package

- Memory hardening (12.4): the packed bytes of a credential lie in `LockedBytes`, a block of its own pages (`memsec::malloc_sized`, locked with `mlock` / `VirtualLock`, wiped and unlocked on drop), so freeing one buffer never unlocks another. A refused lock is `SEC-901`. A test measures `VmLck` of `/proc/self/status` (Linux). **Not covered:** the decoded `SecretString`s (user, secret) and the copy that the OS keystore library returns live on the normal heap; they are wiped on drop but may be swapped out while in use. `gix` needs plain `String`s for a login, so this stays a residual risk (blueprint 15). It is tracked in issue #298.
- Core dumps: at program start `disable_core_dumps` sets the core limit to 0 and `PR_SET_DUMPABLE` to 0 (Linux, macOS: limit only) and returns `Off`. On Windows `SetErrorMode` only switches off the error dialog and report; a machine-wide `LocalDumps` policy can still write a dump, so the result is `Partly` and logged at debug level. All `unsafe` lives in `crates/adapters/secrets/src/memory.rs`.
- CI lists every use of `expose_secret` and `expose_user` in product code, as a method call, as a path call (`Credential::expose_secret(&x)`) or as a function reference (`.map(Credential::expose_secret)`) (`tools/ci/check_expose_secret.py`, job `architecture`); a new call needs an entry in `tools/ci/expose-secret-approved.toml`, which the reviewer approves.
- Libraries copy secrets: `gix` receives the user and the password as plain `String`s for one request (residual risk of blueprint 15, "OS and library copies").
- The server and the UI still have no endpoint or form to create a credential (issue #53, second half). The CLI commands are described in `docs/cli.md`.
- A secret from standard input is limited to 64 KiB. The read buffer of the standard input and the terminal library are copies the program cannot wipe (blueprint 15, library copies).
- The token of the device flow is stored as it is. GitHub tokens of an OAuth app do not expire; GitLab tokens do after two hours, and refreshing them is not built, so a GitLab token has to be created again by `credential login`.

- First start: the installation token is created while the program holds an exclusive lock on `token.lock` in the data folder (`fs4`), so two programs that start together end with one token (issue #269). The wait for the lock ends after 10 seconds with an error instead of blocking the start for ever. A keystore without compare-and-set needs this lock.
- Without a keystore (headless Linux without a Secret Service) there is no file fallback (ADR 0045, blueprint 12.2): `SEC-601` names the cause and the remedy and nothing else. Start `gnome-keyring` or `KeePassXC` as a Secret Service; headless use without one waits for the team server vault (12.5).
- `crates/adapters/secrets/tests/os_keystore.rs` runs the store against the real keystore (round trip, replace, delete, errors without the secret). It runs only with `CODESKIMR_REAL_KEYSTORE=1` (any other value skips it), and every entry it creates is removed when a test ends, also after a failure; CI sets it on Linux (`gnome-keyring` in `dbus-run-session`), macOS and Windows, so a missing service fails there. Locally without a keystore service run `cargo test` as usual: the tests return at once.
