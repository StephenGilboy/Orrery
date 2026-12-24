"""The CI workflows only call check.sh, with a token that can only read."""
import shutil
import tempfile
import unittest
from pathlib import Path

from support import ROOT
from workflow_rules import findings, folder_findings

FOLDER = ROOT / ".github/workflows"


class SecurityWorkflow(unittest.TestCase):
    def test_given_this_repositorys_workflows_when_read_then_they_only_call_check_sh(self):
        self.assertTrue((FOLDER / "check.yml").is_file())
        self.assertEqual(folder_findings(FOLDER), [])

    def test_given_a_second_workflow_beside_the_good_one_when_read_then_it_is_named(self):
        for name in ("other.yml", "other.yaml"):
            with self.subTest(name), tempfile.TemporaryDirectory() as folder:
                shutil.copy(FOLDER / "check.yml", folder)
                Path(folder, name).write_text("on: pull_request_target\njobs: {}\n")
                found = folder_findings(Path(folder))
                self.assertIn(f"{name}: trigger pull_request_target", found)
                self.assertFalse([f for f in found if f.startswith("check.yml")])

    def test_given_each_change_that_does_more_when_read_then_it_is_found(self):
        good = (FOLDER / "check.yml").read_text()
        call = "      - run: ./check.sh\n"
        runner = "    runs-on: ubuntu-24.04\n"
        changes = {
            "a build step": (call, "      - run: cargo build\n" + call),
            "more in the same step": ("./check.sh", "./check.sh && cargo build"),
            "a step that may fail": (call, call + "        continue-on-error: true\n"),
            "a step that may be skipped": (call, call + "        if: false\n"),
            "no gate at all": (call, ""),
            "a container": (runner, runner + "    container: ubuntu:24.04\n"),
            "another runner": (runner, "    runs-on: self-hosted\n"),
            "a wider token": ("contents: read", "contents: write"),
            "a second permission": ("contents: read", "contents: read\n  packages: write"),
            "a wider token for the job": (runner, runner + "    permissions: write-all\n"),
            "no permissions": ("permissions:\n  contents: read\n", ""),
            "an action by tag": ("actions/checkout@", "actions/checkout@v7 # "),
            "another commit of the action": ("checkout@3d3c", "checkout@0000"),
            "another action": ("actions/checkout@", "someone/checkout@"),
            "kept credentials": ("persist-credentials: false", "persist-credentials: true"),
            "a trigger with this repository's rights": ("  pull_request:\n", "  pull_request:\n  pull_request_target:\n"),
            "pull requests left out": ("  pull_request:\n", ""),
            "main left out": ("  push:\n    branches: [main]\n", ""),
            "some pull requests left out": ("  pull_request:\n", "  pull_request:\n    paths: [crates/**]\n"),
        }
        for name, (old, new) in changes.items():
            with self.subTest(name):
                self.assertEqual(good.count(old), 1, f"{old!r} is not in check.yml once")
                self.assertNotEqual(findings(good.replace(old, new)), [])


if __name__ == "__main__":
    unittest.main()
