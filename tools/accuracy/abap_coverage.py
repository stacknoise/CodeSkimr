#!/usr/bin/env python3
"""How far the ABAP references of CodeSkimr go on the public corpus (abap2xlsx, ADR 0178).

No tool of the language answers where a symbol is used (there is no ABAP compiler to ask offline),
so this script counts from the source text instead, independent of the grammar and of the queries:

1. Coverage: every word of the source that names a class or an interface of the project (or, after
   `=>`, a method or constant) is looked up in the stored references of its line, by the way it is
   written (`TYPE REF TO name`, `name=>`, `INHERITING FROM name`, ...). A word without a stored
   reference on its line counts as missing.
2. Receivers: for `obj->method( )` where `obj` has exactly one declared `TYPE REF TO` in the file,
   the method is searched in that class and its bases (read from the definitions) and compared
   with the target that was stored.

    python3 tools/accuracy/abap_coverage.py --codeskimr target/debug/codeskimr
    python3 tools/accuracy/abap_coverage.py --codeskimr target/debug/codeskimr --level2 --npm-prefix /path/to/prefix

A call `obj->method( )` is judged by the receiver part only: whether it finds the method depends
on the declared type, and an object of a type outside the project must find nothing.
"""
import argparse, collections, os, re, shutil, sqlite3, subprocess, sys, tempfile, tomllib
from pathlib import Path

ROOT = Path(__file__).resolve().parents[2]
SHAPES = [  # (label, regex on the text before the word, regex on the text after it)
    ("type ref to", r"ref\s+to\s*$", ""),
    ("type", r"\btype\s*$", ""),
    ("new", r"\bnew\s*$", ""),
    ("inherit", r"(inheriting\s+from|interfaces)\s*:?\s*$", ""),
    ("raising", r"(raising|catch)\s*$", ""),
    ("class=>", "", r"\s*=>"),
    ("iface~", "", r"\s*~"),
    ("=>name(", r"=>\s*$", r"\s*\("),
    ("=>name", r"=>\s*$", ""),
]


def blank(source):
    lines = []
    for line in source.split("\n"):
        if line.startswith("*"):
            lines.append("")
            continue
        line = re.sub(r"'[^']*'", "''", line)
        line = re.sub(r"`[^`]*`", "``", line)
        lines.append(line.split('"')[0])
    return lines


def scan(codeskimr, languages, source, data):
    subprocess.run([codeskimr, "--data-dir", str(data), "--languages", str(languages), "scan", str(source), "--json"],
                   check=True, capture_output=True)
    return stored(data)


def totals(db, snapshot):
    """References of the snapshot by confidence, and how many level 2 verified."""
    print("references of the snapshot")
    for confidence, count, verified in db.execute(
            "select confidence, count(*), sum(verified) from snapshot_references where snapshot_id=? group by confidence order by 2 desc",
            (snapshot,)):
        print(f"  {confidence:10} {count:6}  verified by level 2 {verified or 0:6}")
    print("  total      %6d" % db.execute("select count(*) from snapshot_references where snapshot_id=?", (snapshot,)).fetchone())


def stored(data):
    """Symbols and references of the last snapshot in the data folder."""
    db = sqlite3.connect(max(data.rglob("*.db"), key=lambda p: p.stat().st_size))
    snapshot = db.execute("select max(id) from snapshots").fetchone()[0]
    totals(db, snapshot)
    files = dict(db.execute("select id, path from files where snapshot_id=?", (snapshot,)))
    symbols = {r[0]: r for r in db.execute("select id, kind, name, qualified_name from symbols where snapshot_id=?", (snapshot,))}
    refs = collections.defaultdict(list)
    for to, file, line, kind, confidence in db.execute(
            "select to_symbol, file_id, start_line, kind, confidence from snapshot_references where snapshot_id=?", (snapshot,)):
        refs[(files[file].replace("\\", "/"), line)].append((to, kind, confidence))
    return symbols, refs


