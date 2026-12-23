# Level 2 in a container: the building blocks (ADR 0138)

`crates/adapters/container` (`codeskimr_container`) holds the parts of the container backend that decide what is allowed. They are plain functions, so tests pin each rule. The crate starts no process and has no workspace dependency; the runner that uses it (`ContainerIndexRunner` behind the `IndexRunner` port) and the egress proxy container come with the next packages. Since step 2b-2 the app wires the runner in behind the setting `level2.runtime` (see "Wiring" below); it is `native` by default, so a scan behaves as before unless the owner switches it.

## What is here

- **`ImageRef`:** an image is named `name@sha256:<64 hex>` or not at all. A tag, another algorithm, a short digest or a name that looks like an option or a path is refused, so the engine has nothing it could pull (ADR 0138, point 3; ADR 0033, decision 1).
- **`create_args`:** the argument list of `create` for a container, from typed fields, in this order: command, the fixed hardening (`--pull=never`, `--cap-drop=all`, `--security-opt=no-new-privileges`, `--read-only`), identity (name, label `codeskimr.run=<id>`, network, user), limits (memory with the same value for swap, CPUs, processes), environment (working folder, writable memory file systems, variables). There is no field for a mount, a published port, the host network, a privileged container, an engine socket or extra capabilities, so a run cannot name them. The files of the project get into the container by copy (`create`, `cp`, `start`), so the list holds no mount. Refused: a network named `host`, `bridge` or the like, a user that is root or not `uid:gid`, a limit of zero, a variable whose name says it holds a secret or starts with `CODESKIMR`, a relative path or one that holds `:`, `,` or `=`, and any value with a line break, a NUL character or the name of an engine socket.
- **`classify_info`:** reads what `docker info` or `podman info` printed (JSON) and says whether the daemon is rootless, Docker Desktop (a virtual machine) or a root daemon. A field that is missing or of another type is no answer. `Daemon::may_run` lets a root daemon run only with the release of the owner (ADR 0138, point 4).
- **`Allowlist::check_connect`:** the rule of the egress proxy for the target of a `CONNECT` request: only `host:443` of a host on the list. Names are normalised (lower case, no dot at the end); a user info part, a path, a bracket, a space, an IP literal (also `127.1`, `2130706433`, `0x7f.1`) and any non-ASCII name are refused (an internationalised name goes into the list as punycode). A mistake in the list only shortens it.
- **`is_blocked_address`:** the addresses the proxy never connects to, checked after the lookup: for IPv4 `0.0.0.0/8`, loopback, private, link-local (also 169.254.169.254), carrier-grade NAT, `198.18.0.0/15`, multicast, `240.0.0.0/4` and broadcast; for IPv6 `::`, `::1`, `fe80::/10`, `fc00::/7`, multicast, and every form that carries an IPv4 address (IPv4-mapped, IPv4-compatible, NAT64, 6to4, Teredo), each checked as that address. The proxy connects to exactly the address it checked.

## Tests

`cargo test -p codeskimr_container`: the bans of the argument list, the refusals above, and a table of blocked and public addresses (also the embedded forms). They need no engine and no network, so they run on every platform.

## Still to do (ADR 0138, work packages b and b2)

The runner, the language pack field `[indexer.container]` (image with digest, variables, allowed hosts), the setting `level2.runtime` and the choice per project, the engine adapters that run the commands, the proxy container with the internal network, the check that DNS is no way out (point 14) and the tests with the stand-in indexer on every engine. New error codes are registered when the runner maps its failures.

## The runner (step 2a)

`ContainerIndexRunner` implements `IndexRunner` over the port `ContainerEngine` (application).
The port knows no flags; the adapters for `podman` and `docker` that start the programs come
with the next package. A run:

1. `check`: the language pack has `[indexer.container]`, the image is pinned by digest, `info`
   says rootless or Docker Desktop (a root daemon only with the release of the owner), and the
   image is present locally. Nothing is pulled.
