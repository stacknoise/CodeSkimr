#!/usr/bin/env python3
"""Writes docs/third-party.md: every external program and library that CodeSkimr uses, with versions.

Sources (all read; a source that does not look as expected is an error, never a silent gap):
  `cargo metadata`                Rust crates of the shipped crates (normal and build dependencies, for
                                  all platforms; test-only crates and tools/ are left out)
  web/package-lock.json           libraries and fonts of the browser UI
  crates/adapters/grammar_abap    the vendored ABAP grammar (commit from lib.rs)
  languages/*/language.toml       level 2 indexers and toolchains of the users, install pins
  containers/*/Dockerfile         the images that CodeSkimr publishes
  .github/workflows, pins         CI and build tooling
Written by hand in this script: the short notes in NOTES and the purpose of each web package in WEB_USE
(a web package without an entry fails the run, so the table cannot go stale unnoticed).

Usage: python3 tools/third_party/generate.py          write the file
       python3 tools/third_party/generate.py --check  exit 1 if the file is stale

`--check` is run by hand and is not part of the CI: a Dependabot pull request changes a lock file and
cannot regenerate this file, so a CI check would fail on every one of them. Regenerate after merging.
"""
import json
import re
import subprocess
import sys
import tomllib
from pathlib import Path

ROOT = Path(__file__).resolve().parents[2]
OUT = ROOT / "docs" / "third-party.md"
ENC = "utf-8"
TOOLS_PREFIX = "tools/"

NOTES = {
    "rusqlite": "bundles the C library SQLite (public domain), compiled into the program",
    "tree-sitter": "C runtime of Tree-sitter, compiled into the program",
}
WEB_USE = {
    "solid-js": "UI framework (in the bundle)",
    "@fluent/bundle": "texts (de, en) at run time (in the bundle)",
    "@fontsource-variable/inter": "UI font (served with the program)",
    "@fontsource-variable/jetbrains-mono": "code font (served with the program)",
}


def read(path):
    """Text of a file below the repository root."""
    return (ROOT / path).read_text(encoding=ENC)


def find(pattern, text, what):
    """First group of `pattern` in `text`; a missing match stops the run and says which source changed."""
    m = re.search(pattern, text, re.M)
    if not m:
        raise SystemExit(f"third_party: cannot find {what}; the source changed its layout")
    return m.group(1)


def need(data, *path, source):
    """A value of a nested dict or list; a missing key stops the run and names the source."""
    cur = data
    for key in path:
        try:
            cur = cur[key]
        except (KeyError, IndexError, TypeError):
            raise SystemExit(f"third_party: {source} has no {'.'.join(map(str, path))}") from None
    return cur


def run(*args):
    """Output of a command in the repository root."""
    return subprocess.run(args, cwd=ROOT, check=True, capture_output=True, text=True).stdout


def shipped_ids(meta):
    """Ids of the workspace crates that are shipped, and of every package they reach (not dev)."""
    pk = {p["id"]: p for p in meta["packages"]}
    nodes = {n["id"]: n for n in meta["resolve"]["nodes"]}
    tools = Path(meta["workspace_root"]) / TOOLS_PREFIX
    prod = [i for i in meta["workspace_members"] if tools not in Path(pk[i]["manifest_path"]).parents]
    seen, stack = set(), list(prod)
    while stack:
        i = stack.pop()
        if i not in seen:
            seen.add(i)
            stack += [d["pkg"] for d in nodes[i]["deps"] if any(k["kind"] in (None, "build") for k in d["dep_kinds"])]
    direct = {d["pkg"] for i in prod for d in nodes[i]["deps"] if any(k["kind"] in (None, "build") for k in d["dep_kinds"])}
    return set(prod), seen, direct


def rust_packages():
    """The external crates of the product, sorted, and the ids of the direct ones."""
    meta = json.loads(run("cargo", "metadata", "--locked", "--format-version", "1"))
    pk = {p["id"]: p for p in meta["packages"]}
    prod, seen, direct = shipped_ids(meta)
    own = set(meta["workspace_members"])
    rows = sorted((pk[i] for i in seen if i not in own), key=lambda p: (p["name"], p["version"]))
    return rows, direct - prod, prod


