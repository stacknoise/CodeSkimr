"""Unit tests of licenses.py (run by CI: python3 -m unittest discover -s tools/third_party)."""
import unittest

import licenses


def ids(expression, available):
    """The ids chosen for an expression."""
    return licenses.choose_ids(licenses.expression_tree(expression), set(available))


class Expressions(unittest.TestCase):
    def test_or_picks_the_preferred_option(self):
        self.assertEqual(ids("MIT OR Apache-2.0", ["MIT", "Apache-2.0"]), ["MIT"])

    def test_or_falls_back_to_the_available_option(self):
        self.assertEqual(ids("MIT OR Apache-2.0", ["Apache-2.0"]), ["Apache-2.0"])

    def test_and_needs_all_parts(self):
        self.assertEqual(ids("(MIT OR Apache-2.0) AND Unicode-3.0", ["MIT", "Unicode-3.0"]), ["MIT", "Unicode-3.0"])

    def test_and_with_a_missing_part_is_none(self):
        self.assertIsNone(ids("MIT AND Unicode-3.0", ["MIT"]))

    def test_slash_counts_as_or(self):
        self.assertEqual(ids("MIT/Apache-2.0", ["Apache-2.0"]), ["Apache-2.0"])

    def test_with_exception_is_dropped(self):
        self.assertEqual(ids("Apache-2.0 WITH LLVM-exception", ["Apache-2.0"]), ["Apache-2.0"])

    def test_empty_expression_names_no_ids(self):
        self.assertEqual(ids("", ["MIT"]), [])
        self.assertEqual(ids(None, ["MIT"]), [])


class Texts(unittest.TestCase):
    def test_classify_prefers_unicode_over_mit(self):
        text = "Permission is hereby granted ... UNICODE LICENSE V3 ..."
        self.assertEqual(licenses.classify(text), "Unicode-3.0")

    def test_classify_unknown_text(self):
        self.assertEqual(licenses.classify("nothing"), "")

    def test_apache_notice_is_appended(self):
        apache = "Apache License\nVersion 2.0, January 2004"
        self.assertEqual(licenses.classify(apache), "Apache-2.0")
        used, text = licenses.choose("Apache-2.0", [("LICENSE", apache)], [("NOTICE", "Notice text")])
        self.assertEqual(used, "Apache-2.0")
        self.assertTrue(text.endswith("Notice text"))

    def test_unusable_files_give_all_texts_without_id(self):
        used, text = licenses.choose("MIT", [("LICENSE", "odd"), ("COPYING", "text")], [])
        self.assertEqual(used, "")
        self.assertEqual(text, "odd\n\ntext")


if __name__ == "__main__":
    unittest.main()
