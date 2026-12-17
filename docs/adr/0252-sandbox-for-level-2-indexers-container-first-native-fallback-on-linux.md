# 0252 – Sandbox for level 2 indexers: container first, native fallback on Linux and Windows

Status: proposed (issue #290; follows up ADR 0057 and ADR 0138). The product owner chose AppContainer for Windows on 2026-12-17 (decision card); the Linux order is still open on a card. Label `blueprint-change`, `security-sensitive`.

## Context

ADR 0057 (accepted 2026-11-15) lists a sandbox per system for the native runner of level 2: Linux `bwrap` or Landlock, Windows restricted token or AppContainer, macOS `sandbox-exec`. Nothing of it is built. Since then ADR 0138 (accepted 2026-11-30) added the container runner (Podman and Docker, filter proxy for the network). Its gate is open (#1500, #1545), the runner reads every container back after `create`, and the clean-up by label is built (#1413 points 1 to 3). Two things are left open by it:

- The question of #290 has changed. The native sandboxes of 0057 were the only answer for Windows and macOS. Now the container is the answer wherever an engine exists, and the native sandbox is needed only for users without an engine and for indexers that have no container image.
- Issue #1357 (switch off the network of abaplint, `network = "off"` in `[indexer]`) needs a mechanism for the native runner. The owner moved it to the time of the container hardening (#1413); this ADR names the mechanism it will use.

The team stage (#289, allow list of roots, SSRF) stays after 1.0 and is not touched here.

## Comparison of the three mechanisms

What each can enforce against the goals of ADR 0057 (files, credentials over other channels, network, processes). "Facts to verify" are checked in the spike of the work package, on the CI images and on Anton's machines, before the first line of product code.

| | Landlock | `bwrap` (bubblewrap) | Windows AppContainer |
| --- | --- | --- | --- |
| Needs | Linux 5.13 (files); network from ABI 4 (6.7) | the program `bwrap`, user namespaces switched on | Win32 calls: `CreateProcess` with a security capabilities attribute, an AppContainer profile |
| Files | yes: allow list of folders, deny the rest | yes: own mount namespace, only bound folders are visible | yes: no rights to the user profile by default; but the project and output folder need an ACL entry for the AppContainer SID |
| Credentials over sockets and services | partly: pathname sockets are files and are covered; abstract unix sockets only from ABI 6 (6.12); no hiding of the D-Bus session if the socket path is allowed | yes: no socket is visible that is not bound in | partly: no access to the user's Credential Manager vault and DPAPI keys of the user; RPC and COM endpoints open to all applications stay |
| Network | TCP connect and bind by port only (ABI 4); no UDP, no host names, no "off" for everything | on or off for everything (`--unshare-net`); loopback of the host is then out of reach | on or off by capability (`internetClient`); loopback to the host is blocked for an AppContainer by default |
| Processes | no hiding of other processes; `no_new_privs` is set by the call | own process namespace, `--die-with-parent`, `--new-session` | no sight of or access to processes of the user outside the container |
| Write to `.git/hooks`, `.vscode` | deny by not allowing the write | bind the project read-only, writable overlays for the build folders | ACL on the project folder decides; a write right is an ACL change on the user's files |
| New code | dependency `landlock` (its own `unsafe` stays inside the crate); applied by a helper program | no dependency; a program the user installs; the helper builds the argument list | `unsafe` in our code (Win32), a second place for `unsafe` (R-08), ACL changes that a crash can leave behind |
| Fails how | old kernel: not available; ABI too low: partial, and the report says so | not installed or user namespaces off (for example a distribution policy that restricts them for unprivileged programs, containers that switch them off): not available | many build tools expect the user profile, the registry and a writable temp folder and break; a node or Java tool may need extra capabilities |
| Tools in the repository | none | none | none |

Result of the comparison:

- Only `bwrap` gives a complete "no network" and a complete file view without new `unsafe`. Landlock is the only one that needs no installed program, but it cannot switch the network off for UDP and name lookups, so it cannot serve `network = "off"` alone.
- AppContainer is the strongest native answer on Windows for files and the network, and the weakest in cost: `unsafe` in a new crate, ACL changes in the project folder of the user (a source of leftovers and of a new trust problem: the mechanism that protects the user edits the user's rights), and tools that break. The restricted token (B1 of 0057) does not restrict the network at all and removes rights only partly; it is not a sandbox for the goals in the list above.
- Under Windows and macOS an engine (VM) gives more than any native mechanism, and it is already built. For Windows users without an engine the product owner chose AppContainer (2026-12-17); the container stays the first step.

## Decision (proposed)

1. **The container is the sandbox.** Level 2 with `level2.runtime = container` is the way that meets all four goals on all systems; the confirmation text and the scan report say so, per goal, as in ADR 0138 point 9. No native sandbox is built for macOS. For Windows without an engine see point 2a.
2. **A native sandbox only on Linux, only as a fallback**, built in this order: `bwrap` if it is installed and a probe run works (the probe is part of the tool check, not assumed); otherwise Landlock for files, with the report saying "network: not restricted". The order of 0057 stays. (Open question 2 below.)
2a. **Windows without an engine: AppContainer** (B2 of 0057, chosen by the product owner on 2026-12-17). The restricted token (B1) is dropped: it does not restrict the network and removes rights only in part. Rules for the work package, because the costs named in the comparison are accepted but must be contained:
    - The Win32 calls (`CreateAppContainerProfile`, security capabilities in the process attribute list, `CreateProcess`) live only in `codeskimr_sandbox`; this is the second place for `unsafe`, so blueprint 3 R-08 is amended to name that crate. `windows-sys` is already a workspace dependency (new use, not a new dependency).
    - No capability is granted (no `internetClient`): network off, loopback of the host out of reach. Where an indexer needs the network, the Windows step does not apply to it and the report says "not restricted" (the container with the filter proxy is the way for those).
    - **ACL changes are the main risk.** The AppContainer SID gets read on the project folder and the toolchain folders and write only on the output folder and the build folders of the pack, never on the project root, `.git`, `.vscode` or the home folder. Each grant is recorded in a file of the run and removed when the run ends; a run that crashed is cleaned up at the next start from that record, only for entries with the SID of CodeSkimr's own profile, as rule 16 of ADR 0138 does for containers. A grant that cannot be removed is an error that is shown, not hidden.
    - Fails closed as in point 5; if the real indexers break inside an AppContainer (user profile, registry, temp folder), that indexer is marked "not available" in the Windows step and the report says "not restricted"; it is never started unsandboxed under `level2.require_sandbox`.
    - Tests: the stand-in indexer on the Windows CI runner (home file, Credential Manager, loopback, `.git/hooks`, other processes, outside write, network), plus a test with each real indexer before a pack may use the step.
3. **A helper program** applies the rules and then starts the indexer, as in ADR 0057 point 5. Landlock is applied by the helper; `bwrap` is started by the helper. The helper is part of one new adapter crate `codeskimr_sandbox` with the port `ProcessSandbox` in `application`, as in ADR 0057 point 4. On Linux, because the Landlock crate keeps its `unsafe` inside and `bwrap` is a program, our own code needs no `unsafe`; the `unsafe` of the Windows step (point 2a) makes the amendment of R-08 that 0057 foresaw necessary.
4. **`network = "off"` (#1357)** is a key of `[indexer]` in the language pack. It is enforced by `bwrap` (all traffic) and by the container (`--network=none`, or the filter proxy of ADR 0138 with an empty list). With Landlock alone it is "partial" (TCP only) and the report says so; with `level2.require_sandbox` set, a partial result for a pack that asks for `off` is an error and the indexer does not start. The key is built together with #1413 (clean-up and measurements), not before.
5. **Fails closed, visible degradation, per-goal report, consent bound to the mechanism:** unchanged from ADR 0057 goals 6 and 7. The consent records which mechanism was active; a run with a weaker mechanism than the one confirmed asks again, or stops when `level2.require_sandbox` is set.
6. **Choice of mechanism per run** is made by one function, in this order: container (when `level2.runtime = container` and the engine check passes), then the native step of the system (Linux: `bwrap`, Landlock; Windows: AppContainer), then none. No silent step down under `level2.require_sandbox`: a lower step needs the setting to allow it. The scan report names the step.
7. **Tests** as in ADR 0057 point 6 with the stand-in indexer, against `bwrap` and Landlock on the Linux CI runner; a case that is skipped because the mechanism is missing is reported as skipped. The stand-in must also try an abstract unix socket and a UDP packet, so the "partial" of Landlock is shown by a test and not only written down.
8. **Blueprint.** Section 12 gets "Level 2 sandbox" after 12.5 (goals, order of the steps, visible degradation, the container as the first step); 4.2 gets the row for `sandbox` (may use `application`, `domain`, `codes`, `shared`) and the port; the confirmation text names the active step. Section 3 R-08 is amended: `codeskimr_sandbox` is the second place for `unsafe` (Windows step only).

## Options considered

- **A. As 0057 says, native sandbox on all three systems, container as an add-on.** Rejected: it builds Windows platform code with `unsafe` for a case that the container already covers better, and the owner has chosen the container as the direction on 2026-11-30.
- **B. Container only, no native sandbox at all.** Simplest. Rejected as the proposal because Linux users without an engine and the network switch of abaplint (a Node program that needs no restore and no image) would stay without any enforced limit; the cost on Linux is small (a helper program and one crate, no `unsafe`).
- **C. This ADR: container first, Linux native fallback, nothing new for Windows and macOS.**
- **D. C and AppContainer on Windows.** Chosen by the product owner on 2026-12-17; the proposal of this ADR (point 2a).

## Open (decision cards to the product owner)

1. ~~Windows without an engine~~: decided, AppContainer (point 2a).
2. **Linux order:** `bwrap` first, Landlock as the fallback (proposed, as 0057), or Landlock first so that nothing has to be installed, with `bwrap` only for `network = "off"`.

macOS (`sandbox-exec`, C1 of 0057) is not part of this decision: it stays as written in 0057, and no work package is planned before a Mac user needs it; the container covers it.

## Security

- Trusted: the helper program (next to the executable, never found by a search of `PATH`), the kernel, the engine. Not trusted: the project, the indexer, its output.
- A mechanism that is available and fails to apply stops that indexer; a probe that fails marks the mechanism as not available.
- Landlock's gaps (UDP, abstract sockets below ABI 6, process view) are named in the report, not hidden; the stand-in tests pin them.
- `bwrap` runs with the rights of the user and needs user namespaces; the helper never uses `--dev-bind` of the whole system, never binds the home folder, the engine socket or the keystore sockets, and binds the project read-only except for the build folders of the pack.
- The consent is not widened by this ADR.

## Consequences

- One new crate (`codeskimr_sandbox`), at most one new dependency (`landlock`, label `new-dependency` in its PR), new `unsafe` only in its Windows step (R-08 amended).
- Work packages after acceptance, each `security-sensitive`: (a) port, helper and `bwrap` step with probe; (b) Landlock step; (c) `network = "off"` with #1357 and #1413; (d) AppContainer step on Windows with the ACL record and clean-up; (e) the confirmation text and report per goal.
- Windows users without an engine get AppContainer, macOS users get the container only.
- ADR 0057 stays accepted; this ADR narrows its recommendation: restricted token (B1) and macOS `sandbox-exec` are not built, AppContainer is.
