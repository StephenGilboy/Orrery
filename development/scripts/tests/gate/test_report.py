"""What check.sh prints about its steps, and that it finds every suite and every spike."""
import unittest

from support import FAILING, LOCK, NOTHING, SPIKE, WorkspaceCase

STEPS = ["settings", "backlog", "format", "lint", "lint-escapes", "process-ban", "dependencies", "secrets", "tests", "scripts", "suite:gate"]


def report(out):
    """The closing table as {step: result}, without the seconds."""
    lines = out.splitlines()
    rows = [line.split(maxsplit=1) for line in lines[lines.index("==> report") + 1 : -1]]
    return {name: result for name, result in rows}


class Report(WorkspaceCase):
    def test_given_a_clean_workspace_when_checked_then_every_step_passed_with_its_time(self):
        code, out = self.check()
        self.assertEqual((code, out.splitlines()[-1]), (0, "OK"), out)
        self.assertEqual(list(report(out)), STEPS)
        for name, result in report(out).items():
            self.assertRegex(result, r"^passed in \d+ s$", name)
        self.assertEqual([line[4:] for line in out.splitlines() if line.startswith("==> ")], [*STEPS, "report"])

    def test_given_a_step_that_fails_when_checked_then_the_ones_after_it_are_not_checked(self):
        self.write("crates/sample/src/lib.rs", "//! Planted.\n\nfn planted() {}\n")
        code, out = self.check()
        self.assertEqual((code, out.splitlines()[-1]), (1, "FAILED: lint. To run it alone: ./check.sh lint"), out)
        found = report(out)
        self.assertEqual(list(found), STEPS)
        self.assertRegex(found["settings"], "^passed in")
        self.assertRegex(found["lint"], r"^FAILED in \d+ s$")
        self.assertEqual({found[name] for name in STEPS[4:]}, {"not checked"})

    def test_given_one_step_when_checked_then_only_it_is_called_ok(self):
        code, out = self.check("format")
        self.assertEqual((code, out.splitlines()[-1]), (0, "OK: format only"), out)
        self.assertEqual({r for name, r in report(out).items() if name != "format"}, {"not checked"})


class Runner(WorkspaceCase):
    def test_given_a_fault_in_the_backlog_when_checked_then_backlog_fails(self):
        self.write("development/scripts/backlog-lint.py", "import sys\n\nprint('planted')\nsys.exit(1)\n")
        self.assert_refused("backlog", "planted")

    def test_given_a_failing_script_test_when_checked_then_scripts_fails(self):
        self.write("development/scripts/test_scoreboard.py", FAILING)
        self.assert_refused("scripts", "planted")

    def test_given_no_script_test_at_all_when_checked_then_scripts_fails(self):
        (self.root / "development/scripts/test_nothing.py").unlink()
        self.assert_refused("scripts", "")

    def test_given_a_second_suite_that_fails_when_checked_then_it_fails_by_name(self):
        self.write("development/scripts/tests/backlog-lint/test_some.py", FAILING)
        self.assert_refused("suite:backlog-lint", "planted")
        self.assert_passes("suite:gate")

    def test_given_a_suite_without_a_test_when_checked_then_it_fails(self):
        self.write("development/scripts/tests/empty/notes.py", NOTHING.replace("def test", "def not_a_test"))
        self.assert_refused("suite:empty", "")

    def test_given_no_suite_and_no_spike_when_checked_then_none_is_listed(self):
        self.git(self.root, "rm", "-rq", "development/scripts/tests")
        _, out = self.check("format")
        self.assertEqual(list(report(out)), STEPS[:-1])

    def test_given_spikes_when_one_fails_then_it_fails_by_name(self):
        for folder, wrong in (("spikes/mcp", 2), ("spikes/ui/deeper", 3)):
            self.write(f"{folder}/Cargo.toml", SPIKE)
            self.write(f"{folder}/Cargo.lock", LOCK)
            self.write(f"{folder}/src/lib.rs", f"#[test]\nfn adds() {{\n    assert_eq!(1 + 1, {wrong});\n}}\n")
        self.write("spikes/mcp/target/package/Cargo.toml", "")
        self.assert_passes("spikes/mcp")
        out = self.assert_refused("spikes/ui/deeper", "adds")
        self.assertEqual(list(report(out)), [*STEPS, "spikes/mcp", "spikes/ui/deeper"])

    def test_given_a_test_in_any_part_of_a_spike_when_it_fails_then_the_spike_fails(self):
        self.write("spikes/ui/Cargo.toml", SPIKE + "\n[features]\nextra = []\n")
        self.write("spikes/ui/Cargo.lock", LOCK)
        self.write("spikes/ui/src/main.rs", "fn main() {}\n")
        self.assert_passes("spikes/ui")
        test = "#[test]\nfn fails() {\n    assert_eq!(1 + 1, 3);\n}\n"
        doc = "/// ```\n/// assert_eq!(1 + 1, 3);\n/// ```\npub fn fails() {}\n"
        for path, text in {
            "examples/shown.rs": f"fn main() {{}}\n{test}",
            "benches/timed.rs": f"fn main() {{}}\n{test}",
            "tests/behind.rs": f'#![cfg(feature = "extra")]\n{test}',
            "examples/behind.rs": f'#![cfg(feature = "extra")]\nfn main() {{}}\n{test}',
            "src/lib.rs": doc,
        }.items():
            with self.subTest(path):
                self.write(f"spikes/ui/{path}", text)
                self.assert_refused("spikes/ui", "fails")
                (self.root / "spikes/ui" / path).unlink()


if __name__ == "__main__":
    unittest.main()
