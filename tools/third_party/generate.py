#!/usr/bin/env python3
"""Writes docs/third-party.md: every external program and library that CodeSkimr uses, with versions.

Sources (all read, nothing typed by hand except the licence notes in NOTES):
  Cargo.lock + `cargo metadata`   Rust crates of the product (normal and build dependencies)
  web/package-lock.json           libraries and fonts of the browser UI
  crates/adapters/grammar_abap    vendored ABAP grammar (commit from lib.rs)
  languages/*/language.toml       level 2 indexers and toolchains of the users (minimum / tested versions)
  containers/*/Dockerfile         the images that CodeSkimr publishes
  .github/workflows, tool pins    CI and build tooling

Usage: python3 tools/third_party/generate.py          write the file
       python3 tools/third_party/generate.py --check  exit 1 if the file is stale (for CI)
"""
import json
import re
import subprocess
import sys
import tomllib
from pathlib import Path

ROOT = Path(__file__).resolve().parents[2]
OUT = ROOT / "docs" / "third-party.md"
TOOLS_PREFIX = "tools/"

# Licence-relevant facts that no manifest states. Keep short; the tables carry the rest.
NOTES = {
    "rusqlite": "bundles the C library SQLite (public domain), compiled into the program",
    "tree-sitter": "C runtime of Tree-sitter, compiled into the program",
}


def run(*args):
    return subprocess.run(args, cwd=ROOT, check=True, capture_output=True, text=True).stdout


def rust_packages():
    meta = json.loads(run("cargo", "metadata", "--locked", "--format-version", "1"))
    pk = {p["id"]: p for p in meta["packages"]}
    ws = set(meta["workspace_members"])
    nodes = {n["id"]: n for n in meta["resolve"]["nodes"]}

    def rel(i):
        return str(Path(pk[i]["manifest_path"]).relative_to(ROOT))

    prod = [i for i in ws if not rel(i).startswith(TOOLS_PREFIX)]
    direct_ids = set()
    for i in prod:
        for dep in pk[i]["dependencies"]:
            if dep["kind"] != "dev":
                direct_ids.add(dep["name"])
    seen, stack = set(), list(prod)
    while stack:
        i = stack.pop()
        if i in seen:
            continue
        seen.add(i)
        for d in nodes[i]["deps"]:
            if any(k["kind"] in (None, "build") for k in d["dep_kinds"]):
                stack.append(d["pkg"])
    rows = [pk[i] for i in seen if i not in ws]
    rows.sort(key=lambda p: (p["name"], p["version"]))
    return rows, direct_ids


def md_cell(text):
    return str(text or "").replace("|", "\\|")


def rust_section(rows, direct_ids):
    lines = []
    d = [p for p in rows if p["name"] in direct_ids]
    t = [p for p in rows if p["name"] not in direct_ids]
    lines += [f"### Direct dependencies ({len(d)})", "", "| Crate | Version | Licence | Note |", "|---|---|---|---|"]
    for p in d:
        lines.append(f"| [{p['name']}](https://crates.io/crates/{p['name']}) | {p['version']} | {md_cell(p['license'])} | {NOTES.get(p['name'], '')} |")
    lines += ["", f"### Transitive dependencies ({len(t)})", "", "| Crate | Version | Licence |", "|---|---|---|"]
    for p in t:
        lines.append(f"| {p['name']} | {p['version']} | {md_cell(p['license'])} |")
    return lines


def web_section():
    lock = json.loads((ROOT / "web/package-lock.json").read_text())["packages"]
    pkg = json.loads((ROOT / "web/package.json").read_text())
    lines = ["| Package | Version | Licence | Used for |", "|---|---|---|---|"]
    used = {
        "solid-js": "UI framework (in the bundle)",
        "@fluent/bundle": "texts (de, en) at run time (in the bundle)",
        "@fontsource-variable/inter": "UI font (served with the program)",
        "@fontsource-variable/jetbrains-mono": "code font (served with the program)",
    }
    for name in sorted(pkg["dependencies"]):
        e = lock[f"node_modules/{name}"]
        lines.append(f"| {name} | {e['version']} | {e.get('license', '')} | {used.get(name, '')} |")
    dev = sorted(pkg["devDependencies"])
    lines += ["", "Build and test tools (not shipped): " + ", ".join(f"{n} {lock['node_modules/' + n]['version']}" for n in dev) + "."]
    return lines


def abap_commit():
    src = (ROOT / "crates/adapters/grammar_abap/src/lib.rs").read_text()
    m = re.search(r"commit\s*\n?//!\s*`([0-9a-f]{40})`", src)
    return m.group(1) if m else "see crates/adapters/grammar_abap/src/lib.rs"


def pack_programs(idx):
    """The indexer and the toolchains of one language pack as (program, role, entry) triples."""
    entries = [("indexer", idx.get("tool", {}))] + [("toolchain", t) for t in idx.get("toolchain", [])]
    return [(e["program"], role, e) for role, e in entries if e.get("program")]


def collect_tools():
    tools = {}
    for f in sorted((ROOT / "languages").glob("*/language.toml")):
        idx = tomllib.loads(f.read_text()).get("indexer")
        for prog, role, e in pack_programs(idx or {}):
            row = tools.setdefault((prog, role), {"min": set(), "tested": set(), "langs": []})
            row["min"].update(filter(None, [e.get("min_version")]))
            row["tested"].update(filter(None, [e.get("tested_version")]))
            row["langs"].append(f.parent.name)
    return tools