2. The run gets a random id of 128 bits (hexadecimal); `create_volume` fails if a volume of that
   name exists, so remains of an earlier crash are never taken over. Container and volume carry the label
   `codeskimr.run=<id>`; `remove_run` removes everything with that label when the run ends, also
   after an error or a panic.
3. Only the regular files of the project are copied into the named volume of the run
   (`/work/project`), never mounted: no links (they are not followed), and not more than the copy
   limit. Left out are the folders `.git`, `.hg`, `.svn`, `.claude`, `.codeskimr`, `.ssh`, `.gnupg`,
   `.aws`, `.docker`, `.kube` and `.m2` (names compared without regard to case), and the files
   `.env*`, `id_rsa*`, `id_ed25519*`, `id_ecdsa*`, `.npmrc`, `.netrc`, `.pypirc`,
   `.git-credentials`, `gradle.properties`, `credentials.json`, `*.pem`, `*.key`, `*.p12`, `*.pfx`,
   `*.keystore`, `*.jks` and `*.tfvars`. This list is the second layer; the first, a positive list
   per pack, is still to come (below). Copying out stops at `level2.max_output_bytes` and the result must be
   a regular file. The
   index is copied out of the volume (`/work/output/index.scip`) into a temporary folder in the data
   directory and checked against `level2.max_output_bytes`.
4. The consent is read again right before the start. Timeout, cancel, memory kill and a non-zero
   exit are errors with the codes of the native runner (RES-502, PRJ-303, RES-504, RES-601).

Until the proxy container exists the container has no network at all (`--network=none`), so only
indexers that need no restore can run. No language pack names a container yet. Not yet done:
the limits of processors and processes come from constants, not from the configuration; the
check that a `podman machine` with a root daemon needs the release; the files the engine
needs to copy into a volume must be tested against both real engines (Linux CI).

Before a language pack names a container (notes of the security review of step 2a): a positive
list of the files to copy per `[indexer.container]` is mandatory (the exclusions stay as a second
layer, folder names compared without regard to case, links never followed); a size limit
for the volume `/work` and for `/tmp`; the clean-up of objects with the label `codeskimr.run`
left by an earlier process at start (rule 16); in the engine adapters the absolute program path,
a neutral working folder, no `DOCKER_HOST`, `DOCKER_CONTEXT`, `CONTAINER_HOST` or
`DOCKER_CONFIG`, argv only, and `copy_out` that creates its target anew and never follows a link.

## The engine adapter (step 2b, `CliEngine`)

`CliEngine` implements `ContainerEngine` by starting the program of Docker or Podman.

- The program is found by its absolute path in the search path of the user; relative entries
  (the working folder) and folders inside the project, also through a link, are never used. It runs with a neutral working folder,
  its input closed, and arguments as an argument vector, never through a shell.
- Its environment is an allow list (`PATH`, the home and profile folders, `XDG_RUNTIME_DIR` and a
  few more). `DOCKER_HOST`, `DOCKER_CONTEXT`, `CONTAINER_HOST` and `DOCKER_CONFIG` are not passed
  on, so a variable in the environment cannot point the run at another daemon. The configuration
  files of the user stay readable (the engine needs its connections), so a remote daemon that
  the user has set as the default there is still used: see the required points below.
- What the program prints is cut to one short line before it goes into an error.
- `copy_in` stages exactly the listed regular files in a new folder of the scratch directory
  (`project/` with the files, an empty `output/`) and copies that folder into the work folder
  with `cp`. The folder of a file is resolved and must lie inside the resolved project folder,
  the file must not be a link, and it is opened once and copied from that handle (on Unix it must
  be the file that was checked). `project/` and `output/` are made writable for every user, with
  no setuid, setgid or sticky bit, because the indexer runs as a user that is not root and the
  copy is owned by root; the staging folder above them stays at mode 0700. The call ends on
  cancel and after a time limit.
