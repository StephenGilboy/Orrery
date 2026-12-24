"""The seven crates take the workspace's lints and depend only on what the architecture allows."""
import json
import tomllib
import unittest

from support import ROOT, run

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
        # Cargo gives a dependency its real name, also when the manifest renames it. A dev
        # dependency is left out: tests may use what the crate itself may not.
        code, out = run(["cargo", "metadata", "--no-deps", "--locked", "--format-version", "1"], ROOT)
        self.assertEqual(code, 0, out)
        self.uses = {
            p["name"]: {d["name"] for d in p["dependencies"] if d["kind"] != "dev"} for p in json.loads(out)["packages"]
        }

    def test_given_the_workspace_when_read_then_it_has_the_seven_crates(self):
        self.assertEqual(set(self.crates), set(MAY_DEPEND_ON))

    def test_given_a_crate_when_read_then_it_takes_the_workspaces_lints(self):
        for name, manifest in self.crates.items():
            with self.subTest(name):
                self.assertEqual(manifest.get("lints"), {"workspace": True})

    def test_given_a_crate_when_read_then_it_uses_only_the_crates_it_may(self):
        for name, manifest in self.crates.items():
            with self.subTest(name):
                self.assertLessEqual(self.uses[name] & set(MAY_DEPEND_ON), MAY_DEPEND_ON[name])

    def test_given_the_repositories_made_for_tests_when_built_then_only_their_feature_brings_them(self):
        lib = (ROOT / "crates/git/src/lib.rs").read_text()
        self.assertIn('#[cfg(feature = "fixtures")]\npub mod fixtures;', lib)
        self.assertEqual(self.crates["git"]["features"], {"fixtures": []})


if __name__ == "__main__":
    unittest.main()
