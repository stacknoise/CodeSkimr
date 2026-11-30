# 0138 – Container runner for level 2 indexers (Podman and Docker)

Status: accepted (Anton, 2026-11-30, decision card; direction: a container runner for all indexers, first indexer scip-java; implementation in the work packages of point 10, each `security-sensitive`). Follow-up of ADR 0033, ADR 0057 (option D), issue #290. Anton already decided on 2026-11-20: Podman and Docker both supported, no automatic preference when both are usable, image chosen from the project files, root Docker only with a warning and an explicit release.

## Context

Level 2 starts the build tools of a scanned project with the rights of the user (ADR 0033, decision 11). Installing them (JDK, Coursier, `scip-java`, PATH) is a hurdle, and the native sandboxes of ADR 0057 are weak on Windows. scip-java publishes the image `ghcr.io/scip-code/scip-java` (JDK 17, 21 and 25; `JVM_VERSION` selects one; the project is mounted at `/sources`). By its own documentation the image downloads all dependencies on every run and is meant for convenience, not speed; for speed the authors recommend an own image with the Java launcher.

## Decision (proposed)

1. **A second backend behind the existing port.** `ContainerIndexRunner` implements `IndexRunner` next to the native runner. A small port `ContainerEngine` in `application` has two adapters, `podman` and `docker`, in one new adapter crate (blueprint 4.2: adapters do not call each other). All engine-specific flags live in the adapters.
2. **Setting.** `level2.runtime = native | container` (default `native`, so 1.0 behaviour stays) and `level2.container.engine = podman | docker`. With both installed the user chooses once, stored per project (Anton, 20.11.). No choice, no container run; the native runner stays the fallback, never a silent one under `level2.require_sandbox`.
3. **Fixed, tested argument list for every run:** `--pull=never` (the engine never fetches an image, so ADR 0033 decision 1 holds even if the image is missing: the run fails with the copy-able `pull` command), the image only as `name@sha256:<digest>` from the language pack (never a tag, never taken from the project), `--cap-drop=all`, `--security-opt no-new-privileges`, `--memory`, `--cpus`, `--pids-limit` from the existing limits, a named container so timeout and cancel can `kill` and `rm -f` it; the project mounted at a fixed path; the output folder mounted separately and the SCIP file taken from there. Never the engine socket, never `--privileged`, `--network=host`, `--pid=host`. A test checks the argument lists of both adapters for these bans.
4. **Safety check before each run from `info`, not assumed:** Podman rootless (or `podman machine`); Docker rootless or Docker Desktop. A root daemon needs the explicit release of the 20.11. decision (warning text de/en, owner-only confirmation as in ADR 0071, bound per project to engine and daemon kind). This changes ADR 0057, which says "never a root daemon"; this ADR amends that sentence (rootless stays the default, the root daemon is the explicit exception of the 20.11. decision, with `require_sandbox` unchanged: no release, no run).
5. **Image rules (ADR 0033, decision 1 stays).** CodeSkimr never pulls. The tool check shows the command `docker pull <image>@sha256:…` to copy; the check passes only if the image with the expected digest is present locally. Images are pinned by digest in the language pack (`[indexer.container]`: image, digest, per-run variables such as `JVM_VERSION`). Starting point for Java: the scip-java image; the JDK is chosen from the project files (`pom.xml`, `build.gradle`, toolchain release), not guessed: no match means a message and no run (CLAUDE.md rule 12). Own images via `level2.container.image`: this is a setting of the owner (user configuration), never read from project files, and it too must be a reference with a digest (`name@sha256:…`); a tag is refused.
6. **Project folder.** scip-java builds the project and writes build folders. A read-only mount alone does not work. First version: build folders (`target`, `build`, `.gradle`) on a writable overlay (Podman `:O`, Docker tmpfs or volume) and `:ro` for the rest; on Windows and macOS (VM) a copy into the engine's volume, because mounts over the host file system are slow and break on `node_modules`-like trees. The spike measures both.
7. **Network and cache.** First version: network on (a restore needs it), the container cannot see loopback of the host (tested per engine; no run for an engine where it can). Docker reaches host services through `host.docker.internal` or the bridge address, so the test must show that the CodeSkimr server (loopback only) is not reachable from the container through those names either; Podman with pasta does not reach loopback by default. With the network on, source code of the project can leave the machine: the confirmation text says so, and for a private project (when in doubt a project is private: only a source on a public Git host counts as public, unless the user marks it otherwise) the text asks for a separate confirmation and the setting `level2.container.network = off` (needs a prior restore by the user) is offered. Private project data must never go into a public image or log. Dependency cache (Maven, Gradle) as a named volume outside the project, so runs after the first are not a full download. Network off with a user-made restore stays a later option.
8. **Output stays untrusted.** The importer keeps its checks (ADR 0033); paths of the index are mapped from the container path to the project root. A run that the engine kills (timeout, memory, daemon gone) is an error and is never repeated unprotected.
9. **Report per goal** as in ADR 0057 goal 7: files, credentials, processes enforced by the container; network "on"; engine, daemon kind and image digest are named in the confirmation text and the scan report.
10. **Order of work packages (each `security-sensitive`):** (a) spike for Java without product code in `main`: Linux Podman and Docker, Antons Windows machine, gson corpus, compare accuracy and time with the native run; (b) port, `podman` adapter, `ContainerIndexRunner`, scip-java on Linux; (c) `docker` adapter; (d) Windows and macOS (copy strategy); (e) further indexers per language, one pack each. Tests as in ADR 0057 point 6 with a stand-in indexer against both engines; Windows and macOS CI runners test argument lists and `info` parsing only.

