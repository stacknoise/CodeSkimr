import unittest

import check_case_clashes as check


class FindClashes(unittest.TestCase):
    def test_distinct_paths_pass(self):
        self.assertEqual(check.find_clashes(["a/b.rs", "a/c.rs", "d.rs"]), [])

    def test_same_path_listed_twice_passes(self):
        self.assertEqual(check.find_clashes(["a/b.rs", "a/b.rs"]), [])

    def test_files_differing_in_case_fail(self):
        self.assertEqual(check.find_clashes(["a/Preview.tsx", "a/preview.tsx"]),
                         [["a/Preview.tsx", "a/preview.tsx"]])

    def test_folders_differing_in_case_fail(self):
        clashes = check.find_clashes(["Foo/a.rs", "foo/b.rs"])
        self.assertEqual(clashes, [["Foo", "foo"]])

    def test_nested_folder_clash_fails(self):
        clashes = check.find_clashes(["x/Foo/a.rs", "x/foo/b.rs"])
        self.assertEqual(clashes, [["x/Foo", "x/foo"]])

    def test_file_and_folder_of_same_name_fail(self):
        clashes = check.find_clashes(["Foo", "foo/x.rs"])
        self.assertEqual(clashes, [["Foo", "foo"]])

    def test_names_differing_only_in_normalization_fail(self):
        precomposed = "a/caf\u00e9.rs"
        decomposed = "a/cafe\u0301.rs"
        self.assertEqual(check.find_clashes([precomposed, decomposed]),
                         [sorted([precomposed, decomposed])])

    def test_normalization_and_case_together_fail(self):
        clashes = check.find_clashes(["\u00c9cole/a.rs", "e\u0301cole/b.rs"])
        self.assertEqual(len(clashes), 1)

    def test_the_same_name_in_one_normalization_passes(self):
        self.assertEqual(check.find_clashes(["a/caf\u00e9.rs", "a/caf\u00e9.rs"]), [])


if __name__ == "__main__":
    unittest.main()
