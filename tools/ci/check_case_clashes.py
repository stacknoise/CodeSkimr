#!/usr/bin/env python3
"""Fail when two tracked paths, or two path prefixes (folders), differ only in case or in Unicode
normalization.

Windows and macOS treat `Preview.tsx` and `preview.ts`-style names, and also the folders
`Foo/` and `foo/`, as the same entry, so a repository containing such a pair cannot be
checked out there. macOS also treats names that differ only in Unicode normalization (a
precomposed umlaut against a base letter plus a combining mark) as one file. Every prefix of every tracked path is compared, not only whole paths.

Exit code 0 = fine, 1 = clashes found.
"""
import collections
import subprocess
import sys
import unicodedata


def prefixes(path):
    """Every path prefix of `path`: `a/b/c.rs` gives `a`, `a/b` and `a/b/c.rs`."""
    parts = path.split("/")
    return ["/".join(parts[: count + 1]) for count in range(len(parts))]


def folded(name):
    """The name as a case- and normalization-insensitive file system sees it."""
    return unicodedata.normalize("NFC", unicodedata.normalize("NFC", name).casefold())


def find_clashes(paths):
    """Groups of different spellings that fold to the same name."""
    spellings = collections.defaultdict(set)
    for path in paths:
        for prefix in prefixes(path):
            spellings[folded(prefix)].add(prefix)
    return [sorted(names) for names in spellings.values() if len(names) > 1]


def tracked_paths():
    """All paths git tracks, unquoted, one per entry."""
    out = subprocess.run(
        ["git", "-c", "core.quotePath=false", "ls-files"],
        check=True, capture_output=True, text=True,
    )
    return out.stdout.splitlines()


def main():
    """Print every clash to stderr; return the exit code."""
    clashes = find_clashes(tracked_paths())
    for names in clashes:
        print("Paths that differ only in case or normalization:", *names, file=sys.stderr)
    return 1 if clashes else 0


if __name__ == "__main__":
    sys.exit(main())
