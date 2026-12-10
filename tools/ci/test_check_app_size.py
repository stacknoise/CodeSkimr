import tempfile
import unittest
from pathlib import Path

import check_app_size as check


def write(root, name, text):
    path = root / name
    path.parent.mkdir(parents=True, exist_ok=True)
    path.write_text(text, encoding="utf-8")


class AppSizeTest(unittest.TestCase):
    def test_tests_do_not_count(self):
        with tempfile.TemporaryDirectory() as tmp:
            root = Path(tmp)
            write(root, "crates/app/src/a.rs", "fn a() {}\n#[cfg(test)]\nmod tests {}\n")
            write(root, "crates/app/src/a_tests.rs", "x\ny\n")
            write(root, "crates/app/src/tests.rs", "x\n")
            self.assertEqual(check.measure(root), 1)

    def test_above_the_ceiling_fails(self):
        with tempfile.TemporaryDirectory() as tmp:
            root = Path(tmp)
            write(root, "crates/app/src/a.rs", "a\nb\nc\n")
            write(root, "crates/app/src/ui_commands/x.rs", "a\n")
            size, problems = check.check(root, {"ceiling": 2, "known_files": ["x.rs"]})
            self.assertEqual(size, 4)
            self.assertEqual(len(problems), 1)

    def test_a_new_file_in_ui_commands_fails(self):
        with tempfile.TemporaryDirectory() as tmp:
            root = Path(tmp)
            write(root, "crates/app/src/ui_commands/x.rs", "a\n")
            write(root, "crates/app/src/ui_commands/new.rs", "a\n")
            _, problems = check.check(root, {"ceiling": 10, "known_files": ["x.rs"]})
            self.assertEqual(len(problems), 1)
            self.assertIn("new.rs", problems[0])

    def test_within_the_limits_passes(self):
        with tempfile.TemporaryDirectory() as tmp:
            root = Path(tmp)
            write(root, "crates/app/src/ui_commands/x.rs", "a\n")
            _, problems = check.check(root, {"ceiling": 1, "known_files": ["x.rs"]})
            self.assertEqual(problems, [])


if __name__ == "__main__":
    unittest.main()
