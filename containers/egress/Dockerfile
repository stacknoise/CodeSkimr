# The image of the egress proxy of level 2 in a container (ADR 0138, step 3c). It holds one
# statically linked program and nothing else: no shell, no package manager, no certificates (the
# proxy only forwards the bytes of a TLS connection). The program is built before, by the workflow
# `egress-image`, for the target x86_64-unknown-linux-musl; the file is passed in the build context.
FROM scratch
COPY codeskimr-egress-proxy /codeskimr-egress-proxy
# Not root. The runner also sets the user, the read-only root and the limits when it creates the container.
USER 10002:10002
ENTRYPOINT ["/codeskimr-egress-proxy"]
