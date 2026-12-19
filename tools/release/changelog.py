#!/usr/bin/env python3
"""Generates a changelog section from the Conventional Commit subjects of squash-merged PRs.

Usage: tools/release/changelog.py <version> [--since <tag-or-commit>] [--until <ref>] [--date YYYY-MM-DD]
Prints one Markdown section to standard output (docs/release.md, step "Changelog").
"""
import argparse
import datetime
import re
import pathlib
import subprocess
import sys
import tomllib

REPO_URL = "https://github.com/stacknoise/CodeSkimr"
SUBJECT = re.compile(r"^(?P<type>[a-z]+)(\((?P<scope>[^)]+)\))?(?P<breaking>!)?: (?P<text>.+)$")
PR_SUFFIX = re.compile(r"\s*\(#(?P<pr>\d+)\)$")
# Order of the groups in the output; a type that is not listed here is reported as an error.
GROUPS = [
    ("feat", "Added"),
    ("fix", "Fixed"),
    ("refactor", "Changed"),
    ("docs", "Documentation"),
    ("test", "Tests"),
    ("chore", "Maintenance"),
]
SEPARATOR = "\x1f"
# CLAUDE.md: commit messages are English. German umlauts are the cheap sign of a German title.
GERMAN_LETTERS = re.compile("[äöüÄÖÜß]")
# English titles for squash commits that were merged with a German PR title, by PR number.
TITLES_FILE = pathlib.Path(__file__).with_name("english-titles.toml")


def load_titles(path=TITLES_FILE):
    """The English titles by PR number (as text); an absent file means none."""
    if not path.exists():
        return {}
    return tomllib.loads(path.read_text(encoding="utf-8")).get("titles", {})


def english_subject(subject, titles):
    """The subject with its title replaced by the English one of its PR number, if there is one."""
    pr = re.search(r"\(#(?P<pr>\d+)\)$", subject)
    if pr and pr.group("pr") in titles:
        return f"{titles[pr.group('pr')]} (#{pr.group('pr')})"
    return subject


def parse_subject(subject):
    """Returns (type, text, pr number or None, breaking) or raises ValueError."""
    match = SUBJECT.match(subject)
    if not match:
        raise ValueError(f"not a Conventional Commit subject: {subject}")
    text = match.group("text")
    if GERMAN_LETTERS.search(text):
        raise ValueError(f"title is not English (CLAUDE.md): {subject}")
    pr = PR_SUFFIX.search(text)
    if pr:
        text = text[: pr.start()]
    return match.group("type"), text.strip(), pr.group("pr") if pr else None, bool(match.group("breaking"))


def read_subjects(since, until):
    """The subjects of the commits on the first-parent line, newest first."""
    rev = f"{since}..{until}" if since else until
    out = subprocess.run(
        ["git", "log", "--first-parent", f"--format=%s{SEPARATOR}%h", rev],
        check=True, capture_output=True, text=True,
    ).stdout
    return [line.split(SEPARATOR) for line in out.splitlines() if line]


def render(version, date, subjects, titles=None):
    """Builds the Markdown section; raises ValueError for subjects that do not parse."""
    known = {kind for kind, _ in GROUPS}
    grouped = {kind: [] for kind in known}
    breaking = []
    titles = load_titles() if titles is None else titles
    for subject, short in subjects:
        kind, text, pr, is_breaking = parse_subject(english_subject(subject, titles))
        if kind not in known:
            raise ValueError(f"unknown type '{kind}': {subject}")
        ref = f" ([#{pr}]({REPO_URL}/pull/{pr}))" if pr else f" (`{short}`)"
        grouped[kind].append(f"- {text}{ref}")
        if is_breaking:
            breaking.append(f"- {text}{ref}")
    lines = [f"## [{version}] - {date}", ""]
    if breaking:
        lines += ["### Breaking changes", "", *breaking, ""]
    for kind, title in GROUPS:
        if grouped[kind]:
            lines += [f"### {title}", "", *grouped[kind], ""]
    return "\n".join(lines)


def main(argv):
    parser = argparse.ArgumentParser(description=__doc__.splitlines()[0])
    parser.add_argument("version")
    parser.add_argument("--since")
    parser.add_argument("--until", default="HEAD")
    parser.add_argument("--date", default=datetime.date.today().isoformat())
    args = parser.parse_args(argv)
    try:
        sys.stdout.write(render(args.version, args.date, read_subjects(args.since, args.until)))
    except ValueError as error:
        sys.stderr.write(f"error: {error}\n")
        return 1
    return 0


if __name__ == "__main__":
    sys.exit(main(sys.argv[1:]))
