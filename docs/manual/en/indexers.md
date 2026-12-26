# Language indexers (level 2)

Level 2 makes usages **exact**: instead of guessing which `Save()` a call means, CodeSkimr takes the answer of the language's own tool, which knows the types, and marks those usages **verified**. This chapter explains what you install, how you switch it on and what happens when you scan.

> **State:** level 2 is built for C#, TypeScript, JavaScript, Python, Rust, Java, Kotlin, PHP and Go and is **off by default**.

The measurements on public sample projects (150 symbols each) show how far "verified" can be trusted today:

| Language   | Precision | Recall | Note                                                                                                                              |
| ---------- | --------- | ------ | --------------------------------------------------------------------------------------------------------------------------------- |
| Rust, Java | 100 %     | 100 %  |                                                                                                                                   |
| TypeScript | 99 %      | 99 %   | import lines count as usages neither for us nor in the comparison                                                                 |
| Python     | 67 %      | 99 %   | finds 99 % of the usages but lists extra hits for fields                                                                          |
| C#         |           | 34 %   | level 2 misses most usages that level 1 finds (a known problem of the C# indexer `scip-dotnet` with overloaded extension methods) |

Languages below 99 % are approximations. "Verified" means: this usage is exact. It does **not** mean the list is complete, so a verified list can still lack usages.

In short: without a language indexer CodeSkimr guesses for names that occur more than once and shows such hits as "presumed". With an indexer it asks the tool of the language, and the hit is "verified".

## Example

Your project has two methods `Save`. Without an indexer `find_usages` shows calls of `x.Save()` as presumed. With the indexer of the language switched on, every call stands at the right `Save`, with the chip "Verified".

## Why

