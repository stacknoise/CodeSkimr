#!/usr/bin/env python3
"""Independent symbol count of the PHP corpus (ADR 0210): nikic/php-parser against the PHP pack.

`truth_php/names.php` lists the declarations that php-parser sees (not Tree-sitter); the corpus is
scanned with `codeskimr scan`, and the two lists are compared by (kind, file, name). A declaration
counts as found if the scan has a symbol of the same kind, file and name. The scan may have more
(conditional declarations that the parser reads in both branches are in both lists; nothing else is
expected), so only the share of php-parser declarations that the pack found is the figure of
blueprint 17.2.

Usage: truth_php.py [--codeskimr BIN] [--checkout DIR] [--missing N]
The corpus is `corpus/php/corpus.toml`; `composer install` runs once in `truth_php/` (the
dependencies are pinned by its `composer.lock`).
"""
import argparse
import json
import subprocess
import sys
import tempfile
import tomllib
from collections import Counter
from pathlib import Path

sys.path.insert(0, str(Path(__file__).parent))
import measure  # noqa: E402

HERE = Path(__file__).parent
ROOT = measure.ROOT


def php_names(source, skip):
    tool = HERE / "truth_php"
    if not (tool / "vendor/autoload.php").exists():
        subprocess.run(["composer", "install", "--no-interaction", "--no-progress"], cwd=tool, check=True)
    done = subprocess.run(["php", str(tool / "names.php"), str(source), *skip], capture_output=True, text=True, check=True)
    return [json.loads(line) for line in done.stdout.splitlines()]


def pack_names(db):
    snapshot = db.execute("select max(id) from snapshots").fetchone()[0]
    query = "select s.kind, f.path, s.name from symbols s join files f on f.id = s.file_id where s.snapshot_id = ?"
    return Counter((kind, path, name) for kind, path, name in db.execute(query, (snapshot,)))


def main():
    args = argparse.ArgumentParser()
    args.add_argument("--codeskimr", default=str(ROOT / "target/debug/codeskimr"))
    args.add_argument("--checkout", help="checkout of the corpus project instead of the pinned one")
    args.add_argument("--missing", type=int, default=30, help="how many missing declarations to list")
    given = args.parse_args()
    project = tomllib.loads((ROOT / "corpus/php/corpus.toml").read_text())["project"]
    checkout = Path(given.checkout) if given.checkout else measure.checkout("php", project)
    with tempfile.TemporaryDirectory() as tmp:
        source, data = Path(tmp) / "src", Path(tmp) / "data"
        source.mkdir()
        data.mkdir()
        measure.filtered_copy(checkout, project, source)
        truth = php_names(source, project.get("skip_folders", []))
        ours = pack_names(measure.scan(given.codeskimr, ROOT / "languages", source, data))
    wanted = Counter((row["kind"], row["file"], row["name"]) for row in truth)
    by_kind = Counter()
    found_by_kind = Counter()
    missing = []
    for key, count in wanted.items():
        by_kind[key[0]] += count
        have = min(count, ours.get(key, 0))
        found_by_kind[key[0]] += have
        if have < count:
            missing.append(key)
    total, found = sum(by_kind.values()), sum(found_by_kind.values())
    for kind in sorted(by_kind):
        print(f"{kind:12} {found_by_kind[kind]:5} of {by_kind[kind]:5}")
    print(f"{'all':12} {found:5} of {total:5} = {100 * found / total:.2f} %")
    for key in sorted(missing)[: given.missing]:
        print("missing:", *key)
    return 0 if found * 100 >= total * 99 else 1


if __name__ == "__main__":
    sys.exit(main())
