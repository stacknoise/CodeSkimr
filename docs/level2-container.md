# Level 2 in a container: the building blocks (ADR 0138)

`crates/adapters/container` (`codeskimr_container`) holds the parts of the container backend that decide what is allowed. They are plain functions, so tests pin each rule. The crate starts no process and has no workspace dependency; the runner that uses it (`ContainerIndexRunner` behind the `IndexRunner` port) and the egress proxy container come with the next packages. Nothing calls the crate yet, so the behaviour of a scan does not change.

## What is here

- **`ImageRef`:** an image is named `name@sha256:<64 hex>` or not at all. A tag, another algorithm, a short digest or a name that looks like an option or a path is refused, so the engine has nothing it could pull (ADR 0138, point 3; ADR 0033, decision 1).
- **`create_args`:** the argument list of `create` for a container, from typed fields, in this order: command, the fixed hardening (`--pull=never`, `--cap-drop=all`, `--security-opt=no-new-privileges`, `--read-only`), identity (name, label `codeskimr.run=<id>`, network, user), limits (memory with the same value for swap, CPUs, processes), environment (working folder, writable memory file systems, variables). There is no field for a mount, a published port, the host network, a privileged container, an engine socket or extra capabilities, so a run cannot name them. The files of the project get into the container by copy (`create`, `cp`, `start`), so the list holds no mount. Refused: a network named `host`, `bridge` or the like, a user that is root or not `uid:gid`, a limit of zero, a variable whose name says it holds a secret or starts with `CODESKIMR`, a relative path or one that holds `:`, `,` or `=`, and any value with a line break, a NUL character or the name of an engine socket.
- **`classify_info`:** reads what `docker info` or `podman info` printed (JSON) and says whether the daemon is rootless, Docker Desktop (a virtual machine) or a root daemon. A field that is missing or of another type is no answer. `Daemon::may_run` lets a root daemon run only with the release of the owner (ADR 0138, point 4).
- **`Allowlist::check_connect`:** the rule of the egress proxy for the target of a `CONNECT` request: only `host:443` of a host on the list. Names are normalised (lower case, no dot at the end); a user info part, a path, a bracket, a space, an IP literal (also `127.1`, `2130706433`, `0x7f.1`) and any non-ASCII name are refused (an internationalised name goes into the list as punycode). A mistake in the list only shortens it.
- **`is_blocked_address`:** the addresses the proxy never connects to, checked after the lookup: for IPv4 `0.0.0.0/8`, loopback, private, link-local (also 169.254.169.254), carrier-grade NAT, `198.18.0.0/15`, multicast, `240.0.0.0/4` and broadcast; for IPv6 `::`, `::1`, `fe80::/10`, `fc00::/7`, multicast, and every form that carries an IPv4 address (IPv4-mapped, IPv4-compatible, NAT64, 6to4, Teredo), each checked as that address. The proxy connects to exactly the address it checked.

## Tests

`cargo test -p codeskimr_container`: the bans of the argument list, the refusals above, and a table of blocked and public addresses (also the embedded forms). They need no engine and no network, so they run on every platform.

## Still to do (ADR 0138, work packages b and b2)

The runner, the language pack field `[indexer.container]` (image with digest, variables, allowed hosts), the settings `level2.runtime` and `level2.container.*`, the engine adapters that run the commands, the proxy container with the internal network, the check that DNS is no way out (point 14) and the tests with the stand-in indexer on every engine. New error codes are registered when the runner maps its failures.
