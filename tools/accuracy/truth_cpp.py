#!/usr/bin/env python3
"""Independent symbol count of a C or C++ corpus with clang (ADR 0174), not with Tree-sitter.

The counts of `corpus/c` and `corpus/cpp` are compared with what the compiler front end sees:
every source file is parsed with `clang -fsyntax-only -Xclang -ast-dump=json`, the declarations
that lie in the project (not in system headers, not in skipped folders) are counted once per
place, whatever number of files include the header. Object-like macros with a value come from the
preprocessor (`-E -dD`), because they are not in the syntax tree.

Usage: truth_cpp.py ROOT LANGUAGE [--include DIR]... [--std STD] [--skip NAME]... [--ext EXT]... [--names FILE]
`--names FILE` also writes every counted declaration (kind, file, line, name) as JSON lines, for
the comparison by name; the last field says that a macro expansion declares it, so that no text of
the file names it.
The skipped folder names and extensions are those of the corpus.toml of the language.
"""
import argparse
import json
import os
import re
import subprocess
import sys
from collections import Counter

FUNCTION_KINDS = {"FunctionDecl"}
METHOD_KINDS = {"CXXMethodDecl", "CXXConstructorDecl", "CXXDestructorDecl", "CXXConversionDecl"}
RECORD_KINDS = {"CXXRecordDecl", "RecordDecl", "ClassTemplatePartialSpecializationDecl"}
ALIAS_KINDS = {"TypedefDecl", "TypeAliasDecl"}
SCOPE_KINDS = {"TranslationUnitDecl", "NamespaceDecl", "LinkageSpecDecl"}


def sources(root, skip, exts):
    found = []
    for folder, dirs, names in os.walk(root):
        dirs[:] = sorted(d for d in dirs if d not in skip and d != ".git")
        for name in sorted(names):
            if name.rsplit(".", 1)[-1] in exts:
                found.append(os.path.join(folder, name))
    return found


class Walker:
    """Counts the declarations of one syntax tree; `seen` holds the places counted so far."""

    def __init__(self, root, seen, counts):
        self.root, self.seen, self.counts = os.path.realpath(root), seen, counts
        self.file = None
        self.line = 0
        self.names = []
        self.from_macro = False
        self.in_closure = False
        self.current = (None, 0, 0)

    def take(self, part):
        """Follows one location of the JSON; the file and line of the one before it are not repeated."""
        if "file" in part:
            self.file = part["file"]
        if "line" in part:
            self.line = part["line"]
        return (self.file, self.line, part.get("col", 0))

    def place(self, node):
        """The place of a declaration (its name). Every location of the node is read in the order
        the JSON writes it (`loc`, then the begin and end of `range`), so that the omitted parts
        are known."""
        found = None
        loc = node.get("loc", {})
        self.from_macro = "expansionLoc" in loc
        for part in (loc.get("spellingLoc"), loc.get("expansionLoc"), loc if "col" in loc else None):
            if part:
                found = self.take(part)
        for part in (node.get("range", {}).get("begin", {}), node.get("range", {}).get("end", {})):
            for sub in (part.get("spellingLoc"), part.get("expansionLoc"), part if "col" in part else None):
                if sub:
                    self.take(sub)
        return found or (self.file, self.line, 0)

    def inside(self, place):
        path = place[0]
        return bool(path) and os.path.realpath(path).startswith(self.root + os.sep)

    def count(self, kind, node):
        place = self.current
        if node.get("isImplicit") or not self.inside(place) or (kind, place) in self.seen:
            return
        self.seen.add((kind, place))
        self.counts[kind] += 1
        self.names.append((kind, os.path.relpath(place[0], self.root), place[1], node.get("name", ""), self.from_macro))

    def walk(self, node, parent_kind):
        self.current = self.place(node)  # every node, counted or not, keeps the omitted parts known
        kind = node.get("kind", "")
        name = node.get("name", "")
        children = node.get("inner", [])
        # The closure type of a lambda expression and its call operator are no declarations of the
        # code: the record under a `LambdaExpr` is not counted and neither are its members.
        closure = kind in RECORD_KINDS and parent_kind == "LambdaExpr"
        if not (closure or self.in_closure):
            self.visit(kind, name, node, parent_kind)
        was, self.in_closure = self.in_closure, self.in_closure or closure
        for child in children:
            if isinstance(child, dict):
                self.walk(child, kind)
        self.in_closure = was

    def visit(self, kind, name, node, parent):
        has_body = any(c.get("kind") == "CompoundStmt" for c in node.get("inner", []) if isinstance(c, dict))
        if kind in RECORD_KINDS and name and node.get("completeDefinition") and node.get("tagUsed"):
            self.count(node["tagUsed"], node)
        elif kind == "EnumDecl" and name and node.get("inner"):
            self.count("enum", node)
        elif kind == "EnumConstantDecl":
            self.count("enum_member", node)
        elif kind == "FieldDecl" and name:
            self.count("field", node)
        elif kind == "NamespaceDecl" and name:
            self.count("namespace", node)
        elif kind in ALIAS_KINDS:
            self.count("type_alias", node)
        elif kind in METHOD_KINDS or kind in FUNCTION_KINDS:
            self.function(kind, node, has_body, parent)
        elif kind == "VarDecl":
            self.variable(node, parent)

    def function(self, kind, node, has_body, parent):
        pure = node.get("pure")
        defaulted = node.get("explicitlyDefaulted") and not node.get("isImplicit")
        if not (has_body or pure or defaulted):
            return
        member = kind in METHOD_KINDS or parent in RECORD_KINDS
        self.count("method" if member else "function", node)

    def variable(self, node, parent):
        type_text = node.get("type", {}).get("qualType", "")
        if parent in RECORD_KINDS:
            self.count("field", node)
        elif parent in SCOPE_KINDS and node.get("inner") and re.search(r"\bconst\b", type_text) and node.get("storageClass") != "extern":
            self.count("constant", node)