- `copy_out` reads the tar stream of `cp container:path -`. Only one regular file is accepted,
  it is created anew (never over an existing file or through a link), and reading stops when the
  file is larger than the limit; nothing is left behind then. It ends on cancel and after a time
  limit.
- `start` waits for the end of `start --attach`; at the time limit or on cancel the container is
  killed. Console output is read to the end and thrown away after 4 MiB, because closing the pipe
  would end the program while the container goes on. The exit code and the memory-kill flag come
  from `inspect` and count only if the state is `exited`.
- `remove_run` removes containers and volumes by the label `codeskimr.run=<id>` and checks by
  listing that nothing is left; if a listing fails it does not claim that nothing is left.

The tests in `tests/engine` run against a real engine and need an image with `sh`; they are
ignored in CI. Run them with `CODESKIMR_TEST_IMAGE=<image> cargo test -p codeskimr_container
--test engine -- --ignored`. They were run against Docker Engine 29 on Linux with an image made
by `docker import` from a few host binaries. Not yet measured: Podman, Docker Desktop on Windows
and macOS (the modes of files that come from a Windows host).

Required before the runner is wired in (all done except the last item; step 2b-2 is in), from the reviews of step 2b-1:

- Done (issue #1378): the real-engine tests of `tests/engine` run in CI against Docker and against
  Podman (jobs `container engine (docker)` and `container engine (podman)`, rootless on ubuntu).
- Done (issue #1377): `check` asks the engine whether the daemon is local. Docker: the endpoint of
  the current context (`docker context inspect`) must be a Unix socket or a named pipe; Podman:
  `host.serviceIsRemote` of `podman info` must be `false`. A TCP or SSH endpoint, a missing field
  or no answer is "not local", and nothing is created or copied.
- `inspect` of the container after `create` confirms the hardening (user, read-only root,
  capabilities, network, memory, swap, CPU and process limits, memory file systems and name server) that
  the argument list asked for. An entry of `SecurityOpt` other than `no-new-privileges` is refused
  (`label=disable`, `apparmor=unconfined`, ...). The read-back and every later call (copy in, start, copy out, logs, attach, background start) name the container by the id that `create` printed, not by its name.
- Podman, Docker Desktop on Windows and macOS (the modes of files that come from a Windows host)
  and rootless Docker are measured.

Known residual risks of the engine adapter (accepted, written down on purpose):

- Race at folder level: if someone who can write into the project folder replaces a folder inside
  it by a link between the moment the folder is resolved and the moment a file is opened, the
  comparison of inode and path goes through the same link and passes. The attacker needs write
  access to the project folder at the same time as the scan.
- On Windows `same_file` only checks "regular file"; it is no check of identity there.
- The search of the engine program (`locate`) fails closed: if the project folder cannot be
  resolved, no program is used.
- A Unix socket that the user forwards to another machine (`ssh -L`, `socat`) looks local and
  cannot be told apart at the endpoint. The user sets this up on purpose; it is a known residual
  risk.
- Podman Machine (macOS, Windows) reports `serviceIsRemote = true` although the virtual machine is
  on this computer, so it is refused as "not local". That is conservative and fine for now; the
  text of the refusal ("the daemon is not on this computer") should say "the engine talks to a
  remote service" when the text is touched next.
- The check of the daemon and the later calls read the configuration of the user at different
  moments. Whoever can change it in between already has the rights of the user; this is no
  finding, only noted.

Still open, to be done **before the first language pack names a container image** (security reviews of #1375, #1404 and #1410; issue #1413): `inspect` of the container after
`create` confirms the hardening; a `--` before names in the argument lists; cleanup of leftovers of
earlier processes by label at start (rule 16 of the ADR amendment).

## Wiring (step 2b-2)

- `level2.runtime = "native" | "container"` (default `native`) chooses where the indexers run. It is
  read from the user config file and command line flags only: a `[level2]` table of a scanned
  project is ignored, and the app does not offer it for editing (it decides where project code
  runs).
- The engine and the release of a root daemon are **not settings**: the owner chooses them per
  project with `codeskimr level2 container <project> docker|podman|none` and releases a root daemon
  with `codeskimr level2 container-root <project>` (typed project name, terminal only; `--withdraw`
  takes it back). They are kept in the file of the project (`level2_container`), bound to its
  source, and the runner reads them again for every run (ADR 0138, points 2 and 4, decided
  2026-12-04). The level 2 panel shows them, greyed out, with the command as tooltip.
- `wiring::index_runner(locations, level2)` builds the runner. With `container` it uses
  `ContainerIndexRunner` with a `CliEngines` provider: the engine program is searched on the
  `PATH` of the user for every check and run, never inside the project of the run (for a check
  without a project: never inside the data folder).
- A language whose pack has no `[indexer.container]` plan is `Unavailable` under the container
  runtime, so level 1 stays. No pack names a container image yet; that needs the published images
  (digest) and is the next step.
- A container whose pack names no hosts has no network (`--network=none`); with hosts it gets the internal network and the proxy of step 3b.

## The egress proxy program (step 3a)

`crates/egress` (`codeskimr_egress`) holds the rules of the proxy (`Allowlist`, `is_blocked_address`,
moved here from the container crate, which re-exports them) and the program `codeskimr-egress-proxy`.
It depends on no other crate of the workspace (the only dependency is `thiserror`, a derive macro with no effect at run time) and uses only the standard library at run time, so the image can be tiny.

- Command line: `codeskimr-egress-proxy --listen <host:port> --allow <host>[,<host>...]`. The listen
  address must resolve to exactly one specific address (a wildcard such as `0.0.0.0` is refused), so
  the proxy listens on the side of the internal network only (ADR 0138, rule 13). The runner will
  start it with the hostname of its container, attached to the internal network first and to the
  normal network afterwards.
- Protocol (rule 11): only `CONNECT host:443` with HTTP/1.x. Every other method, also a request
  with an absolute URI (plain HTTP), is `405`; another port, a user info part, an IP literal, a
  host that is not on the list is `403`. A head larger than 8 KiB is `431`, a head that does not
  arrive within 10 seconds is dropped, and data sent before the tunnel is open is `400`: no byte
  reaches a target before the target has passed every check.
- Address block (rule 12): the proxy resolves the name itself, takes the first address that is not in
  a blocked range, and connects to exactly that address (no second lookup). A name whose addresses
  are all blocked (rebinding) is `403`.
- Limits: 64 connections at the same time (more get `503`), a tunnel is closed after 120 seconds
  without data or when a write takes longer than 30 seconds; the accept loop pauses after a failed
  `accept`. There is no overall limit for a tunnel on purpose: a Maven download that keeps moving
  may take as long as it needs. A refused target is written to the standard error as one line (`refused <target>`,
  printable ASCII only, cut), which the runner can show in the scan report.
- Tests: `crates/egress/tests/proxy` runs the proxy against a resolver and a connector of the test
  (private, loopback, link-local, carrier-grade and IPv6 forms; wrong methods and ports; early data;
  huge head; normalising of the name). The tests of the stand-in indexer against a real engine
  (rules 6, 14 and 17) come with the runner integration (step 3b) and must pass before the first container run (issue #1413); the image comes with step 3c.

## The internal network and the proxy container (step 3b)

A pack that names `allowed_hosts` in `[indexer.container]` gets a filtered network; a pack without hosts keeps `--network=none`. The runner (`egress.rs`) does, before the project is copied in:

1. `create_network`: an internal network (`--internal`, label `codeskimr.run=<id>`, name `codeskimr-<id>-net`) in a random range `10.<128..255>.<0..255>.0/28`. A range that is taken is tried again, at most four times; no network means no run (fail closed, never a direct connection).
2. The proxy container (image `EGRESS_PROXY_IMAGE`, pinned by digest, `--pull=never`) is created with the same hardened argument list as the indexer (no capabilities, read-only root, not root, memory, CPU and process limits, no mount, no published port), attached to the internal network at the fixed address `.2`, then `attach_outside` puts it in the normal network of the engine (`bridge` for Docker, `podman` for Podman), then `start_background`. The proxy listens only on that internal address (rule 13); the proxy writes the line `listening` once it listens, and the runner waits for that line (at most about ten seconds, ending at once on cancel) before it copies the project.
3. The indexer container is in the internal network only. Its DNS server is an address without a route (`192.0.2.1`), so no name outside the network can be looked up (rule 14: Docker uses `--dns` as the upstream of its built-in DNS, which is then unreachable); the proxy is named by its address and looks up the names itself. The environment gets `HTTPS_PROXY` and `https_proxy` and the pack can use `{proxy_host}` and `{proxy_port}` in its `env` values (for example `JAVA_TOOL_OPTIONS`). A tool that ignores them has no route and fails.
4. After the run the log of the proxy is read; the targets it refused (`refused <host>:<port>`) go to the log as one line with the code `container-egress-refused`, so the user sees which host a build wanted that is not on the list.
5. `remove_run` removes containers first, then the networks and volumes with the label of the run, and checks by listing that nothing is left.

The check (`check`) also needs the proxy image locally when the pack names hosts; if it is missing it is named in the report like the indexer image, with the command to pull it.

Tests: `tests/runner` (fake engine) pins the order of the calls, the arguments of both containers (network, address, DNS, proxy variables), that no hosts means no network and no proxy, and that a proxy or network failure stops the run before the project is copied in. `tests/engine` has the lifecycle of network, address, second network and removal against a real engine (CI, Docker and Podman). The first part of the tests of the stand-in indexer is `tests/engine/egress.rs` (issue #1441, CI jobs `container engine (docker|podman)`, which build the proxy from the commit): in the internal network the stand-in has no DNS and no route to an address outside, and the proxy refuses a name outside the list, the listed name on port 80, IPv4 and IPv6 loopback, 169.254.169.254, the gateway of the engine, `host.docker.internal`, its own address and plain HTTP. Still open before the gate of the ADR is lifted: the rebinding fixture, a DNS TXT query, the proxy as seen from outside the normal network, and the positive case (a listed name on port 443 is reached), which needs a fixture server.

Not yet: no language pack names a container image yet (issue #1413 lists what must be done before one does).

## The image of the proxy (step 3c)

`containers/egress/Dockerfile` is the whole image: `FROM scratch`, the statically linked program (`x86_64-unknown-linux-musl`) and a numeric user that is not root. There is no shell, no package manager and no certificate store, because the proxy only forwards the bytes of a TLS connection. The workflow `egress-image` builds the program, builds the image and smoke-tests it (starts without a list: refused; a host that is not on the list gets `403` and one `refused` line in the log). A pull request that touches `crates/egress` or `containers/egress` runs it without publishing.

Publishing is a manual start of the workflow with `publish` set (`workflow_dispatch`). It pushes `ghcr.io/stacknoise/codeskimr-egress:sha-<commit>` and prints the digest in the summary of the run. The tag only helps to find the image; CodeSkimr never uses it. The digest goes into `EGRESS_PROXY_IMAGE` in `crates/adapters/container/src/consts.rs` by a pull request of its own that the security review reads (the image is the third-party-like component of the amendment, point 8). The package must be set to public in the package settings so that a user can pull it without a login; the user pulls it with the command that the tool check shows (ADR 0033, decision 1). Only `linux/amd64` is built so far; an `arm64` image (Apple Silicon, Windows on Arm) is a follow-up before macOS is supported.

The first image was published on 2026-12-07 (run of `egress-image` on main, commit `3f6c5b327e35`); its digest is the one in `EGRESS_PROXY_IMAGE`. Check it with `gh attestation verify oci://ghcr.io/stacknoise/codeskimr-egress@<digest> --repo stacknoise/CodeSkimr`. A new image needs a new run and a pull request that changes the digest, with the security review.

## The check of a compilation database (ADR 0186, point 3)

`check_compile_db` reads a `compile_commands.json` as foreign input before `scip-clang` sees it, and refuses the whole file at the first fault. The program of every command must be a compiler (`gcc`, `g++`, `clang`, `clang++`, `cc`, `c++`, also with a triple or a version such as `x86_64-linux-gnu-gcc-13` or `clang++-18`); a wrapper such as `ccache` is refused, and so is a program given by a path into the project (the compiler driver reads configuration files that lie next to its program), only a bare name or a path under `/usr`, `/lib` or `/opt` passes. Every flag must be on the positive list in `consts.rs`: defines, optimisation, warnings, language standard, target and architecture, include paths, a few `-f` options, dependency files. Anything else is refused, among them `-fplugin`, `-fpass-plugin`, `-Xclang`, `-Xpreprocessor`, `-Wl,`, `-Wp,`, `-mllvm`, `-specs`, and every `@response-file`. Paths (`file`, `directory`, `-I`, `-include`, `-o`, `-MF`) must lie in the project; headers and libraries may also lie under `/usr`, `/lib` or `/opt` of the image. `command` is split with the same rules as the indexer's tokenizer, so the check sees the words the indexer will see. `directory` must be absolute, an entry must hold `command` or `arguments` but not both, `output` lies in the project, and a file that names a key twice is refused (the reader of the indexer and ours could otherwise read different values). The paths are checked by calculation only; that a link inside the project cannot lead out of it is held by the container, which shows only the files of the image and the copy of the project. When the check is wired in, it must run on exactly the bytes that the indexer reads, not on a second copy. The runner uses it (see below).

## The database in the run (ADR 0186)

A pack that writes `compile_db = "compile_commands.json"` in `[indexer.container]` makes the runner prepare the database before anything is created. It looks for `compile_commands.json` and then `build/compile_commands.json` in the project (a plain file, at most 64 MiB, never a link), writes every path below the folder of the project (as given and resolved) the way the container sees it (`/work/project`), checks the result with `check_compile_db` and puts exactly these bytes into the copy of the project at the name the pack gives. The file of the project is not copied; the staging refuses to write a path twice, so the bytes of the runner and a file of the project never meet at one place. A missing, too large, unreadable or refused database ends the run with `RES-602` before a volume, a network or a container exists. Level 1 stays.

## The packs of C and C++ (ADR 0186)

`languages/c` and `languages/cpp` name `scip-clang` with the image `ghcr.io/stacknoise/codeskimr-indexer-clang`, fixed by its digest (the digest, not the state of the apt packages inside, is the fixed quantity). The pack sets `network = "off"` (the run has no network) and `compile_db = "compile_commands.json"`: the runner reads, rewrites and checks the database of the project and injects the result. A native run of such a pack is refused (`FailureReason::NeedsContainer`), because the native runner cannot check the database before the indexer reads it. The pack has no `symbol_kinds`: the index gives references, the symbols stay those of level 1. The checks of paths are lexical; the container holds links back to the project, which is the assumption of the check.

The places of the database can be extended by `level2.compile_commands` (user file and command line only, never the project file): `.json` files below the project folder, at most 8, tried before the usual two. The first one that exists is read, rewritten and checked like any other; no copy of any database place goes into the container besides the checked bytes. A pack of C or C++ has no workspace folder (it names no `project_files`), so the database is looked for at the project root only, never inside a sub folder.

A place that does not exist is skipped without a message; only when no place exists the run is refused with RES-602. The folder of the chosen file, with its links resolved, must lie inside the project: a folder that is a link to somewhere else is refused. The left-out places are compared without regard to case, so that a database is never copied on a system that ignores case.