def cell(text):
    """A table cell: the pipe character is escaped."""
    return str(text or "").replace("|", "\\|")


def rust_section(rows, direct):
    """The two tables of Rust crates."""
    d = [p for p in rows if p["id"] in direct]
    t = [p for p in rows if p["id"] not in direct]
    lines = [f"### Direct dependencies ({len(d)})", "", "| Crate | Version | Licence | Note |", "|---|---|---|---|"]
    lines += [f"| [{p['name']}](https://crates.io/crates/{p['name']}) | {p['version']} | {cell(p['license'] or 'see licence file')} | {NOTES.get(p['name'], '')} |" for p in d]
    lines += ["", f"### Transitive dependencies ({len(t)})", "", "| Crate | Version | Licence |", "|---|---|---|"]
    lines += [f"| {p['name']} | {p['version']} | {cell(p['license'] or 'see licence file')} |" for p in t]
    return lines


def web_section():
    """The web libraries that end up in the UI, those they pull in, and the tools that only build it."""
    lock = need(json.loads(read("web/package-lock.json")), "packages", source="web/package-lock.json")
    pkg = json.loads(read("web/package.json"))
    deps = need(pkg, "dependencies", source="web/package.json")
    lines = ["| Package | Version | Licence | Used for |", "|---|---|---|---|"]
    for name in sorted(deps):
        if name not in WEB_USE:
            raise SystemExit(f"third_party: web package {name} has no entry in WEB_USE")
        e = need(lock, f"node_modules/{name}", source="web/package-lock.json")
        lines.append(f"| {name} | {e['version']} | {e.get('license', '')} | {WEB_USE[name]} |")
    pulled = sorted(k for k, v in lock.items() if k.startswith("node_modules/") and not v.get("dev") and not v.get("devOptional") and k.removeprefix("node_modules/") not in deps)
    if pulled:
        lines += ["", "Pulled in by these (shipped): " + ", ".join(f"{k.removeprefix('node_modules/')} {lock[k].get('version', '?')} ({lock[k].get('license', '?')})" for k in pulled) + "."]
    dev = ", ".join(f"{n} {need(lock, 'node_modules/' + n, 'version', source='web/package-lock.json')}" for n in sorted(need(pkg, "devDependencies", source="web/package.json")))
    return lines + ["", f"Build and test tools (not shipped): {dev}."]


def abap_commit():
    """The commit of the vendored ABAP grammar, as lib.rs states it."""
    return find(r"`([0-9a-f]{40})`", read("crates/adapters/grammar_abap/src/lib.rs"), "the ABAP grammar commit in lib.rs")


def pack_programs(idx):
    """The indexer and the toolchains of one language pack as (program, role, entry) triples."""
    entries = [("indexer", idx.get("tool", {}))] + [("toolchain", t) for t in idx.get("toolchain", [])]
    return [(e["program"], role, e) for role, e in entries if e.get("program")]


def collect_tools():
    """Every indexer and toolchain program with its versions and the languages that use it."""
    tools = {}
    for f in sorted((ROOT / "languages").glob("*/language.toml")):
        idx = tomllib.loads(f.read_text(encoding=ENC)).get("indexer")
        for prog, role, e in pack_programs(idx or {}):
            row = tools.setdefault((prog, role), {"min": set(), "tested": set(), "langs": []})
            row["min"].update(filter(None, [e.get("min_version")]))
            row["tested"].update(filter(None, [e.get("tested_version")]))
            row["langs"].append(f.parent.name)
    return tools


def install_pins():
    """The versions that the install hints of the language packs name (scip-go, scip-php)."""
    go = find(r"scip-go@v([0-9]+(?:\.[0-9]+)*)", read("languages/go/language.toml"), "the scip-go pin in languages/go")
    php = find(r"scip-php v([0-9]+(?:\.[0-9]+)*)", read("languages/php/language.toml"), "the scip-php pin in languages/php")
    return go, php