## Options considered

- **A. Keep only the native runner, add the sandboxes of ADR 0057.** No engine needed, but weak on Windows (restricted token, AppContainer breaks tools) and needs `unsafe` and new platform code. Stays as the fallback, not rejected.
- **B. Container runner as an optional second backend (this ADR).** One mechanism for Linux, Windows (VM) and macOS; the toolchain moves into the image. Cost: engine and VM needed, image supply chain, version matrix.
- **C. Container as the only way.** Rejected: Windows and macOS would need a VM for every user, and accuracy would suffer where a project needs another toolchain than the image has.
- **D. Podman only.** Rejected by the product owner on 2026-11-20: Docker is more common and the only engine that can later run Windows containers.
- **E. Let CodeSkimr pull and build images itself.** Rejected for now: it breaks ADR 0033 decision 1 and adds a build pipeline; digest-pinned third-party images that the user pulls are enough for the first version.

## Relation to ADR 0057 and why an own crate

ADR 0057 is the sandbox for the native runner and puts its platform code (`unsafe`, helper program, Win32 calls) in `codeskimr_sandbox`. This ADR is its option D, built as a second backend. It does not use `codeskimr_sandbox`, because it needs none of that code (no `unsafe`, no helper program; the engine is an ordinary child process) and because a crate that is allowed `unsafe` should stay as small as it can. The engines live in a new adapter crate `codeskimr_container`, reached through the port `ContainerEngine` in `application` (blueprint 4.2: adapters do not call each other). The only change to 0057 is the sentence on the root daemon (point 4); its goals and the rule of visible degradation apply to the container as well.

## Security

- Trusted: the engine program the user installed, the digest in the language pack. Not trusted: the project (it is code that gets built), the build tools in the image, and the SCIP file they write.
- Container escape is possible in principle: on Linux the kernel is shared with the host, on Windows and macOS a VM sits in between. A root daemon makes an escape count as root on the host (hence the explicit release).
- The engine socket, `--privileged`, host network and host PID are never used; a test checks the argument lists of both adapters.
- Credentials: the container sees only the project, the output folder and the cache volume, so keys, browser profiles and other projects of the user stay out of reach. The environment is passed only through the allow list of the pack, as for the native runner.
- Residual risks, named in the confirmation text: network on (source code can leave), the image as third-party supply chain, the project is built with the rights of the container user.
- The container is removed after every run, also after timeout and cancel (`kill`, `rm -f`); a run left behind by a crash is found by its name at the next start, like the notes of the native runner.

## Consequences

- Blueprint 12: new section on the container backend; blueprint 4.2: port and crate row; the confirmation text names the engine. New label `blueprint-change`; no new Rust dependency expected (engines are started as programs).
- Users need Podman or Docker (on Windows and macOS with a VM). Docker Desktop licence terms are the user's matter and go in the manual.
- Images are third-party supply chain: digest pinning is mandatory, a signature check (cosign) is a follow-up question.
- The native runner stays, so 1.0 behaviour and users without containers are unchanged.

## Not decided here

- Whether CodeSkimr later builds and publishes own images (needed for speed and for other languages; versions matrix per `global.json`, `rust-toolchain.toml` and so on).
- Windows containers for old C# projects (only Docker could do that).
- Restricting the network to package hosts (filtering proxy).
