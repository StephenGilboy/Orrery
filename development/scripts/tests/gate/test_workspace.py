"""The seven crates take the workspace's lints and depend only on what the architecture allows."""
import tomllib
import unittest

from support import ROOT

# The table "The crates" in development/architecture.md. The Core's package is core-rules (D-55).
MAY_DEPEND_ON = {
    "core-rules": set(),
    "git": {"core-rules"},
    "index": {"core-rules"},
    "store": {"core-rules"},
    "service": {"core-rules", "git", "index", "store"},
    "app": {"service"},
    "mcp": {"service"},
}


class Workspace(unittest.TestCase):
    def setUp(self):
        self.crates = {}
        for path in sorted((ROOT / "crates").glob("*/Cargo.toml")):
            manifest = tomllib.loads(path.read_text())
            self.crates[manifest["package"]["name"]] = manifest

    def test_given_the_workspace_when_read_then_it_has_the_seven_crates(self):
        self.assertEqual(set(self.crates), set(MAY_DEPEND_ON))

    def test_given_a_crate_when_read_then_it_takes_the_workspaces_lints(self):
        for name, manifest in self.crates.items():
            with self.subTest(name):
                self.assertEqual(manifest.get("lints"), {"workspace": True})

    def test_given_a_crate_when_read_then_it_uses_only_the_crates_it_may(self):
        for name, manifest in self.crates.items():
            with self.subTest(name):
                tables = [manifest, *manifest.get("target", {}).values()]
                used = {d for t in tables for d in {**t.get("dependencies", {}), **t.get("build-dependencies", {})}}
                self.assertLessEqual(used & set(MAY_DEPEND_ON), MAY_DEPEND_ON[name])


if __name__ == "__main__":
    unittest.main()
