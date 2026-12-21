#!/usr/bin/env python3
"""Writes web/public/third-party/licenses.json: the licence texts of everything inside the program.

The tab "Third-party software" of the settings shows this file (ADR 0264). It is built from the same
sources as docs/third-party.md (the crates and web packages that are shipped), but holds the texts:

  * The packages are the Rust crates, the shipped web packages (needs `npm ci` in web/) and the vendored
    ABAP grammar.
  * One text per package, taken from the licence files in the package. For a licence that offers a
    choice ("MIT OR Apache-2.0") the text of the first option in PREFERENCE that the package has is
    used, so a package is covered by one text and the file stays small; a `NOTICE` file is added next
    to an Apache text because that licence demands it.
  * A package without a licence file gets the standard text of its licence with the line
    "Copyright (c) the authors of <name>" and a note that the text is composed, never an invented holder.
  * Packages with the same text are one group (variant B of mock 130).

Usage: python3 tools/third_party/licenses.py          write the file
       python3 tools/third_party/licenses.py --check  exit 1 if the file is stale
"""
import collections
import hashlib
import json
import re
import sys
from pathlib import Path

sys.path.insert(0, str(Path(__file__).resolve().parent))
import generate as g  # noqa: E402

OUT = g.ROOT / "web/public/third-party/licenses.json"
SCHEMA = 1
FILE_NAME = re.compile(r"^(licen[cs]e|copying|unlicense|copyright)", re.I)
NOTICE_NAME = re.compile(r"^notice", re.I)
PREFERENCE = ["MIT", "MIT-0", "ISC", "BSD-2-Clause", "BSD-3-Clause", "Zlib", "Unicode-3.0", "Unlicense", "CC0-1.0", "0BSD", "Apache-2.0"]
# The order matters: a text that quotes the sentence of a simpler licence (the Unicode text contains
# the MIT sentence) must be tried before it.
MARKERS = {
    "Unicode-3.0": "UNICODE LICENSE V3",
    "Apache-2.0": "Apache License",
    "CC0-1.0": "CC0 1.0 Universal",
    "Unlicense": "This is free and unencumbered software",
    "Zlib": "This software is provided 'as-is'",
    "BSD-3-Clause": "Neither the name of",
    "BSD-2-Clause": "Redistributions in binary form must reproduce",
    "MIT": "Permission is hereby granted, free of charge",
    "ISC": "Permission to use, copy, modify, and/or distribute this software for any purpose",
}
MIT_TEXT = """MIT License

Copyright (c) {holder}

Permission is hereby granted, free of charge, to any person obtaining a copy of this software and associated documentation files (the "Software"), to deal in the Software without restriction, including without limitation the rights to use, copy, modify, merge, publish, distribute, sublicense, and/or sell copies of the Software, and to permit persons to whom the Software is furnished to do so, subject to the following conditions:

The above copyright notice and this permission notice shall be included in all copies or substantial portions of the Software.

THE SOFTWARE IS PROVIDED "AS IS", WITHOUT WARRANTY OF ANY KIND, EXPRESS OR IMPLIED, INCLUDING BUT NOT LIMITED TO THE WARRANTIES OF MERCHANTABILITY, FITNESS FOR A PARTICULAR PURPOSE AND NONINFRINGEMENT. IN NO EVENT SHALL THE AUTHORS OR COPYRIGHT HOLDERS BE LIABLE FOR ANY CLAIM, DAMAGES OR OTHER LIABILITY, WHETHER IN AN ACTION OF CONTRACT, TORT OR OTHERWISE, ARISING FROM, OUT OF OR IN CONNECTION WITH THE SOFTWARE OR THE USE OR OTHER DEALINGS IN THE SOFTWARE.
"""
COMPOSED = "composed: the package carries no licence file; standard text, holder named by the package"
COMPOSED_STANDARD = "composed: the package carries no licence file; standard text of its licence"


