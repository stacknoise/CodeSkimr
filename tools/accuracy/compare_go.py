#!/usr/bin/env python3
"""Compares the symbols of the Go pack with an independent count (ADR 0207).

The pinned checkout of `corpus/go/corpus.toml` is scanned with `codeskimr scan`; the declarations of
the same files are listed by `tools/accuracy/truth_go` (Go standard library, no Tree-sitter). Both
sides are compared by kind, file and name, once per declaration. Module symbols are left out (one per
file on our side).

    python3 tools/accuracy/compare_go.py --codeskimr target/debug/codeskimr [--checkout DIR] [--show 20]

Prints the numbers per kind, the share of the pack that the independent count confirms (precision),
the share of the independent count that the pack found (recall) and examples of the differences.
"""
import argparse, json, shutil, sqlite3, subprocess, sys, tempfile, tomllib
from collections import Counter
from pathlib import Path

ROOT = Path(__file__).resolve().parents[2]
TRUTH = ROOT / "tools/accuracy/truth_go"


def checkout(project):
    path = ROOT / "target/corpus" / project["language"] / project["commit"]
    if not (path / ".git").exists():
        path.parent.mkdir(parents=True, exist_ok=True)
        subprocess.run(["git", "clone", "-q", project["repository"], str(path)], check=True)
    subprocess.run(["git", "-C", str(path), "checkout", "-q", "-f", project["commit"]], check=True)
    return path


def filtered_copy(src, project, dst):
    skip = set(project.get("skip_folders", [])) | {".git"}
    suffixes = tuple(project.get("skip_suffixes", []))
    for file in src.rglob("*.go"):
        rel = file.relative_to(src)
        if not set(rel.parts[:-1]) & skip and not file.name.endswith(suffixes):
            (dst / rel).parent.mkdir(parents=True, exist_ok=True)
            shutil.copy2(file, dst / rel)


def ours(codeskimr, source, data):
    done = subprocess.run([codeskimr, "--data-dir", str(data), "--languages", str(ROOT / "languages"), "scan", str(source), "--json"],
                          capture_output=True, text=True)
    if done.returncode:
        sys.exit(f"the scan failed (exit {done.returncode}): {done.stderr[-2000:]}")
    db = sqlite3.connect(max(data.rglob("*.db"), key=lambda p: p.stat().st_size))
    snapshot = db.execute("select max(id) from snapshots").fetchone()[0]
    files = dict(db.execute("select id, path from files where snapshot_id=?", (snapshot,)))
    rows = db.execute("select file_id, kind, name, start_line from symbols where snapshot_id=?", (snapshot,))
    return [(kind, files[file_id].replace("\\", "/"), name, line) for file_id, kind, name, line in rows if kind != "module"]


def truth(source):
    done = subprocess.run(["go", "run", ".", str(source)], cwd=TRUTH, capture_output=True, text=True)
    if done.returncode:
        sys.exit("truth_go failed: " + done.stderr[-2000:])
    return [(e["kind"], e["file"], e["name"], e["line"] - 1) for e in map(json.loads, done.stdout.splitlines())]


def main():
    parser = argparse.ArgumentParser()
    parser.add_argument("--codeskimr", required=True)
    parser.add_argument("--checkout")
    parser.add_argument("--show", type=int, default=20)
    opt = parser.parse_args()
    project = tomllib.loads((ROOT / "corpus/go/corpus.toml").read_text())["project"]
    src = Path(opt.checkout) if opt.checkout else checkout(project)
    with tempfile.TemporaryDirectory() as tmp:
        copy, data = Path(tmp) / "src", Path(tmp) / "data"
        copy.mkdir(), data.mkdir()
        filtered_copy(src, project, copy)
        mine, theirs = ours(Path(opt.codeskimr).resolve(), copy, data), truth(copy)
    key = lambda s: (s[0], s[1], s[2])
    ours_count, truth_count = Counter(map(key, mine)), Counter(map(key, theirs))
    both = ours_count & truth_count
    only_ours, only_truth = ours_count - truth_count, truth_count - ours_count
    print(f"{'kind':12} {'pack':>6} {'truth':>6} {'both':>6}")
    for kind in sorted({k[0] for k in ours_count} | {k[0] for k in truth_count}):
        n = lambda c: sum(v for k, v in c.items() if k[0] == kind)
        print(f"{kind:12} {n(ours_count):6} {n(truth_count):6} {n(both):6}")
    matched = sum(both.values())
    print(f"precision {matched / sum(ours_count.values()):.2%}  recall {matched / sum(truth_count.values()):.2%}  ({matched} of {sum(ours_count.values())} / {sum(truth_count.values())})")
    for title, diff in (("only in the pack", only_ours), ("only in the independent count", only_truth)):
        print(f"\n{title}: {sum(diff.values())}")
        for (kind, file, name), n in list(diff.items())[: opt.show]:
            print(f"  {kind} {file} {name} x{n}")


if __name__ == "__main__":
    main()
