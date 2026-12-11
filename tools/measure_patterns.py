#!/usr/bin/env python3
"""Measures the pattern detection on the synthetic corpora of corpus/patterns (ADR 0227).

Usage: tools/measure_patterns.py <codeskimr-binary>
Per corpus (`corpus/patterns/<language>/expected.toml`) it scans the folder, lists the places and
prints precision and recall per pattern. A place is right if its symbol is in the `true` list of its
pattern; every other place of a pattern that the file names counts as wrong.
"""
import json
import subprocess
import sys
import tempfile
import tomllib
from pathlib import Path

ROOT = Path(__file__).resolve().parent.parent
CORPORA = ROOT / "corpus" / "patterns"


def run(binary: str, data: str, *args: str) -> str:
    out = subprocess.run([binary, *args, "--data-dir", data], capture_output=True, text=True, check=False)
    return out.stdout


def measure(binary: str, folder: Path) -> dict[str, dict[str, int]]:
    expected = tomllib.loads((folder / "expected.toml").read_text())
    with tempfile.TemporaryDirectory() as data:
        run(binary, data, "scan", str(folder))
        found = json.loads(run(binary, data, "patterns", "--project", str(folder), "--json", "--limit", "1000"))
    wanted = {entry["pattern"]: set(entry["symbols"]) for entry in expected.get("true", [])}
    # Places that the structure justifies but that the lesson of the pattern does not name.
    tolerated = {entry["pattern"]: set(entry["symbols"]) for entry in expected.get("tolerated", [])}
    result: dict[str, dict[str, int]] = {}
    for pattern, names in wanted.items():
        places = {p["qualified_name"].split(".")[-1] for p in found["places"] if p["pattern"] == pattern}
        result[pattern] = {
            "tp": len(names & places),
            "fn": len(names - places),
            "fp": len(places - names - tolerated.get(pattern, set())),
        }
    for entry in expected.get("false", []):
        places = {p["qualified_name"].split(".")[-1] for p in found["places"] if p["pattern"] == entry["pattern"]}
        row = result.setdefault(entry["pattern"], {"tp": 0, "fn": 0, "fp": 0})
        row["fp"] += len(places - wanted.get(entry["pattern"], set()) - tolerated.get(entry["pattern"], set()))
    return result


def main() -> int:
    binary = sys.argv[1]
    for folder in sorted(CORPORA.iterdir()):
        if not (folder / "expected.toml").exists():
            continue
        print(f"== {folder.name}")
        for pattern, row in sorted(measure(binary, folder).items()):
            tp, fn, fp = row["tp"], row["fn"], row["fp"]
            precision = tp / (tp + fp) if tp + fp else 0.0
            recall = tp / (tp + fn) if tp + fn else 0.0
            print(f"{pattern:16} tp={tp:2} fp={fp:2} fn={fn:2} precision={precision:.0%} recall={recall:.0%}")
    return 0


if __name__ == "__main__":
    sys.exit(main())