def parse(tokens):
    """SPDX expression as a tree: ("or", [..]), ("and", [..]) or an id; `tokens` is consumed."""
    node = parse_and(tokens)
    parts = [node]
    while tokens and tokens[0] == "OR":
        tokens.pop(0)
        parts.append(parse_and(tokens))
    return parts[0] if len(parts) == 1 else ("or", parts)


def parse_and(tokens):
    """The AND level of the expression."""
    parts = [parse_atom(tokens)]
    while tokens and tokens[0] == "AND":
        tokens.pop(0)
        parts.append(parse_atom(tokens))
    return parts[0] if len(parts) == 1 else ("and", parts)


def parse_atom(tokens):
    """An id (a WITH exception is dropped) or a parenthesised expression."""
    token = tokens.pop(0)
    if token == "(":
        node = parse(tokens)
        tokens.pop(0)
        return node
    if tokens and tokens[0] == "WITH":
        del tokens[:2]
    return token


def expression_tree(expression):
    """The tree of an SPDX expression ('/' counts as OR, as in old Cargo manifests)."""
    spaced = (expression or "").replace("/", " OR ").replace("(", " ( ").replace(")", " ) ")
    tokens = spaced.split()
    return parse(tokens) if tokens else ("and", [])


def choose_ids(node, available):
    """The ids that cover the package: all parts of an AND, the preferred one of an OR; None if a text is missing."""
    if isinstance(node, str):
        return [node] if node in available else None
    kind, parts = node
    found = [choose_ids(part, available) for part in parts]
    if kind == "and":
        return None if None in found else [i for ids in found for i in ids]
    options = [ids for ids in found if ids is not None]
    return min(options, key=lambda ids: sorted(rank(i) for i in ids)) if options else None


def rank(spdx):
    """Position of a licence id in PREFERENCE; unknown ids come last."""
    return PREFERENCE.index(spdx) if spdx in PREFERENCE else len(PREFERENCE)


def classify(text):
    """The licence id of a text, by its characteristic sentence; '' if unknown."""
    for spdx, marker in MARKERS.items():
        if marker.lower() in text.lower():
            return spdx
    return ""


def package_texts(folder):
    """(licence files, notice files) of a package folder as lists of (name, text)."""
    files = sorted(f for f in folder.iterdir() if f.is_file())
    lic = [(f.name, f.read_text(encoding="utf-8", errors="replace").replace("\r\n", "\n")) for f in files if FILE_NAME.match(f.name)]
    notice = [(f.name, f.read_text(encoding="utf-8", errors="replace").replace("\r\n", "\n")) for f in files if NOTICE_NAME.match(f.name)]
    return lic, notice


def choose(expression, lic, notice):
    """The text that covers the package, and the ids used (joined by ' AND ' if there are several).
    With no usable file the texts of all files are given, never fewer than the licence demands."""
    by_id = {}
    for _, text in lic:
        by_id.setdefault(classify(text), text)
    ids = choose_ids(expression_tree(expression), set(by_id))
    if not ids:
        return "", "\n\n".join(t for _, t in lic)
    texts = [by_id[i] for i in dict.fromkeys(ids)]
    if "Apache-2.0" in ids and notice:
        texts += [t for _, t in notice]
    return " AND ".join(dict.fromkeys(ids)), "\n\n".join(texts)


def holder(pkg):
    """The copyright holder named by the package, or a neutral phrase."""
    authors = [re.sub(r"\s*<[^>]*>", "", a).strip() for a in pkg.get("authors", [])]
    return ", ".join(a for a in authors if a) or f"the authors of {pkg['name']}"


def entry_for(pkg):
    """(text, licence id, note) for one Rust crate."""
    lic, notice = package_texts(Path(pkg["manifest_path"]).parent)
    spdx, text = choose(pkg.get("license"), lic, notice)
    if text:
        return text, spdx, ""
    if choose_ids(expression_tree(pkg.get("license")), {"MIT"}) == ["MIT"]:
        return MIT_TEXT.format(holder=holder(pkg)), "MIT", COMPOSED
    raise SystemExit(f"licenses: {pkg['name']} {pkg['version']} has no licence file and no way to cover it with the MIT text; add its text by hand")


