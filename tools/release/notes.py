#!/usr/bin/env python3
"""Prints the text of the release page for one version (docs/release.md, step "Release notes").

Usage: tools/release/notes.py <version> [--root <repository root>]
The text of a version is the file docs/release/notes/<version>.md. A version without such a file gets
the template docs/release/notes-de.md, in which {{VERSION}} stands for the version. The run fails when
the first line is not the heading "# CodeSkimr <version>", so no release page carries the text of another
version.
"""
import argparse
import pathlib
import sys

PLACEHOLDER = "{{VERSION}}"
TEMPLATE = "docs/release/notes-de.md"
FOLDER = "docs/release/notes"


def notes_for(version: str, root: pathlib.Path) -> str:
    """The release text of `version`: its own file, else the template with the version filled in."""
    own = root / FOLDER / f"{version}.md"
    if own.is_file():
        text = own.read_text(encoding="utf-8")
    else:
        template = (root / TEMPLATE).read_text(encoding="utf-8")
        if PLACEHOLDER not in template:
            raise ValueError(f"{TEMPLATE} has no {PLACEHOLDER}: it is the text of one version, not a template")
        text = template.replace(PLACEHOLDER, version)
    heading = f"# CodeSkimr {version}"
    if text.split("\n", 1)[0].strip() != heading:
        raise ValueError(f'the release text does not start with "{heading}"')
    return text


def main() -> int:
    parser = argparse.ArgumentParser(description=__doc__)
    parser.add_argument("version")
    parser.add_argument("--root", default=str(pathlib.Path(__file__).resolve().parents[2]))
    args = parser.parse_args()
    try:
        sys.stdout.write(notes_for(args.version, pathlib.Path(args.root)))
    except (OSError, ValueError) as error:
        print(f"release notes: {error}", file=sys.stderr)
        return 1
    return 0


if __name__ == "__main__":
    sys.exit(main())
