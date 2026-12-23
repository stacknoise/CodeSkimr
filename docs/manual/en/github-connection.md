# Connect GitHub

To let CodeSkimr read private repositories on GitHub, you sign in once with an OAuth app. You enter no password and store no client secret: CodeSkimr shows a short code, you approve it at GitHub, and the token goes to the keystore of your system. Public repositories need none of this.

## Create the OAuth app at GitHub

You do this once. The app belongs to your account or your organization and serves all your projects.

Create an **OAuth App**, not a **GitHub App**. Both sit next to each other in the developer settings but they differ: only the OAuth App knows the scope `repo`.

1. On github.com open your **Settings**, then **Developer settings** and **OAuth Apps**. For an organization the same path is in the settings of the organization.
2. Choose **New OAuth App**.
3. Enter a name, for example `CodeSkimr`, and any address as the homepage URL, for example `http://localhost`.
4. Under **Redirect URIs** one entry is required but not used. Enter `http://localhost` as the **Redirect URI** and leave "Allow wildcard matching" off.
5. Tick **Enable Device Flow**. Without it GitHub refuses the sign-in.
6. **Clear the tick at "Expire user access tokens".** GitHub sets it by default. With the tick the token expires after a short time, and renewing it needs a client secret at GitHub that CodeSkimr does not have. Without the tick the token is valid until you revoke it.
7. Register the app with "Register application".
8. Copy the **Client ID**. It is public and not a secret. You do not need a client secret and should not create one.

## Sign in with GitHub

![Signing in with GitHub or GitLab](../../screenshots/credential-login/ui-form-petrol.png)

The sign-in stores a token under a name of your choice, for example `work-github`. A project remembers only this name, never the token.

### How to open

- Interface: Settings, tab "Access", button "Sign in with GitHub or GitLab".
- Console: `codeskimr credential login work-github --provider github --client-id <Client ID>`

### Controls

- **Provider**: choose "GitHub". Leave the address empty; it is only for self-managed servers.
- **Name of the credentials**: choose freely. If the name exists, the sign-in replaces the old credentials.
- **Client ID of the OAuth app**: paste it from step 8 above.
- "Sign in" shows a code and a page. "Open page" takes you to GitHub, "Copy code" puts the code on the clipboard. Enter the code at GitHub and approve.
- A counter shows how long the code is still valid. "Continue in the background" closes the window; the sign-in still finishes and stays in the list "Sign-ins", where "Open window" shows it again. "Cancel" stores nothing.
- Afterwards, choose the name in the field **Login** of the window "New project", or scan on the console with `codeskimr scan https://github.com/org/private --credential work-github`. For a project that exists already, choose the name on the project page in the card **Login** with "Choose login".

### What you can read

| Question                                  | Answer                                                                                                                                                                                                                                    |
| ----------------------------------------- | ----------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------- |
| Is CodeSkimr still waiting for me?        | The state "waiting for approval" with code, page and time left. Then "Signed in", "Sign-in failed" or "Sign-in cancelled".                                                                                                                |
| Is the login stored?                      | "Signed in" names it. Projects pick it in the field "Login".                                                                                                                                                                              |
| Why did the sign-in fail?                 | The platform was not reachable, refused, or the code expired (`NET-601`).                                                                                                                                                                 |
| Where do the files of the repository lie? | As a shallow clone (one branch, newest state only) in `%LOCALAPPDATA%\codeskimr\git\`, in a folder named by a hash for each address and branch. `--data-dir` or `CODESKIMR_DATA_DIR` moves the data folder. A new scan updates the clone. |
| Which rights does the token have?         | The scope `repo`. GitHub has no smaller read scope for private repositories.                                                                                                                                                              |
| Does the token expire?                    | No, if "Expire user access tokens" is off. It lasts until you revoke it at GitHub or delete the app.                                                                                                                                      |

### Example

You want to scan `https://github.com/company/shop`, a private repository. At GitHub you create the app `CodeSkimr`, tick "Enable Device Flow" and copy the Client ID. In the settings you sign in as `work-github`, open the page, enter the code and approve. In the window "New project" you enter the address, choose `work-github` in the field "Login" and scan.

### Limits

- The token is good for everything your GitHub account may read with the scope `repo`, not for one repository only.
- If "Expire user access tokens" is on, the token expires and CodeSkimr cannot renew it at GitHub. Then clear the tick and sign in again.
- If your organization uses "OAuth App access restrictions", an owner has to approve the app once. Otherwise GitHub refuses the fetch (`SEC-401`).
- The token lives in the keystore of the computer that runs CodeSkimr. If the server runs on another computer, it applies there.
- CodeSkimr refuses more than four sign-ins at once and two with the same name.
- If you do not want to create an OAuth app, you can store a personal access token instead (`codeskimr credential set`, see [Sources and credentials](sources-and-credentials.md#store-a-token-or-password)).

## Problems

| Message                        | What happened                                            | What to do                                                                                |
| ------------------------------ | -------------------------------------------------------- | ----------------------------------------------------------------------------------------- |
| `NET-601`                      | the sign-in was not approved at GitHub in time           | repeat the sign-in and enter the code at once                                             |
| error from GitHub at the start | the device flow is not switched on for the app           | tick "Enable Device Flow" in the settings of the OAuth app                                |
| `SEC-401` after some time      | "Expire user access tokens" was on and the token expired | clear the tick in the settings of the app and sign in again                               |
| `SEC-401`                      | GitHub refused the token                                 | ask the organization to approve the app, or sign in again if the app or token was removed |
| `SEC-601`                      | no keystore available                                    | on Linux start a Secret Service, for example GNOME Keyring                                |

More codes are listed under [Error codes](errors.md). Logins for other servers and storing a token without OAuth are described in [Sources and credentials](sources-and-credentials.md).
