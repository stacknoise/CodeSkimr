"""Unit tests of notes.py (run by CI: python3 -m unittest discover -s tools/release)."""
import pathlib
import tempfile
import unittest

import notes


def repository(template: str, own: dict) -> pathlib.Path:
    root = pathlib.Path(tempfile.mkdtemp())
    (root / "docs/release/notes").mkdir(parents=True)
    (root / notes.TEMPLATE).write_text(template, encoding="utf-8")
    for version, text in own.items():
        (root / notes.FOLDER / f"{version}.md").write_text(text, encoding="utf-8")
    return root


class NotesFor(unittest.TestCase):
    def test_template_gets_the_version(self):
        root = repository("codeskimr-{{VERSION}}-linux", {})
        self.assertEqual(notes.notes_for("2.0.0-rc.10", root), "codeskimr-2.0.0-rc.10-linux")

    def test_own_file_wins_over_template(self):
        root = repository("codeskimr-{{VERSION}}", {"2.0.0": "Release 2.0.0 is here"})
        self.assertEqual(notes.notes_for("2.0.0", root), "Release 2.0.0 is here")

    def test_template_of_one_version_is_refused(self):
        root = repository("codeskimr-1.0.0-linux", {})
        with self.assertRaises(ValueError):
            notes.notes_for("2.0.0", root)

    def test_text_of_another_version_is_refused(self):
        root = repository("{{VERSION}}", {"2.0.0": "Release 1.0.0"})
        with self.assertRaises(ValueError):
            notes.notes_for("2.0.0", root)

    def test_repository_template_is_a_template(self):
        self.assertIn("2.5.0", notes.notes_for("2.5.0", pathlib.Path(__file__).resolve().parents[2]))


if __name__ == "__main__":
    unittest.main()
