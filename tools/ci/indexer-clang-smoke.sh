#!/usr/bin/env bash
# Smoke test of the C/C++ indexer image (ADR 0186): the tools are there, and a tiny CMake project
# is configured, compiled into `compile_commands.json` and indexed into a SCIP file that names the
# function of the project. Usage: tools/ci/indexer-clang-smoke.sh <image>
set -euo pipefail
image="$1"
work="$(mktemp -d)"
# The container user (not root) owns the files it wrote, so the folder is emptied from inside, by root with
# only the one capability that removing files of another user needs, and without network.
cleanup() {
  docker run --rm --network none --cap-drop=all --cap-add=DAC_OVERRIDE --user 0 --volume "$work:/w" --entrypoint /bin/rm "$image" -rf /w/out /w/project || true
  rm -rf "$work" || true
}
trap cleanup EXIT
mkdir -p "$work/project" "$work/out"
cat > "$work/project/CMakeLists.txt" <<'CMAKE'
cmake_minimum_required(VERSION 3.20)
project(smoke CXX)
set(CMAKE_EXPORT_COMPILE_COMMANDS ON)
add_executable(smoke main.cpp)
CMAKE
cat > "$work/project/main.cpp" <<'CPP'
int smoke_answer() { return 42; }
int main() { return smoke_answer() - 42; }
CPP
chmod -R a+rwX "$work"
run() { docker run --rm --network none --cap-drop=all --security-opt no-new-privileges \
  --read-only --tmpfs /tmp --env HOME=/tmp \
  --volume "$work/project:/work/project" --volume "$work/out:/work/out" --workdir /work/project "$image" "$@"; }
run scip-clang --version
run cmake -S . -B /work/out/build -G Ninja -DCMAKE_EXPORT_COMPILE_COMMANDS=ON
run scip-clang --compdb-path=/work/out/build/compile_commands.json --index-output-path=/work/out/index.scip
test -s "$work/out/index.scip"
grep -q "smoke_answer" "$work/out/index.scip"
echo "ok"