Without type information, finding the usages of a name is guesswork. CodeSkimr therefore imports the result of a compiler-grade indexer (a SCIP index) instead of rebuilding a compiler. For every file that the index covers, its references replace the guesses and are marked **verified**. Files without an index keep the name-based result, marked **unchecked** ([Usages](usages.md#certainty-verified-unchecked-presumed)).

## You install the indexers, CodeSkimr checks them

CodeSkimr **never downloads or installs** an indexer and never runs a package from the network (no `npx`). You install the indexer for each language you use, the way you install the compiler. The reason: an indexer needs your project's own dependencies and a matching SDK anyway (package restore, `node_modules`, a Python environment, the Gradle or Maven build), and only you can provide those.

| Language               | Indexer                                                                                                                                                              | Also needed                                                                                      |
| ---------------------- | -------------------------------------------------------------------------------------------------------------------------------------------------------------------- | ------------------------------------------------------------------------------------------------ |
| C#                     | `scip-dotnet` (`dotnet tool install --global scip-dotnet`)                                                                                                           | the .NET SDK the project asks for (`global.json`), restored packages                             |
| TypeScript, JavaScript | `scip-typescript` (`npm install --global @sourcegraph/scip-typescript`)                                                                                              | Node.js (`.nvmrc`), installed `node_modules`                                                     |
| Python                 | `scip-python` (`npm install --global @sourcegraph/scip-python`)                                                                                                      | Node.js, the Python environment of the project                                                   |
| Rust                   | `rust-analyzer` (`rustup component add rust-analyzer`)                                                                                                               | Cargo and the toolchain the project asks for (`rust-toolchain.toml`)                             |
| Java, Kotlin           | `scip-java` (see its installation guide)                                                                                                                             | a JDK, the Maven or Gradle build of the project                                                  |
| Go                     | `scip-go` (`go install github.com/scip-code/scip-go/cmd/scip-go@v0.2.10`)                                                                                            | Go 1.24 or newer, the modules of the project downloaded (`go mod download`)                      |
| PHP                    | `scip-php` (version 0.0.2: `git clone` it, `composer install --no-dev` in it, and put its `bin/scip-php` on the `PATH`; CodeSkimr runs it with its own small script) | PHP 8.2 or newer, Composer, and a project with `composer.lock` and an installed `vendor/` folder |
| ABAP                   | `abaplint` (`npm install --global --ignore-scripts @abaplint/core@2.120.149`; CodeSkimr runs it with its own small script)                                           | Node.js 22.13 or newer; nothing of the project is built or restored                              |

R, Ruby and Swift (basic tier) have no level 2; their usages stay unchecked. C and C++ use `scip-clang` and run only in the container (setting `level2.runtime = "container"`, a Linux image of CodeSkimr, no network): the project needs a `compile_commands.json` in its root or in `build/` (CMake: `-DCMAKE_EXPORT_COMPILE_COMMANDS=ON`). CodeSkimr checks this file strictly before the run and refuses unknown or dangerous compiler options (error RES-602); `scip-clang` never runs in the native mode. For C and C++ level 2 delivers usages, no new symbols. For Go, CodeSkimr never fetches modules itself: run `go mod download` in the project first. Go builds the packages of the project, with cgo this also runs C compilers and `pkg-config` with your rights and without any network restriction, so confirm level 2 for Go only for projects you trust. CodeSkimr uses the Go installed on your computer and never the newer toolchain that a `go.mod` may name, and Go loads no module from the network (a missing module or a Go that is too old is an error, so run `go mod download` first). A `go.work` file can include folders outside the project; Go reads their source too. Packages and package-level variables are not symbols in CodeSkimr's Go support, so usages of them stay as the first level judged them. In the native mode, scip-php loads the `vendor/autoload.php` of the project, which runs PHP code of the project with your rights and without any network restriction, so confirm level 2 for PHP only for projects you trust; CodeSkimr never runs `composer` itself, so run `composer install` first (a project without `composer.lock` or `vendor/` is reported as not prepared, and level 1 stays). scip-php writes a temporary `index.scip` into the project folder, which the script moves away at once; a project that already has such a file is not indexed. ABAP runs abaplint, which reads the files and runs no code of the project; Node.js starts with its permission model (read the project, write the index, no child process), but the network is not restricted. Every indexer has a minimum version, which the check below reports.

The indexer is found on the `PATH` of your user. Folders inside the project are dropped from the `PATH`, so a repository cannot plant its own `dotnet` or `node`. A virtual environment inside the project (`.venv`) is therefore **not** found for `scip-python`: activate it outside the project or install the tools globally.

A `scip-java` built with `cs bootstrap --standalone` always reports `0.0.0-SNAPSHOT` for `--version`. CodeSkimr then reads the version from the jar names inside the launcher (the file without an extension next to `scip-java.bat`, such as `scip-java-0.14.2.jar`); the file is only read, never started.

## What CodeSkimr shows you: the tool check

![The report of the last stage 2 run and the tool check](../../screenshots/level2-scan/scan-report-petrol.png)

Whenever a project is loaded (added, fully scanned, reopened), CodeSkimr checks per language whether the indexer and its toolchain are there and fit. Nothing is installed and no project code runs. The result is stored with the project and shown:

- in the **Projects screen**: a warning with every missing tool, why it is needed and how to install it, the languages that are ready, a button "Check again", and a pill "N tools missing" in the table;
- in the summary of `codeskimr scan` (and in `--json` as `tools`);
- over MCP with the tool `get_project`.

A tool has one of these states:

| State             | Meaning                                                                                                                                                                         |
| ----------------- | ------------------------------------------------------------------------------------------------------------------------------------------------------------------------------- |
| `ready`           | ready                                                                                                                                                                           |
| `missing`         | not on the `PATH`                                                                                                                                                               |
| `not_runnable`    | found, but its version command fails, as with the `rustup` shim of a component that was never added, or an indexer that crashes on start; the panel shows the line of its error |
| `too_old`         | below the minimum version or the version the project asks for in `global.json`, `.nvmrc` or `rust-toolchain.toml`                                                               |
| `too_new`         | newer than the `rollForward` rule in `global.json` lets through, for example SDK 9 although the project names 8.0 and allows nothing above it                                   |
| `not_tested`      | newer or other than the version the program was checked with (abaplint): it is used as it is, the panel only tells you that the version was not checked                          |
| `version_unknown` | it ran but no version could be read                                                                                                                                             |

A missing tool **never stops a scan**: you get level 1, marked unchecked. A quick re-scan after a file change does not repeat the check.

## Switching it on

Running an indexer runs the build tools of your project, which is project code. So it is opt-in, in two steps, and only you, the local owner, can do them:

1. **Enable it** in your user configuration (`config.toml`):

   ```toml
   [level2]
   enabled = true
   ```

2. **Confirm it once per project:**

   ```
   codeskimr level2 confirm <project>
   ```

   `<project>` is the project id or the folder or Git address it was scanned from. The command needs a terminal. It prints what level 2 runs and with which rights (it can read what you can read and use the network, there is no sandbox), shows the name, location and branch of the project, and starts only if you type the **name of the project**. A Git address resolves only the default branch of that repository; for a project at another branch use its id. Without a terminal it fails with `SEC-403`.

   `codeskimr level2 revoke <project>` forbids it again at once.

**From the Projects screen.** If the switch in step 1 is on, the Projects screen shows the state of level 2 per project (`on`, `off`, `not enabled`) and a switch.

- **Switch on** asks the program to open a console window that runs `codeskimr level2 confirm` for this project (Windows and macOS). **You still type the name of the project in that window: the browser never gives the consent.** The window says that it was opened by the page in your browser; if you did not click, close it. The screen waits and shows the new state when you have confirmed.
- On Linux, in a remote session, or if the window cannot be opened, the screen shows the command to copy into a terminal.
- **Switching off** uses the same switch: it asks once, then takes the confirmation back at once, without a terminal. Results that level 2 already checked stay until the next scan, which then runs level 1 only.
- If step 1 is missing, the screen says so and shows the two lines for `config.toml` in the data folder. CodeSkimr never changes that file itself.
- After a window was opened there is a pause of `level2.confirm_window_cooldown_seconds` (default 30) before another one opens (`API-504`). During that time the switch is greyed out and its tooltip names the wait.
- Only the switch switches on; there is no second "Switch on" button. The screen asks for the state every `ui.level2_poll_seconds` (2) for at most `ui.level2_poll_max_seconds` (300).

The confirmation is bound to the project's name, location and branch, **not to a commit**: if the project is pointed at another folder or repository, it is unconfirmed again, but a `git pull` at the same place stays confirmed. If you switch a project to another source and later back, the old confirmation (and the choice of engine and the release of the root daemon) no longer holds: you confirm again, because foreign code was in the project in between. Confirmations that exist already stay valid. A `level2` setting in the project's own `.codeskimr.toml` is **ignored**, so a repository you scan cannot switch on running its own build scripts or raise a limit.

## When it runs

**`codeskimr scan`** runs level 2 after level 1 is stored: for each language with an indexer it checks permission and tools, runs the indexer, imports the index and replaces the references per file. It prints one line per language, for example "Level 2: C# checked (120 files)" or "Level 2: C# skipped (not enabled and confirmed for this project)".

- Other reasons for "skipped": indexer or toolchain missing or too old, every file changed since the scan, scan cancelled, failed with an error code.
- If only some files changed since the scan, the same line says so and they stay at level 1.
- If the index knows symbols in folders that the scan skips, a second line says how many uses of them were set aside ("uses of code in folders the scan skips, not counted"). They are not held against the index.
- For C# the build tool of the indexer writes into the folders `obj` and `bin` next to the project files. For every language that level 2 checked, the summary names the folders the build tool writes into ("the build tool of csharp writes into these folders of the project: obj, bin"). `--json` has them as `build_folders` in the entry of the language.
- With `--json` a skipped language has `reason` as an object: `reason.code` is the stable code (`not_permitted`, `not_confirmed`, `unavailable`, `no_project_file`, `stale`, `cancelled` or `failed`), `reason.params` holds what the text names (for `failed` the error code as `code`), and `reason.text` is the sentence of the console in the language of the command. Before version 1.1 `reason` was the bare code as text; a script that compared it must now compare `reason.code`.
- Watch mode (`--watch`) runs level 2 with its **first** scan only; later re-scans are level 1.
  **Scans over MCP never run level 2**, even after you confirmed it. A scan or rescan in the browser runs level 2 after level 1 in the background, but only for a project you confirmed in the terminal and only if the switch is on; "Level 1 only" skips it. The browser cannot confirm anything.

- Only one run goes on at a time (`level2.max_parallel_runs`, 1 to 8).
- After a run the same project waits 60 seconds before the browser starts another (`level2.ui_cooldown_seconds`, at least 10).
- Both values are set in your user configuration only. The switch `[level2] enabled` must be on there; a confirmation alone does not start a run from the browser.
- If you close the program, a running level 2 is cancelled; it waits up to five seconds for the indexer to stop. Cancel stops the indexer and keeps level 1.
- Level 1 is complete and usable before level 2 starts; the browser and MCP do not wait for the indexers.

Whatever goes wrong, the scan has finished and level 1 stays. A failing indexer, a timeout, a corrupt index or too low a mapping are reported per language and never break the scan.

## Limits

Every run is limited; an indexer that exceeds a limit is stopped together with all its child processes and level 1 stays. The values are in section `[level2]` of the settings (you can set them in your user configuration, see [Parameters](parameters.md)):

| Setting                                                                                                                           | Default | Error                        |
| --------------------------------------------------------------------------------------------------------------------------------- | ------- | ---------------------------- |
| `timeout_seconds`                                                                                                                 | 900     | `RES-502`                    |
| `max_memory_mb` (whole process tree)                                                                                              | 4096    | `RES-504`                    |
| `indexer_memory_mb.<indexer>` (memory limit of one indexer, in section `[level2.indexer_memory_mb]`; `0` follows `max_memory_mb`) | 0       | `RES-504`                    |
| `max_output_bytes` (console and files)                                                                                            | 512 MiB | `RES-503`                    |
| `max_index_bytes` (largest index that is read)                                                                                    | 256 MiB | `RES-501`                    |
| `min_mapped` (share of project occurrences that must map)                                                                         | 0.5     | `RES-302`                    |
| `min_project_uses` (fewest uses of project symbols for level 2 to give a verdict; 0 turns it off)                                 | 20      | `RES-305` (a hint, no error) |
| `min_language_share` (smallest share of the lines of code of the project from which a failed import counts as an error; 0 turns it off) | 0.05 | `RES-305` (a hint, no error) |
| `max_created_symbols` (most symbols that level 2 creates itself, e.g. types a macro generates)                                    | 100000  | `RES-303`                    |

A large TypeScript project needs far more memory than the other indexers. So you can give one indexer a limit of its own by its name (`rust-analyzer`, `scip-dotnet`, `scip-go`, `scip-java`, `scip-php`, `scip-python`, `scip-typescript`; TypeScript, JavaScript and TSX share `scip-typescript`, Java and Kotlin share `scip-java`), for example in your user configuration:

```toml
[level2.indexer_memory_mb]
scip-typescript = 12288
```

For Node.js (`scip-typescript`) the limit also sets the heap of the process (three quarters of it: 8,192 MB gives a heap of 6,144 MB).

- A name that is not in the list is refused when the configuration is read, so a typo does not go unnoticed.
- You can also set the limit in the app: **Settings → Analysis → Memory per indexer**. A value saved there counts from the next scan (a scan that is running keeps its value), wins over the user configuration and loses against a `--set` flag. The table of effective settings names it with the origin "Saved in the app".
- The limit may not exceed 1,048,576 MB.
- If a value in the app (also `scan.max_memory_mb` and `level2.max_memory_mb` in the dialog of the parameters) is higher than the installed memory of the computer, a note warns about it (mostly a typing error with one zero too many). Saving is still possible.

The indexer gets a cleared environment with an allow list (no token or secret of CodeSkimr reaches it), runs in its own process group, and its output is redacted before it is logged. **The network is not blocked**, because restoring packages needs it; this is the main residual risk and the reason for the confirmation.

## Rust: code for the other operating system

Rust code can apply to one system only, such as `#[cfg(unix)]` or `#[cfg(windows)]` in front of a function, a module or a test. rust-analyzer reads one system per run and leaves out the code of the other. So that these places do not stay ambiguous, CodeSkimr starts a second run for the other system after the first one: for Linux on Windows, for Windows on Linux and macOS. The second run only adds: what the first run checked stays, and it creates no symbols.

- It needs no setup, but time: the run time of the Rust check roughly doubles.
- If it fails, the log says so (`level2_second_run_failed`). The result of the first run stays, and the scan counts as checked.
- The other system is a Rust analysis setting (the target of the other system is not installed). Nothing is built for it.

## TypeScript and JavaScript: files outside every tsconfig.json

TypeScript runs where the `tsconfig.json` is. Scripts that no `tsconfig.json` lists (Node scripts under `tools/`, `.mjs` and `.cjs`) were not part of any run, so level 2 checked no JavaScript file. After the runs of the folders, CodeSkimr now starts one more run over the files that hold no reference checked by level 2, with a configuration that it writes for exactly these files.

- It needs no setup and costs a few seconds, only in a project that has such files.
- If it fails, the log says so (`level2_rest_run_failed`). The result of the first runs stays.

## Rust: libraries and members of trait implementations

Rust names every function and type of a library behind a module (`process/` for `std::process::id()`). CodeSkimr takes a project symbol of the same name for the same symbol only if one of those modules also holds the project symbol, so `std::process::id()` is no use of a function `id` of your project. Members of trait implementations that a macro writes, and associated types (`type Output = ...`), count as uses of the member of the trait. The dialog of the ambiguous places says that level 2 did not narrow them down, which also happens when the language was not checked.

## Projects with several workspaces

Some indexers need a project file in their working folder (`Cargo.toml` for rust-analyzer, a solution or `.csproj` for scip-dotnet, `pom.xml` or `build.gradle` for scip-java). If it is missing, the language is shown as skipped and not applicable, not as failed: Java or Kotlin files that only serve as test material, without a Maven or Gradle build, are no error.

- If the project folder or a folder above it holds one, the indexer runs once there.
- If not, CodeSkimr looks for the outermost folders below the project folder that hold one and have source files of that language (a Cargo workspace in `cli/`, a solution in a subfolder) and runs the indexer once in each. The run reports the sum.
- If one workspace fails, the others still count. The files of the failed one keep level 1, and the report says how many workspaces did not run through. A workspace that a cancel interrupted, and those after it, count as well.

## After a change

An index counts for a file only while its content is the one at indexing time. After a run CodeSkimr compares the files with the disk again; files you changed in the meantime keep level 1 and are reported as changed. A file you edit later falls back to level 1 (unchecked) until level 2 runs again, with the next `codeskimr scan`.

## Containers (optional, per project)

Level 2 can run in a container instead of on your machine. The global setting `level2.runtime` only turns it on (`native` is the default); for now only C and C++ name a container image (`scip-clang`), all other languages keep running on your machine. The engine and the release of a root daemon are chosen **per project**:

- `codeskimr level2 container <project> docker|podman|none` chooses the engine for the project, or forgets the choice with `none`. Without a choice no container run starts.
- `codeskimr level2 container-root <project>` releases a daemon that runs as root (the usual Docker Engine). It needs a terminal, prints a warning and starts only if you type the name of the project. `--withdraw` takes the release back at once. Rootless Docker, rootless Podman and Docker Desktop need no release.

**Why the engine, the root daemon and the confirmation can only be changed in the console.** Level 2 starts programs on your computer, with your rights; the choice of the engine and above all the release of a root daemon decide what runs and with which rights. A web page, including the one of CodeSkimr, cannot tell safely whether you click or whether another program or a foreign page in the browser clicks in your name. That is why the browser never gives these decisions: they are made in a terminal, where you run a command on purpose and, for the release, type the name of the project yourself. In the projects view, the **Copy command** button puts the matching command on your clipboard; for the engine, type `docker`, `podman` or `none` after it. Switching off is harmless (it only takes something back) and therefore also works in the browser.

The choice and the release are bound to the source, location and branch of the project and end when the project is pointed elsewhere. A pack that needs hosts (to fetch packages, for example) gets no direct network connection: the container sits in an internal network without a route out, and a small proxy container, started for the run only, forwards connections to the hosts the pack names and to no others. A refused target is written to the log. Without hosts the container has no network at all.

## Errors

`RES-201` indexer or toolchain missing or too old, `RES-501` index too large, `RES-502` timeout, `RES-503` output too large, `RES-504` memory limit, `RES-601` the indexer could not be started or failed, `RES-602` the compilation database of a C or C++ project is missing or refused, `RES-101` the index is corrupt, `RES-303` level 2 would create too many symbols of its own, `RES-302` too few occurrences map onto your symbols, `SEC-301` level 2 is not enabled and confirmed, `SEC-403` the caller may not confirm or start indexers, `PRJ-303` the scan was cancelled. In all of them level 1 stays. See [Error codes](errors.md).
