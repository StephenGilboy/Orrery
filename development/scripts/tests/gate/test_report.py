"""What check.sh prints about its steps, and that it finds every suite and every spike."""
import unittest

from support import FAILING, NOTHING, WorkspaceCase

STEPS = ["settings", "format", "lint", "lint-escapes", "process-ban", "dependencies", "secrets", "tests", "scripts", "suite:gate"]
SPIKE = '[package]\nname = "ui"\nversion = "0.0.0"\nedition = "2024"\n\n[workspace]\n'
LOCK = 'version = 4\n\n[[package]]\nname = "ui"\nversion = "0.0.0"\n'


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
        self.assertEqual({found[name] for name in STEPS[3:]}, {"not checked"})

    def test_given_one_step_when_checked_then_only_it_is_called_ok(self):
        code, out = self.check("format")
        self.assertEqual((code, out.splitlines()[-1]), (0, "OK: format only"), out)
        self.assertEqual({r for name, r in report(out).items() if name != "format"}, {"not checked"})


class Runner(WorkspaceCase):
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


if __name__ == "__main__":
    unittest.main()