def index_names(symbols):
    """The ids of the symbols by name, and those of classes and interfaces by name."""
    by_name, types = collections.defaultdict(list), collections.defaultdict(list)
    for symbol in symbols.values():
        if symbol[1] in ("class", "interface", "method", "constant", "function"):
            by_name[symbol[2]].append(symbol[0])
        if symbol[1] in ("class", "interface"):
            types[symbol[2]].append(symbol[0])
    return by_name, types


def shape_of(line, word):
    """The shape of the use a word stands in, or None for declarations and plain mentions."""
    before, after = line[:word.start()].lower(), line[word.end():]
    return next((label for label, b, a in SHAPES
                 if (not b or re.search(b, before)) and (not a or re.match(a, after))), None)


def line_uses(line, by_name, types):
    """The uses of known names in one line: their shape and the symbols they may mean."""
    for word in re.finditer(r"[A-Za-z_][\w/]*", line):
        name = word.group().lower()
        shape = shape_of(line, word) if name in by_name else None
        if shape is None:
            continue
        # A word after TYPE, NEW, REF TO or in front of => or ~ must be a class or an interface.
        candidates = by_name[name] if shape.startswith("=>name") else types.get(name)
        if candidates:
            yield shape, candidates


def coverage(source, symbols, refs):
    by_name, types = index_names(symbols)
    seen, missing = collections.Counter(), collections.Counter()
    for path in source.rglob("*.abap"):
        rel = str(path.relative_to(source)).replace("\\", "/")
        for number, line in enumerate(blank(path.read_text(errors="replace"))):
            stored = {t for t, _, _ in refs.get((rel, number), ())}
            for shape, candidates in line_uses(line, by_name, types):
                seen[shape] += 1
                if stored.isdisjoint(candidates):
                    missing[shape] += 1
    return seen, missing


def definitions(source):
    methods, bases = collections.defaultdict(set), collections.defaultdict(set)
    for path in source.rglob("*.abap"):
        text = "\n".join(blank(path.read_text(errors="replace")))
        for m in re.finditer(r"(?is)\b(?:class|interface)\s+(\w+)\s+definition(.*?)\bendclass|\binterface\s+(\w+)\b(.*?)\bendinterface", text):
            name, body = (m.group(1) or m.group(3)).lower(), m.group(2) or m.group(4) or ""
            methods[name] |= {x.group(1).lower() for x in re.finditer(r"(?i)\b(?:class-)?methods\s*:?\s*(\w+)", body)}
            bases[name] |= {x.group(1).lower() for x in re.finditer(r"(?i)(?:inheriting\s+from|\binterfaces\s*:?)\s*(\w+)", body)}
    return methods, bases


class ReceiverCheck:
    """Which class a call through a typed reference goes to, by the definitions of the source."""

    def __init__(self, source, symbols):
        self.symbols = symbols
        self.methods, self.bases = definitions(source)

    def owner(self, cls, method, seen=()):
        if cls in seen:
            return None
        if method in self.methods[cls]:
            return cls
        return next((o for b in self.bases[cls] if (o := self.owner(b, method, (*seen, cls)))), None)

    def labels(self, classes, method, stored_refs):
        """The counters one call adds to, for the classes its receiver may have."""
        if len(classes) != 1:
            return []
        cls = next(iter(classes))
        if cls not in self.methods and cls not in self.bases:
            return []  # a type outside the project: nothing should be stored
        home = self.owner(cls, method)
        if not home:
            return []
        stored = [(self.symbols[t][3], c) for t, k, c in stored_refs
                  if self.symbols[t][2] == method and self.symbols[t][1] == "method"]
        if not stored:
            return ["missing"]
        right = any(f"{home}=>{method}" in q.lower() for q, _ in stored)
        return ["right target" if right else "other target",
                "certain" if all(c == "certain" for _, c in stored) else "probable"]


def declared_receivers(lines):
    """The classes each reference variable is declared with."""
    declared = collections.defaultdict(set)
    for m in re.finditer(r"(?i)(!?[\w<>]+|\(\w+\))\s+TYPE\s+REF\s+TO\s+(\w+)", "\n".join(lines)):
        declared[m.group(1).lstrip("!").strip("()").lower()].add(m.group(2).lower())
    return declared


