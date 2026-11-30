# 0138 – Container runner for level 2 indexers (Podman and Docker)

Status: proposed (direction chosen by Anton on 2026-11-30: a container runner for all indexers, first indexer scip-java; this ADR becomes accepted with his approval of the PR). Follow-up of ADR 0033, ADR 0057 (option D), issue #290. Anton already decided on 2026-11-20: Podman and Docker both supported, no automatic preference when both are usable, image chosen from the project files, root Docker only with a warning and an explicit release.

## Context

Level 2 starts the build tools of a scanned project with the rights of the user (ADR 0033, decision 11). Installing them (JDK, Coursier, `scip-java`, PATH) is a hurdle, and the native sandboxes of ADR 0057 are weak on Windows. scip-java publishes the image `ghcr.io/scip-code/scip-java` (JDK 17, 21 and 25; `JVM_VERSION` selects one; the project is mounted at `/sources`). By its own documentation the image downloads all dependencies on every run and is meant for convenience, not speed; for speed the authors recommend an own image with the Java launcher.

## Decision (proposed)

1. **A second backend behind the existing port.** `ContainerIndexRunner` implements `IndexRunner` next to the native runner. A small port `ContainerEngine` in `application` has two adapters, `podman` and `docker`, in one new adapter crate (blueprint 4.2: adapters do not call each other). All engine-specific flags live in the adapters.
2. **Setting.** `level2.runtime = native | container` (default `native`, so 1.0 behaviour stays) and `level2.container.engine = podman | docker`. With both installed the user chooses once, stored per project (Anton, 20.11.). No choice, no container run; the native runner stays the fallback, never a silent one under `level2.require_sandbox`.
3. **Fixed, tested argument list for every run:** `--cap-drop=all`, `--security-opt no-new-privileges`, `--memory`, `--cpus`, `--pids-limit` from the existing limits, a named container so timeout and cancel can `kill` and `rm -f` it; the project mounted at a fixed path; the output folder mounted separately and the SCIP file taken from there. Never the engine socket, never `--privileged`, `--network=host`, `--pid=host`. A test checks the argument lists of both adapters for these bans.
4. **Safety check before each run from `info`, not assumed:** Podman rootless (or `podman machine`); Docker rootless or Docker Desktop. A root daemon needs the explicit release of the 20.11. decision (warning text de/en, owner-only confirmation as in ADR 0071, bound per project to engine and daemon kind). This changes ADR 0057, which says "never a root daemon"; this ADR amends that sentence.
5. **Image rules (ADR 0033, decision 1 stays).** CodeSkimr never pulls. The tool check shows the command `docker pull <image>@sha256:…` to copy; the check passes only if the image with the expected digest is present locally. Images are pinned by digest in the language pack (`[indexer.container]`: image, digest, per-run variables such as `JVM_VERSION`). Starting point for Java: the scip-java image; the JDK is chosen from the project files (`pom.xml`, `build.gradle`, toolchain release), not guessed: no match means a message and no run (CLAUDE.md rule 12). Own images via `level2.container.image`.
6. **Project folder.** scip-java builds the project and writes build folders. A read-only mount alone does not work. First version: build folders (`target`, `build`, `.gradle`) on a writable overlay (Podman `:O`, Docker tmpfs or volume) and `:ro` for the rest; on Windows and macOS (VM) a copy into the engine's volume, because mounts over the host file system are slow and break on `node_modules`-like trees. The spike measures both.
7. **Network and cache.** First version: network on (a restore needs it), the container cannot see loopback of the host (tested per engine; no run for an engine where it can). Dependency cache (Maven, Gradle) as a named volume outside the project, so runs after the first are not a full download. Network off with a user-made restore stays a later option.
8. **Output stays untrusted.** The importer keeps its checks (ADR 0033); paths of the index are mapped from the container path to the project root. A run that the engine kills (timeout, memory, daemon gone) is an error and is never repeated unprotected.
9. **Report per goal** as in ADR 0057 goal 7: files, credentials, processes enforced by the container; network "on"; engine, daemon kind and image digest are named in the confirmation text and the scan report.
10. **Order of work packages (each `security-sensitive`):** (a) spike for Java without product code in `main`: Linux Podman and Docker, Antons Windows machine, gson corpus, compare accuracy and time with the native run; (b) port, `podman` adapter, `ContainerIndexRunner`, scip-java on Linux; (c) `docker` adapter; (d) Windows and macOS (copy strategy); (e) further indexers per language, one pack each. Tests as in ADR 0057 point 6 with a stand-in indexer against both engines; Windows and macOS CI runners test argument lists and `info` parsing only.

## Consequences

- Blueprint 12: new section on the container backend; blueprint 4.2: port and crate row; the confirmation text names the engine. New label `blueprint-change`; no new Rust dependency expected (engines are started as programs).
- Users need Podman or Docker (on Windows and macOS with a VM). Docker Desktop licence terms are the user's matter and go in the manual.
- Images are third-party supply chain: digest pinning is mandatory, a signature check (cosign) is a follow-up question.
- The native runner stays, so 1.0 behaviour and users without containers are unchanged.

## Not decided here

- Whether CodeSkimr later builds and publishes own images (needed for speed and for other languages; versions matrix per `global.json`, `rust-toolchain.toml` and so on).
- Windows containers for old C# projects (only Docker could do that).
- Restricting the network to package hosts (filtering proxy).
