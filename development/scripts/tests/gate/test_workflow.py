"""The CI workflows only call check.sh, or on macOS three named commands, with a token that can only read."""
import shutil
import tempfile
import tomllib
import unittest
from pathlib import Path

import yaml
from support import ROOT
from workflow_rules import findings, folder_findings

FOLDER = ROOT / ".github/workflows"
CHECK = (FOLDER / "check.yml").read_text()
CALL = "      - run: ./check.sh\n"
LINT = "      - run: cargo clippy --workspace --all-targets --all-features --locked -- -D warnings\n"
BUILD = "      - run: cargo build --workspace --locked\n"
TEST = "      - run: cargo test --workspace --all-targets --all-features --locked\n"
TOKEN = "permissions:\n  contents: read\n"


class WorkflowCase(unittest.TestCase):
    def assert_each_is_found(self, name, good, changes):
        """Every change to a good workflow gives a finding that holds the text beside it."""
        self.assertEqual(findings(name, good), [])
        for change, (old, new, told) in changes.items():
            with self.subTest(change):
                self.assertEqual(good.count(old), 1, f"{old!r} is not in {name} once")
                found = findings(name, good.replace(old, new))
                self.assertTrue([f for f in found if told in f], f"{told!r} is not in {found}")


class SecurityWorkflow(WorkflowCase):
    def test_given_this_repositorys_workflows_when_read_then_nothing_is_found(self):
        for name in ("check.yml", "macos.yml"):
            self.assertTrue((FOLDER / name).is_file(), name)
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
        runner = "    runs-on: ubuntu-24.04\n"
        self.assert_each_is_found("check.yml", CHECK, {
            "a build step": (CALL, "      - run: cargo build\n" + CALL, "step"),
            "more in the same step": ("./check.sh\n", "./check.sh && cargo build\n", "step"),
            "a step that may fail": (CALL, CALL + "        continue-on-error: true\n", "step"),
            "a step that may be skipped": (CALL, CALL + "        if: false\n", "step"),
            "no gate at all": (CALL, "", "never calls check.sh"),
            "a container": (runner, runner + "    container: ubuntu:24.04\n", "container"),
            "another runner": (runner, "    runs-on: self-hosted\n", "runner self-hosted"),
            "a wider token": ("contents: read", "contents: write", "permissions"),
            "a second permission": ("contents: read", "contents: read\n  packages: write", "permissions"),
            "a wider token for the job": (runner, runner + "    permissions: write-all\n", "permissions"),
            "no permissions": (TOKEN, "", "permissions"),
            "an action by tag": ("actions/checkout@", "actions/checkout@v7 # ", "step"),
            "another commit of the action": ("checkout@3d3c", "checkout@0000", "step"),
            "another action": ("actions/checkout@", "someone/checkout@", "step"),
            "kept credentials": ("persist-credentials: false", "persist-credentials: true", "step"),
            "a trigger with this repository's rights": (
                "  pull_request:\n", "  pull_request:\n  pull_request_target:\n", "trigger pull_request_target"),
            "pull requests left out": ("  pull_request:\n", "", "every pull request"),
            "main left out": ("  push:\n    branches: [main]\n", "", "every push to main"),
            "some pull requests left out": (
                "  pull_request:\n", "  pull_request:\n    paths: [crates/**]\n", "every pull request"),
        })


