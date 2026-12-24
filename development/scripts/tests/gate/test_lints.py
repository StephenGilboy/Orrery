"""What check.sh refuses in Rust code. Each test plants one line and runs the real script."""
import unittest

from support import SAMPLE, WorkspaceCase

LIB = "crates/sample/src/lib.rs"
IN_TESTS = """\
#[cfg(test)]
mod tests {
    fn first(values: &[u8]) -> u8 {
        *values.first().unwrap()
    }

    #[test]
    fn reads() {
        let text = String::from("1");
        assert_eq!(first(&[1]), text.parse::<u8>().expect("a number"));
        if text.is_empty() {
            panic!("empty");
        }
    }
}
"""


def function(body, signature="pub fn planted(value: Option<u8>) -> u8"):
    return f"{SAMPLE}\n/// Planted by a test.\n{signature} {{\n    {body}\n}}\n"


class Lints(WorkspaceCase):
    def test_given_a_clean_workspace_when_checked_then_it_passes_and_names_every_step(self):
        code, out = self.check()
        self.assertEqual(code, 0, out)
        self.assertEqual(out.splitlines()[-1], "OK")
        steps = [line[4:] for line in out.splitlines() if line.startswith("==> ")]
        self.assertEqual(steps, ["settings", "format", "lint", "process ban", "tests", "gate suite"])

    def test_given_unformatted_code_when_checked_then_the_format_step_fails(self):
        self.write(LIB, SAMPLE + "\n/// Planted.\npub fn planted( ) {}\n")
        self.assert_refused("format", "planted")

    def test_given_a_failing_test_when_checked_then_the_tests_step_fails(self):
        self.write(LIB, SAMPLE + "\n#[cfg(test)]\nmod tests {\n    #[test]\n    fn fails() {\n        assert_eq!(1 + 1, 3);\n    }\n}\n")
        self.assert_refused("tests", "tests::fails")

    def test_given_a_failing_test_behind_a_feature_or_in_a_file_of_its_own_when_checked_then_the_tests_step_fails(self):
        failing = "#[test]\nfn fails() {\n    assert_eq!(1 + 1, 3);\n}\n"
        for gate in ("#![cfg(test)]\n", '#![cfg(all(test, feature = "extra"))]\n'):
            with self.subTest(gate):
                self.write("crates/sample/tests/failing.rs", f"//! Planted.\n{gate}\n{failing}")
                self.assert_refused("tests", "fails")

    def test_given_a_failing_example_in_a_doc_comment_when_checked_then_the_tests_step_fails(self):
        self.write(LIB, f"{SAMPLE}\n/// Planted.\n/// ```\n/// assert_eq!(1 + 1, 3);\n/// ```\npub fn planted() {{}}\n")
        self.assert_refused("tests", "planted")

    def test_given_a_plain_warning_when_checked_then_it_fails(self):
        self.write(LIB, SAMPLE + "\nfn planted() {}\n")
        self.assert_refused("lint", "function `planted` is never used")

    def test_given_a_public_item_without_a_doc_comment_when_checked_then_it_fails(self):
        self.write(LIB, SAMPLE + "\npub fn planted() {}\n")
        self.assert_refused("lint", "missing documentation")

    def test_given_unwrap_outside_tests_when_checked_then_it_fails(self):
        self.write(LIB, function("value.unwrap()"))
        self.assert_refused("lint", "used `unwrap()`")

    def test_given_unwrap_behind_a_feature_when_checked_then_it_fails(self):
        self.write(LIB, function("value.unwrap()").replace("pub fn", '#[cfg(feature = "extra")]\npub fn'))
        self.assert_refused("lint", "used `unwrap()`")

    def test_given_a_banned_line_under_an_allow_when_checked_then_it_fails(self):
        nothing = "pub fn planted()"
        for lint, planted in {
            "clippy::unwrap_used": function("value.unwrap()"),
            "clippy::panic": function('panic!("planted")', nothing),
            "clippy::disallowed_types": function('let _ = std::process::Command::new("true");', nothing),
            "clippy::disallowed_methods": function("std::process::exit(1)", nothing),
            "unsafe_code": function("unsafe { value.unwrap_unchecked() }"),
        }.items():
            with self.subTest(lint):
                self.write(LIB, planted.replace("pub fn", f"#[allow({lint})]\npub fn"))
                self.assert_refused("lint", f"allow({lint}) incompatible with previous forbid")

    def test_given_expect_outside_tests_when_checked_then_it_fails(self):
        self.write(LIB, function('value.expect("a value")'))
        self.assert_refused("lint", "used `expect()`")

    def test_given_panic_outside_tests_when_checked_then_it_fails(self):
        self.write(LIB, function('panic!("planted")', "pub fn planted()"))
        self.assert_refused("lint", "`panic` should not be present")

    def test_given_unwrap_expect_and_panic_inside_tests_when_checked_then_it_passes(self):
        self.write(LIB, f"{SAMPLE}\n{IN_TESTS}")
        self.write("crates/sample/tests/reading.rs", f"//! An integration test with a helper.\n#![cfg(test)]\n\n{IN_TESTS}")
        code, out = self.check()
        self.assertEqual(code, 0, out)

    def test_given_an_unsafe_block_when_checked_then_it_fails(self):
        self.write(LIB, function("unsafe { value.unwrap_unchecked() }"))
        self.assert_refused("lint", "usage of an `unsafe` block")

    def test_given_an_unsafe_block_in_a_test_when_checked_then_it_fails(self):
        self.write(LIB, f"{SAMPLE}\n{IN_TESTS}".replace("*values.first().unwrap()", "unsafe { *values.get_unchecked(0) }"))
        self.assert_refused("lint", "usage of an `unsafe` block")