def indexer_section():
    lines = ["| Program | Role | Minimum version | Tested / pinned | Languages |", "|---|---|---|---|---|"]
    for (prog, role), r in sorted(collect_tools().items(), key=lambda kv: (kv[0][1] != "indexer", kv[0][0])):
        lines.append(f"| {prog} | {role} | {', '.join(sorted(r['min']))} | {', '.join(sorted(r['tested']))} | {', '.join(r['langs'])} |")
    return lines


def image_section():
    df = (ROOT / "containers/indexer-clang/Dockerfile").read_text()
    base = re.search(r"^FROM (\S+)", df, re.M).group(1)
    ver = re.search(r"ARG SCIP_CLANG_VERSION=(\S+)", df).group(1)
    pkgs = re.search(r"--no-install-recommends\s*\\\s*\n\s*([^&]+?)\s*\\?\n", df)
    return [
        f"- Base image: `{base}`",
        f"- scip-clang: {ver} (sha256 pinned in the Dockerfile)",
        f"- Ubuntu packages (apt, version of the day of the build): {pkgs.group(1).replace(chr(92), '').strip() if pkgs else ''}",
        "- Egress proxy image (`containers/egress`): `FROM scratch`, holds only our own Rust program.",
    ]


def ci_section():
    uses = set()
    for f in (ROOT / ".github/workflows").glob("*.yml"):
        for m in re.finditer(r"uses:\s*(\S+)@[0-9a-f]{40}\s*#\s*(\S+)", f.read_text()):
            uses.add((m.group(1), m.group(2)))
    lines = ["| GitHub Action | Version |", "|---|---|"]
    lines += [f"| {a} | {v} |" for a, v in sorted(uses)]
    ab = json.loads((ROOT / "tools/abaplint-scip/package.json").read_text())["dependencies"]
    lines += ["", "Other pins: Rust toolchain `stable` with Rust edition 2024 / MSRV " + re.search(r'rust-version = "([^"]+)"', (ROOT / "Cargo.toml").read_text()).group(1)
              + "; Node.js " + json.loads((ROOT / "web/package.json").read_text())["engines"]["node"]
              + "; " + ", ".join(f"{k} {v}" for k, v in ab.items()) + " (ABAP indexer tests)."]
    return lines


def build():
    rows, direct = rust_packages()
    out = [
        "# Third-party software",
        "",
        "<!-- Generated by tools/third_party/generate.py. Do not edit; run the script after every change of a lock file or pin. -->",
        "",
        "Everything outside this repository that CodeSkimr builds on, with the exact version. The Rust and web parts come from the lock files, so they are exact. `python3 tools/third_party/generate.py --check` fails when this file is stale. CodeSkimr itself is MIT-licensed.",
        "",
        "How to look for updates: see [Checking for updates](#checking-for-updates) at the end.",
        "",
        "## 1. Inside the program (shipped to users)",
        "",
        "### Rust crates",
        "",
        f"{len(rows)} crates (normal and build dependencies of the shipped crates; test-only crates are not listed). All licences are permissive and listed in `deny.toml`.",
        "",
    ]
    out += rust_section(rows, direct)
    out += ["", "### Vendored source", "",
            "| Component | Version | Licence | Place |", "|---|---|---|---|",
            f"| tree-sitter-abap (zooloo303) | commit `{abap_commit()}` | MIT | `crates/adapters/grammar_abap/vendor/` (generated `parser.c` and `scanner.c`, unchanged) |",
            "", "### Browser UI and manual (web/)", ""]
    out += web_section()
    out += ["", "The licence texts of the two fonts are in `web/public/licenses/` and served by the program at `/licenses/`.", "",
            "## 2. Images that we publish (ghcr.io)", ""] + image_section()
    out += ["", "## 3. Programs of the user (not shipped, never installed by CodeSkimr)", "",
            "CodeSkimr starts these programs if the user has installed them (ADR 0033). They are not part of any download of ours, so no licence text of theirs travels with CodeSkimr. The versions are the minimum that CodeSkimr accepts and, where given, the version that passed the tests.", ""]
    out += indexer_section()
    out += ["", "Exact install pins of the user documentation: scip-go v0.2.10 (`go install`), scip-php v0.0.2 (`git clone --branch v0.0.2`), see `docs/manual/en/indexers.md`.",
            "", "## 4. Build, test and CI tooling (not shipped)", ""]
    out += ci_section()
    out += ["", "## Checking for updates", "",
            "- Rust and web: Dependabot (monthly, `.github/dependabot.yml`) opens one pull request for the minor and patch updates and one per major update. By hand: `cargo update --dry-run`, `cd web && npm outdated`.",
            "- Security and yanked versions: the daily job `deps-daily` runs `cargo audit` and `cargo deny check`.",
            "- Level 2 indexers and the C/C++ image: compare section 2 and 3 with the releases of their projects; a new `scip-clang` needs a new image digest and an edit of both language packs.",
            "- GitHub Actions: Dependabot (monthly).", "- Not watched by any tool: the programs of section 3 and the C/C++ image; the monthly look at the releases is by hand.", ""]
    return "\n".join(out)


def main():
    text = build()
    if "--check" in sys.argv:
        if not OUT.exists() or OUT.read_text() != text:
            print("docs/third-party.md is stale: run python3 tools/third_party/generate.py", file=sys.stderr)
            return 1
        return 0
    OUT.write_text(text)
    return 0


if __name__ == "__main__":
    sys.exit(main())