def standard_texts(entries):
    """The most common text of each licence id among the entries: the standard text, which has no holder
    of one package in it (for the licences with a holder line the template is used instead)."""
    counts = {}
    for _, text, spdx, note in entries:
        if spdx and not note and " AND " not in spdx:
            counts.setdefault(spdx, collections.Counter())[text] += 1
    return {spdx: c.most_common(1)[0][0] for spdx, c in counts.items()}


def web_entries(standard):
    """(package, text, licence id, note) of the shipped web packages; needs `npm ci` in web/.
    A package without a licence file (its licence lies in the repository above it) gets the standard text."""
    lock = g.need(json.loads(g.read("web/package-lock.json")), "packages", source="web/package-lock.json")
    rows = []
    for key in sorted(k for k, v in lock.items() if k.startswith("node_modules/") and not v.get("dev") and not v.get("devOptional")):
        name = key.rsplit("node_modules/", 1)[1]
        folder = g.ROOT / "web" / key
        if not folder.is_dir():
            raise SystemExit(f"licenses: {key} is not installed; run `npm ci` in web/ first")
        lic, notice = package_texts(folder)
        spdx, text = choose(lock[key].get("license"), lic, notice)
        note = ""
        if not text:
            spdx = lock[key].get("license", "")
            if spdx == "MIT":
                text, note = MIT_TEXT.format(holder=f"the authors of {name}"), COMPOSED
            elif spdx in standard and spdx != "MIT":
                text, note = standard[spdx], COMPOSED_STANDARD
            else:
                raise SystemExit(f"licenses: {name} has no licence file and no standard text of {spdx} is at hand")
        rows.append(({"name": name, "version": lock[key]["version"], "kind": "web"}, text, spdx or lock[key].get("license", ""), note))
    return rows


def vendored_entries():
    """The vendored ABAP grammar with the licence file that lies next to its source."""
    text = g.read("crates/adapters/grammar_abap/vendor/LICENSE").replace("\r\n", "\n")
    return [({"name": "tree-sitter-abap", "version": g.abap_commit()[:7], "kind": "vendored"}, text, "MIT", "")]


def rust_entries():
    """(package, text, licence id, note) of the shipped Rust crates."""
    rows, _, _ = g.rust_packages()
    out = []
    for pkg in rows:
        text, spdx, note = entry_for(pkg)
        out.append(({"name": pkg["name"], "version": pkg["version"], "kind": "rust"}, text, spdx or pkg["license"], note))
    return out


def build():
    """The JSON document: packages with the same text are one group, the largest groups first."""
    groups = {}
    rust = rust_entries()
    for pkg, text, spdx, note in rust + web_entries(standard_texts(rust)) + vendored_entries():
        key = hashlib.sha256(text.strip().encode()).hexdigest()[:16]
        grp = groups.setdefault(key, {"id": key, "license": spdx, "composed": bool(note), "text": text, "packages": []})
        grp["packages"].append(pkg)
    out = sorted(groups.values(), key=lambda x: (-len(x["packages"]), x["license"], x["id"]))
    for grp in out:
        grp["packages"].sort(key=lambda p: (p["name"], p["version"]))
    return {"schema": SCHEMA, "groups": out}


def main():
    """Writes the file, or with --check tells whether it is current."""
    text = json.dumps(build(), ensure_ascii=False, indent=None, separators=(",", ":")) + "\n"
    if "--check" in sys.argv:
        return 0 if OUT.exists() and OUT.read_bytes() == text.encode("utf-8") else 1
    OUT.parent.mkdir(parents=True, exist_ok=True)
    with OUT.open("w", encoding="utf-8", newline="\n") as f:
        f.write(text)
    return 0


if __name__ == "__main__":
    sys.exit(main())