class ProcessBan(WorkspaceCase):
    def test_given_a_command_when_checked_then_it_fails(self):
        self.write(LIB, function('let _ = std::process::Command::new("true");', "pub fn planted()"))
        self.assert_refused("lint", "disallowed type `std::process::Command`")

    def test_given_a_renamed_command_in_a_test_when_checked_then_it_fails(self):
        planted = IN_TESTS.replace("    fn first", "    use std::process::Command as Runner;\n\n    fn first")
        planted = planted.replace("        let text", '        let _ = Runner::new("true");\n        let text')
        self.write(LIB, f"{SAMPLE}\n{planted}")
        self.assert_refused("lint", "disallowed type `std::process::Command`")

    def test_given_exit_when_checked_then_it_fails(self):
        self.write(LIB, function("std::process::exit(1)", "pub fn planted()"))
        self.assert_refused("lint", "disallowed method `std::process::exit`")

    def test_given_a_command_handed_out_by_a_dependency_when_it_is_started_then_it_fails(self):
        self.stand_in("runner", 'pub fn make() -> std::process::Command {\n    std::process::Command::new("true")\n}\n')
        self.write(LIB, function("let _ = runner::make().spawn();", "pub fn planted()"))
        self.assert_refused("lint", "disallowed method `std::process::Command::spawn`")
        replaced = "let _ = std::os::unix::process::CommandExt::exec(&mut runner::make());"
        self.write(LIB, function(replaced, "pub fn planted()"))
        self.assert_refused("lint", "disallowed method `std::os::unix::process::CommandExt::exec`")

    def test_given_a_tokio_command_when_checked_then_it_fails(self):
        self.stand_in("tokio", "pub mod process {\n    pub struct Command;\n}\n")
        self.write(LIB, function("command", "pub fn planted(command: tokio::process::Command) -> tokio::process::Command"))
        self.assert_refused("lint", "disallowed type `tokio::process::Command`")

    def test_given_an_exit_code_when_checked_then_it_fails(self):
        self.write(LIB, function("std::process::ExitCode::SUCCESS", "pub fn planted() -> std::process::ExitCode"))
        self.assert_refused("process ban", f"{LIB}:4: ")

    def test_given_a_command_that_only_macos_compiles_when_checked_then_it_fails(self):
        planted = function('let _ = std::process::Command::new("open");', "pub fn planted()")
        self.write(LIB, planted.replace("pub fn", '#[cfg(target_os = "macos")]\npub fn'))
        self.assert_refused("process ban", f"{LIB}:6: ")


if __name__ == "__main__":
    unittest.main()