def indexer_section():
    """The table of the programs of the users."""
    lines = ["| Program | Role | Minimum version | Tested / pinned | Languages |", "|---|---|---|---|---|"]
    for (prog, role), r in sorted(collect_tools().items(), key=lambda kv: (kv[0][1] != "indexer", kv[0][0])):
        lines.append(f"| {prog} | {role} | {', '.join(sorted(r['min']))} | {', '.join(sorted(r['tested']))} | {', '.join(r['langs'])} |")
    go, php = install_pins()
    return lines + ["", f"Install pins named in the install hints: scip-go v{go}, scip-php v{php}; see `docs/manual/en/indexers.md`."]


def dockerfile_lines(path):
    """The Dockerfile without comment lines and with line continuations joined."""
    text = "\n".join(l for l in path.read_text(encoding=ENC).splitlines() if not l.lstrip().startswith("#"))
    return re.sub(r"\\\s*\n", " ", text)


def apt_packages(text):
    """The packages of every `apt-get install` command, options left out."""
    names = []
    for cmd in re.findall(r"apt-get\s+(?:-\S+\s+)*install\s+([^&;|>\n]+)", text):
        names += [w for w in cmd.split() if not w.startswith("-")]
    return sorted(set(names))


def image_section():
    """What each published image is made of. The base image is that of the last stage; the versions and
    the packages are collected from the whole file (the Dockerfiles have one stage today)."""
    lines = []
    for df in sorted((ROOT / "containers").glob("*/Dockerfile")):
        text = dockerfile_lines(df)
        stages = re.findall(r"^FROM\s+(?:--\S+\s+)?(\S+)", text, re.M)
        if not stages:
            raise SystemExit(f"third_party: no FROM in {df.parent.name}")
        lines.append(f"- `{df.parent.name}`: base image `{stages[-1]}`" + (f" (stage {len(stages)} of {len(stages)})" if len(stages) > 1 else ""))
        lines += [f"  - {a} = {v} (sha256 pinned in the Dockerfile)" for a, v in re.findall(r"^ARG\s+(\w+_VERSION)=(\S+)", text, re.M)]
        apt = apt_packages(text)
        if apt:
            lines.append("  - Ubuntu packages (apt; the version is that of the day of the build): " + " ".join(apt))
    return lines


def workflow_actions():
    """Every pinned GitHub Action as (name, version); an action that is not pinned stops the run."""
    uses = set()
    files = sorted((ROOT / ".github").glob("workflows/*.y*ml")) + sorted((ROOT / ".github").glob("actions/*/action.y*ml"))
    for f in files:
        for line in f.read_text(encoding=ENC).splitlines():
            if line.lstrip().startswith("#"):
                continue
            m = re.search(r"\buses:\s*[\"']?([^\s\"']+)[\"']?(.*)", line)
            if not m or m.group(1).startswith(("./", "docker://")):
                continue
            pinned = re.match(r"(\S+)@[0-9a-f]{40}$", m.group(1)), re.search(r"#\s*(\S+)", m.group(2))
            if not all(pinned):
                raise SystemExit(f"third_party: {f.name}: action {m.group(1)} is not pinned to a commit with a version comment")
            uses.add((pinned[0].group(1), pinned[1].group(1)))
    return sorted(uses)


def ci_section():
    """The GitHub Actions and the other pins of the build."""
    lines = ["| GitHub Action | Version |", "|---|---|"] + [f"| {a} | {v} |" for a, v in workflow_actions()]
    cargo = read("Cargo.toml")
    toolchain = need(tomllib.loads(read("rust-toolchain.toml")), "toolchain", "channel", source="rust-toolchain.toml")
    ab = need(json.loads(read("tools/abaplint-scip/package.json")), "dependencies", source="tools/abaplint-scip/package.json")
    node = need(json.loads(read("web/package.json")), "engines", "node", source="web/package.json")
    pins = ", ".join(f"{k} {v}" for k, v in ab.items())
    edition = find(r'^edition = "(\d+)"', cargo, "edition in Cargo.toml")
    msrv = find(r'^rust-version = "([^"]+)"', cargo, "rust-version in Cargo.toml")
    return lines + ["", f"Other pins: Rust toolchain `{toolchain}` (edition {edition}, minimum version {msrv}); Node.js {node}; {pins} (ABAP indexer tests)."]