def ast_of(path, args):
    cmd = ["clang", "-fsyntax-only", "-Xclang", "-ast-dump=json", "-Wno-everything", *args, path]
    done = subprocess.run(cmd, capture_output=True, text=True, errors="replace")
    if not done.stdout.strip():
        sys.stderr.write(f"no syntax tree for {path}: {done.stderr[:200]}\n")
        return None
    return json.loads(done.stdout)


def macros(path, args, root, seen, counts):
    cmd = ["clang", "-E", "-dD", "-Wno-everything", *args, path]
    done = subprocess.run(cmd, capture_output=True, text=True, errors="replace")
    current = None
    for line in done.stdout.splitlines():
        if line.startswith("#"):
            hit = re.match(r'#\s*(\d+)\s+"([^"]+)"', line)
            if hit:
                current = (int(hit.group(1)), hit.group(2))
                continue
        define = re.match(r"#define\s+([A-Za-z_]\w*)\s+\S", line)
        if define and current and os.path.realpath(current[1]).startswith(os.path.realpath(root) + os.sep):
            place = ("macro", os.path.realpath(current[1]), define.group(1))
            if place not in seen:
                seen.add(place)
                counts["constant"] += 1


def main():
    parser = argparse.ArgumentParser()
    parser.add_argument("root")
    parser.add_argument("language", choices=["c", "cpp"])
    parser.add_argument("--include", action="append", default=[])
    parser.add_argument("--std")
    parser.add_argument("--skip", action="append", default=[])
    parser.add_argument("--ext", action="append", default=[])
    parser.add_argument("--names")
    given = parser.parse_args()
    root = os.path.realpath(given.root)
    args = ["-x", "c" if given.language == "c" else "c++"]
    args += [f"-I{d}" for d in given.include]
    args += [f"-std={given.std}"] if given.std else []
    seen, counts = set(), Counter()
    files = sources(root, set(given.skip), set(given.ext))
    walker = Walker(root, seen, counts)
    for path in files:
        tree = ast_of(path, args)
        if tree:
            walker.walk(tree, "")
        macros(path, args, root, seen, counts)
    counts["files"] = len(files)
    if given.names:
        with open(given.names, "w", encoding="utf-8") as out:
            for row in walker.names:
                out.write(json.dumps(row) + "\n")
    print(json.dumps(dict(sorted(counts.items())), indent=2))


if __name__ == "__main__":
    main()
