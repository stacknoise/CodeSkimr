# The image of the level 2 indexer for C and C++ (ADR 0186, ADR 0138). It holds the compiler, the
# build tools that make `compile_commands.json` (CMake, Ninja, Bear, make) and `scip-clang` at the
# version and hash that the language packs pin. The base image is pinned by digest, the indexer is
# taken from the release of Sourcegraph and its sha256 is checked before it is made executable.
# `curl` is only needed for the download and is removed in the same layer. The image is fixed by its
# digest, not by the state of the apt packages inside; a rebuild gives a new digest.
# The runner (ADR 0138) sets the user, the read-only root, the network and the limits.
FROM ubuntu:24.04@sha256:168a88cc61bdd95c8f871e3903d4e0a525e340c2b28a70dadd6d1503ecc7c391

ARG SCIP_CLANG_VERSION=0.4.3
ARG SCIP_CLANG_SHA256=53921e32f4ac7f9aa2f333769fb8b3f694a1a4f7228a4ff0f92c4ce9019b55a2

RUN apt-get update \
 && DEBIAN_FRONTEND=noninteractive apt-get install --yes --no-install-recommends \
      bear build-essential ca-certificates clang cmake curl git ninja-build pkg-config \
 && rm -rf /var/lib/apt/lists/* \
 && curl --fail --silent --show-error --location --output /usr/local/bin/scip-clang \
      "https://github.com/sourcegraph/scip-clang/releases/download/v${SCIP_CLANG_VERSION}/scip-clang-x86_64-linux" \
 && echo "${SCIP_CLANG_SHA256}  /usr/local/bin/scip-clang" | sha256sum --check - \
 && chmod 0555 /usr/local/bin/scip-clang \
 && scip-clang --version \
 && apt-get purge --yes --auto-remove curl \
 && rm -rf /var/lib/apt/lists/*

# Not root. The runner also sets the user when it creates the container.
USER 10003:10003
WORKDIR /work