def receivers(source, symbols, refs):
    check = ReceiverCheck(source, symbols)
    result = collections.Counter()
    for path in source.rglob("*.abap"):
        rel = str(path.relative_to(source)).replace("\\", "/")
        lines = blank(path.read_text(errors="replace"))
        declared = declared_receivers(lines)
        for number, line in enumerate(lines):
            for m in re.finditer(r"(?<![\w-])(\w+)\s*->\s*(\w+)\s*\(", line):
                classes = declared.get(m.group(1).lower(), ())
                result.update(check.labels(classes, m.group(2).lower(), refs.get((rel, number), ())))
    return result


def level2(args, project, source, tmp):
    """The same corpus scanned with level 2: the references of abaplint replace those of level 1."""
    sys.path.insert(0, str(Path(__file__).resolve().parent))
    import level2_run
    if args.npm_prefix:
        home = tmp / "home"
        home.mkdir()
        (home / ".npmrc").write_text(f"prefix={args.npm_prefix}\n")
        os.environ["HOME"] = str(home)
    opt = argparse.Namespace(codeskimr=args.codeskimr, languages=args.languages, tools_bin=args.tools_bin, set=args.set)
    _, data, report = level2_run.run("abap", project, source, tmp / "l2", opt)
    print(f"level 2 run: {report['seconds']} s")
    for line in report["lines"]:
        print("  " + line)
    return stored(data)


def main():
    parser = argparse.ArgumentParser(description=__doc__, formatter_class=argparse.RawDescriptionHelpFormatter)
    parser.add_argument("--codeskimr", default=str(ROOT / "target/debug/codeskimr"))
    parser.add_argument("--languages", default=str(ROOT / "languages"), help="folder of the language packs, to compare other queries")
    parser.add_argument("--level2", action="store_true", help="level 2 through the real way (abaplint, ADR 0180): `level2 confirm` and a scan with the indexer; needs node 22.13+ and `@abaplint/core` installed globally (see --npm-prefix)")
    parser.add_argument("--npm-prefix", help="prefix of `npm install --global` that holds @abaplint/core; written to a throw-away .npmrc of the home that codeskimr sees")
    parser.add_argument("--tools-bin", default=".", help="folder put first in the PATH of the level 2 scan")
    parser.add_argument("--set", action="append", default=[], metavar="KEY=VALUE", help="--set of codeskimr for the level 2 scan")
    args = parser.parse_args()
    project = tomllib.loads((ROOT / "corpus/abap/corpus.toml").read_text())["project"]
    checkout = ROOT / "target/corpus/abap" / project["commit"]
    if not (checkout / ".git").exists():
        checkout.parent.mkdir(parents=True, exist_ok=True)
        subprocess.run(["git", "clone", "-q", project["repository"], str(checkout)], check=True)
    subprocess.run(["git", "-C", str(checkout), "checkout", "-q", "-f", project["commit"]], check=True)
    with tempfile.TemporaryDirectory() as tmp:
        source, data = Path(tmp) / "src", Path(tmp) / "data"
        shutil.copytree(checkout / "src", source, ignore=shutil.ignore_patterns("*.xml"))
        if args.level2:
            symbols, refs = level2(args, project, source, Path(tmp))
        else:
            symbols, refs = scan(args.codeskimr, args.languages, source, data)
        seen, missing = coverage(source, symbols, refs)
        print("coverage: words written as a use of a project name, and those without a stored reference")
        for label, _, _ in SHAPES:
            if seen[label]:
                print(f"  {label:12} {seen[label]:5}  missing {missing[label]:5} ({100 * missing[label] / seen[label]:.0f} %)")
        print("receivers: obj->method( ) with one declared class")
        for key, value in sorted(receivers(source, symbols, refs).items()):
            print(f"  {key:14} {value}")


if __name__ == "__main__":
    sys.exit(main())