def update_section():
    """How to look for updates."""
    return ["## Checking for updates", "",
            "- Rust and web: Dependabot (monthly, `.github/dependabot.yml`). Cargo: one pull request for the minor and patch updates, one for the `gix` family, one for the Tree-sitter crates (these two groups take every kind of update, because their members must keep the same version together), one per other major update (a step of a 0.x crate, for example 0.2 to 0.3, counts as minor and lands in the grouped pull request). At most five pull requests are open per ecosystem. Web: one for minor and patch, one per major. By hand: `cargo update --dry-run`, `cd web && npm outdated`.",
            "- Security and yanked versions: the daily job `deps-daily` runs `cargo audit` and `cargo deny check`.",
            "- GitHub Actions: Dependabot (monthly).",
            "- Not watched by any tool: the programs of section 3 and the C/C++ image; the monthly look at their releases is by hand. A new `scip-clang` needs a new image digest and an edit of both language packs.",
            "- This file is not checked in the CI (see `tools/third_party/generate.py`): run the script after every merge that changes a lock file or a pin.", ""]


def intro(count):
    """The head of the page."""
    return ["# Third-party software", "",
            "<!-- Generated by tools/third_party/generate.py. Do not edit; run the script after every change of a lock file or pin. -->", "",
            "Everything outside this repository that CodeSkimr builds on, with the exact version. The Rust and web parts come from the lock files, so they are exact. CodeSkimr itself is MIT-licensed.", "",
            "## 1. Inside the program (shipped to users)", "", "### Rust crates", "",
            f"{count} crates: the normal and build dependencies of the shipped crates for all platforms (the Windows and macOS crates are in it); test-only crates are not listed. The licences are those that `deny.toml` allows; the daily job checks it.", ""]


def build():
    """The whole text of docs/third-party.md."""
    rows, direct, _ = rust_packages()
    out = intro(len(rows)) + rust_section(rows, direct)
    out += ["", "### Vendored source", "", "| Component | Version | Licence | Place |", "|---|---|---|---|",
            f"| tree-sitter-abap (zooloo303) | commit `{abap_commit()}` | MIT | `crates/adapters/grammar_abap/vendor/` (generated `parser.c` and `scanner.c`, unchanged) |",
            "", "### Browser UI and manual (web/)", ""] + web_section()
    out += ["", "The licence texts of the two fonts are in `web/public/licenses/` and served by the program at `/licenses/`.", "",
            "## 2. Images that we publish (ghcr.io)", ""] + image_section()
    out += ["", "## 3. Programs of the user (not shipped, never installed by CodeSkimr)", "",
            "CodeSkimr starts these programs if the user has installed them (ADR 0033). They are not part of any download of ours, so no licence text of theirs travels with CodeSkimr. The versions are the minimum that CodeSkimr accepts and, where given, the version that passed the tests.", ""]
    out += indexer_section() + ["", "## 4. Build, test and CI tooling (not shipped)", ""] + ci_section() + [""] + update_section()
    return "\n".join(out)


def main():
    """Writes the file, or with `--check` tells whether it is current."""
    text = build()
    if "--check" in sys.argv:
        if not OUT.exists() or OUT.read_bytes().replace(b"\r\n", b"\n") != text.encode(ENC):
            print("docs/third-party.md is stale: run python3 tools/third_party/generate.py", file=sys.stderr)
            return 1
        return 0
    with OUT.open("w", encoding=ENC, newline="\n") as f:
        f.write(text)
    return 0


if __name__ == "__main__":
    sys.exit(main())