class SecurityCache(WorkflowCase):
    """What one check leaves for the next is compiled code, so only main may leave it (D-105)."""

    def test_given_each_wider_use_of_the_cache_when_read_then_it_is_found(self):
        steps = yaml.safe_load(CHECK)["jobs"]["check"]["steps"]
        self.assertEqual(len(steps), 4)
        restore = CHECK[CHECK.index("      - uses: actions/cache/restore@"):CHECK.index(CALL)]
        save = CHECK[CHECK.index("      - uses: actions/cache/save@"):]
        condition = "github.event_name == 'push' && "
        changes = {
            "saved on a pull request": (condition, "", "step"),
            "saved though the check failed": (condition, "always() && " + condition, "step"),
            "saved with no condition": (save, save.replace(save.splitlines(True)[1], ""), "step"),
            "an older key as well": (restore, restore + "          restore-keys: gate-\n", "step"),
            "the action that does both": ("actions/cache/restore@", "actions/cache@", "step"),
            "another commit to restore": ("cache/restore@55cc", "cache/restore@0000", "step"),
            "another commit to save": ("cache/save@55cc", "cache/save@0000", "step"),
            "main reads one too": ("lookup-only: ${{ github.event_name == 'push' }}", "lookup-only: false", "step"),
            "kept only after the check": (restore + CALL, CALL + restore, "before check.sh"),
            "saved before the check": (CALL + save, save + CALL, "after check.sh"),
        }
        for step, text in (("restore", restore), ("save", save)):
            for change, old, new in (
                ("our own code", "            !target/gate/build/debug/build/app\n", ""),
                ("the whole folder", "debug/build/*\n", "debug/build\n"),
                ("another folder", "            target/gate/cargo/registry/index\n", "            ~/.ssh\n"),
            ):
                self.assertEqual(text.count(old), 1, old)
                changes[f"{step}: {change}"] = (text, text.replace(old, new), "step")
        self.assert_each_is_found("check.yml", CHECK, changes)

    def test_given_the_folders_of_a_check_when_kept_then_ours_are_not_among_them(self):
        crates = [tomllib.loads(p.read_text())["package"]["name"] for p in ROOT.glob("crates/*/Cargo.toml")]
        self.assertGreater(len(crates), 1)
        kept = [step["with"]["path"].split() for step in yaml.safe_load(CHECK)["jobs"]["check"]["steps"]
                if "cache" in step.get("uses", "")]
        self.assertEqual(len(kept), 2)
        self.assertEqual(kept[0], kept[1])
        with tempfile.TemporaryDirectory() as folder:
            build = Path(folder, "target/gate/build/debug/build")
            for name in [*crates, "egui", "app-of-another"]:
                (build / name / "0123").mkdir(parents=True)
            for name in ("index", "cache", "src"):
                Path(folder, "target/gate/cargo/registry", name).mkdir(parents=True)
            self.assertEqual(matched(Path(folder), kept[0]), [
                "target/gate/build/debug/build/app-of-another",
                "target/gate/build/debug/build/egui",
                "target/gate/cargo/registry/cache",
                "target/gate/cargo/registry/index",
            ])


class SecurityMacos(WorkflowCase):
    def test_given_each_change_to_the_macos_workflow_when_read_then_it_is_found(self):
        good = (FOLDER / "macos.yml").read_text()
        runner = "    runs-on: macos-26\n"
        changes = {
            "a runner that is billed": (runner, "    runs-on: macos-26-xlarge\n", "runner macos-26-xlarge"),
            "a runner that moves by itself": (runner, "    runs-on: macos-latest\n", "runner macos-latest"),
            "a Linux runner": (runner, "    runs-on: ubuntu-24.04\n", "runner ubuntu-24.04"),
            "no time limit": ("    timeout-minutes: 30\n", "", "timeout-minutes"),
            "a wider token": ("contents: read", "contents: write", "permissions"),
            "an environment": (runner, runner + "    env: {RUSTFLAGS: --cap-lints=allow}\n", "key 'env'"),
            "an action by tag": ("actions/checkout@", "actions/checkout@v7 # ", "step"),
            "kept credentials": ("persist-credentials: false", "persist-credentials: true", "step"),
            "another command": (BUILD, BUILD + "      - run: brew install jq\n", "brew install jq"),
            "another action": (BUILD, BUILD + "      - uses: someone/thing@0123\n", "someone/thing"),
            "the gate itself": (BUILD, BUILD + CALL, "./check.sh"),
            "a cache": (BUILD, BUILD + CHECK[CHECK.index("      - uses: actions/cache/restore@"):CHECK.index(CALL)],
                        "actions/cache/restore"),
            "a warning let through": (" -- -D warnings", "", "step"),
            "a step that may fail": (TEST, TEST + "        continue-on-error: true\n", "step"),
            "a step that may be skipped": (TEST, TEST + "        if: false\n", "step"),
        }
        for step in (LINT, BUILD, TEST):
            command = step.split("run: ")[1].strip()
            changes[f"without {command}"] = (step, "", f"never runs {command}")
            changes[f"more than {command}"] = (step, step.replace("\n", " && true\n"), "step")
        self.assert_each_is_found("macos.yml", good, changes)

    def test_given_what_macos_may_do_in_any_other_workflow_when_read_then_it_is_found(self):
        for name in ("check.yml", "other.yml"):
            changes = {step: (CALL, CALL + step, "step") for step in (LINT, BUILD, TEST)}
            changes["its runner"] = ("ubuntu-24.04", "macos-26", "runner macos-26")
            self.assert_each_is_found(name, CHECK, changes)


def matched(root, patterns):
    """What the cache action packs: what each line names, and nothing about what lies below it."""
    found = set()
    for pattern in patterns:
        names = {p.relative_to(root).as_posix() for p in root.glob(pattern.removeprefix("!"))}
        found = found - names if pattern.startswith("!") else found | names
    return sorted(found)


if __name__ == "__main__":
    unittest.main()
