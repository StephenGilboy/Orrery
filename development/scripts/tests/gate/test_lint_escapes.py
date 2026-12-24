"""What a source file can hold to switch a lint or a test off without clippy saying so (D-64)."""
import unittest

from support import SAMPLE, WorkspaceCase

LIB = "crates/sample/src/lib.rs"
REFUSED = {
    "an allow": "#[allow(clippy::expect_used)]",
    "an allow for the whole file": "#![allow(dead_code)]",
    "an expect": "#[expect(clippy::expect_used)]",
    "spaces": "# [ allow (dead_code)]",
    "an allow under a condition": "#[cfg_attr(all(), allow(clippy::expect_used))]",
    "an allow under a condition for the whole file": "#![cfg_attr(\n    all(),\n    allow(dead_code)\n)]",
    "an expect under a condition": "#[cfg_attr(all(), expect(dead_code))]",
    "a raw name": "#[r#allow(clippy::expect_used)]",
    "a raw name under a condition": "#[cfg_attr(all(), r#allow(clippy::expect_used))]",
    "a comment inside the attribute": "#[allow /* why */ (clippy::expect_used)]",
    "a bracket in a string before it": '#[cfg_attr(all(), doc = "[x]", allow(clippy::expect_used))]',
    "a semicolon in a string before it": '#[cfg_attr(all(), doc = "a; {b}", allow(clippy::expect_used))]',
    "a file of another ending": '#[path = "hidden.inc"] pub mod hidden;',
    "a file of another ending under a condition": '#[cfg_attr(all(), path = "hidden.inc")] pub mod hidden;',
    "a file taken in whole": 'include!("hidden.inc");',
    "a file taken in from a path put together": 'include!(concat!("hidden", ".rs"));',
    "code under the condition clippy": "#[cfg_attr(clippy, derive(Debug))]",
    "an unsafe impl in a doc example": "/// unsafe impl Send for A {}",
    "an unsafe trait in a doc example": "/// unsafe trait A {}",
    "an unsafe extern in a doc example": '/// unsafe extern "C" {}',
    "a skipped test": "#[ignore]",
    "a skipped test with a reason": '#[ignore = "slow"]',
    "a test skipped under a condition": "#[cfg_attr(all(), ignore)]",
    "code that clippy never sees": "#[cfg(not(clippy))]",
    "code that clippy never sees, inside a function": "if cfg!(not(clippy)) {}",
    "unsafe in a doc example": "/// unsafe { read(p) }",
    "unsafe in the file's doc comment": "//! let a = unsafe{ read(p) };",
    "unsafe in a doc block": "/** Reads.\n```\nunsafe fn a() {}\n```\n*/",
}
ALLOWED = {
    "a call to expect": 'let a = text.parse::<u8>().expect("a number");',
    "a call to expect under a condition": '#[cfg_attr(all(), inline)] let a = b.expect("a number");',
    "a file by its path": '#[path = "other.rs"] mod other; include!("made.rs"); const A: &str = include_str!("a.txt");',
    "a variable": 'let path = "a.txt";',
    "a stricter lint": "#[deny(clippy::expect_used)]",
    "a feature": '#[cfg(not(feature = "extra"))]',
    "words": "/// It is unsafe to ignore this, so we allow (almost) nothing.",
    "a condition for something else": '#[cfg_attr(feature = "extra", derive(Debug))]',
}


class LintEscapes(WorkspaceCase):
    def test_given_each_way_to_switch_a_lint_or_a_test_off_when_read_then_it_is_refused(self):
        for name, planted in REFUSED.items():
            with self.subTest(name):
                self.write(LIB, f"{SAMPLE}\n{planted}\n")
                self.assert_refused("lint-escapes", f"{LIB}:3: ")

    def test_given_source_that_switches_nothing_off_when_read_then_it_passes(self):
        for name, planted in ALLOWED.items():
            with self.subTest(name):
                self.write(LIB, f"{SAMPLE}\n{planted}\n")
                self.assert_passes("lint-escapes")

    def test_given_a_spike_when_it_lifts_a_lint_then_it_is_refused_but_its_build_output_is_not_read(self):
        self.write(".gitignore", "target/\n")
        self.write("spikes/ui/target/made.rs", "#[allow(dead_code)]\n")
        self.assert_passes("lint-escapes")
        self.write("spikes/ui/src/main.rs", "#[allow(dead_code)]\n")
        self.assert_refused("lint-escapes", "spikes/ui/src/main.rs:1: ")


if __name__ == "__main__":
    unittest.main()
