"""Which changed files are Stephen's to merge, whatever the story says."""
import unittest

from support import NAME, ScopeCase

MANIFEST = "crates/core/Cargo.toml"
LINTS = '[workspace.lints.rust]\nunsafe_code = "forbid"\n'
HIS = (
    "requirements/product.md", ".github/workflows/check.yml", "check.sh", "development/scripts/a.py",
    "development/gate/Dockerfile", "clippy.toml", "rust-toolchain.toml",
)


class OwnerPaths(ScopeCase):
    def test_given_an_owner_path_inside_the_storys_paths_then_it_passes_and_is_listed(self):
        self.story("requirements/**", ".github/**", "check.sh", "development/scripts/**", "development/gate/**", "clippy.toml", "rust-toolchain.toml")
        self.assert_passes(*HIS, owner=HIS)

    def test_given_an_owner_path_outside_the_storys_paths_then_it_is_refused_and_listed(self):
        self.assert_outside(*HIS, "crates/core/a.rs", refused=HIS, owner=HIS)

    def test_given_one_in_other_case_then_it_is_still_listed(self):
        changed = ("Check.sh", "Requirements/product.md", "development/Gate/a.py")
        self.assert_outside(*changed, refused=changed, owner=changed)

    def test_given_a_file_in_the_place_of_a_folder_then_it_is_listed(self):
        self.assert_outside("requirements", refused=["requirements"], owner=["requirements"])

    def test_given_names_that_only_start_alike_then_they_are_not_listed(self):
        changed = ("check.sh.md", "clippy.toml.bak", "requirements2/a.md", "development/scripts.md", "docs/check.sh", "crates/core2/clippy.toml")
        self.assert_outside(*changed, refused=changed)

    def test_given_an_owner_path_with_a_refused_name_then_it_is_in_both_lists(self):
        shown = "'.github/workflows/a*.yml'"
        self.assertEqual(self.check(".github/workflows/a*.yml"), (1, [f"outside: {shown}: {NAME}", f"owner: {shown}"], ""))


class Lints(ScopeCase):
    def both(self, before, after):
        return ("--manifest", self.write("before.toml", before), self.write("after.toml", after))

    def test_given_only_another_dependency_then_the_manifest_is_no_owner_path(self):
        args = self.both(LINTS, f"# Why\n[workspace.dependencies]\na = \"=1.0.0\"\n{LINTS}")
        self.assert_passes(MANIFEST, "Cargo.toml", args=args)

    def test_given_a_lint_table_that_differs_then_the_manifest_is_listed(self):
        for before, after in (
            (LINTS, LINTS.replace("forbid", "deny")),
            (LINTS, "[workspace]\n"),
            ("[workspace]\n", LINTS),
            (LINTS, f'{LINTS}[workspace.lints.clippy]\npanic = "allow"\n'),
            (LINTS, f'{LINTS}[lints.clippy]\npanic = "allow"\n'),
        ):
            with self.subTest(before=before, after=after):
                self.assert_passes(MANIFEST, "Cargo.toml", args=self.both(before, after), owner=["Cargo.toml"])

    def test_given_versions_that_cant_be_compared_then_the_manifest_is_listed(self):
        broken = ("lints = [", b"a = '\xff'", "workspace = 1")
        for args in ((), *(self.both(LINTS, text) for text in broken), *(self.both(text, text) for text in broken)):
            with self.subTest(args):
                self.assert_passes(MANIFEST, "Cargo.toml", args=args, owner=["Cargo.toml"])

    def test_given_a_change_of_lints_and_no_changed_manifest_then_nothing_is_listed(self):
        self.assert_passes("docs/map.md", args=self.both(LINTS, ""))


if __name__ == "__main__":
    unittest.main()
