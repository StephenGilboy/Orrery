"""The half of the process ban that reads source text (D-59)."""
import sys
import tempfile
import unittest
from pathlib import Path

from support import ROOT, run

REFUSED = {
    "a path": "fn a() { std::process::abort() }",
    "a path over two lines": "use std::\n    process;",
    "a raw name": "use std::r#process;",
    "tokio": "use tokio::process;",
    "braces": "use std::{fs, process::Command};",
    "braces over several lines": "use std::{\n    fs::{self, File},\n    process,\n};",
    "a renamed std": "use std as platform;",
    "a renamed extern crate": "extern crate tokio as runtime;",
    "std renamed inside braces": "use std::{self as platform};",
    "everything in std": "use std::*;",
    "everything inside braces": "use std::{fs, *};",
    "a comment that ends the search": "use std::{\n    fs, // read; then\n    process::Command,\n};",
    "a comment inside the path": "use std::/* x */process::Command;",
    "a web address inside a comment": "use std::{fs, /* see https://a.example/fs; then */ process::Command};",
    "a block that starts in a line comment": "use std::{fs, // a; /* b\n    process::Command}; // */",
    "a quote before a comment": "const Q: (char, &str) = ('\"', \"/*\"); use std::{fs, /* ; */ process};",
    "a raw string before a comment": 'const Q: &str = r#"a" // "#; use std::{fs, /* ; */ process};',
    "a quote by its number before a comment": "const Q: [char; 2] = ['\\u{22}','\"']; use std::{fs, /* ; */ process}; const R: &str = \"\";",
    "a quote by its byte before a comment": "const Q: [char; 2] = ['\\x22','\"']; use std::{fs, /* ; */ process}; const R: &str = \"\";",
    "a comment inside a comment": "use std::/* a /* b; */ c */process::Command;",
    "a comment": "// calls std::process::exit",
}
ALLOWED = {
    "other modules": "use std::{fs, io::{self, Read}};\nuse tokio::net::UnixListener;",
    "a module of our own": "mod process;\nuse crate::process::Stage;",
    "a word that starts the same": "use std::processing;\nuse my_std::process;",
    "two imports": "use std::{fs, io};\nuse crate::{process, walk};",
}


class ProcessBan(unittest.TestCase):
    def ban(self, source):
        with tempfile.TemporaryDirectory() as folder:
            if source is not None:
                Path(folder, "nested").mkdir()
                Path(folder, "nested/lib.rs").write_text(source)
            return run([sys.executable, "-I", ROOT / "development/gate/process_ban.py", folder], folder)

    def test_given_each_way_to_name_a_process_module_when_read_then_it_is_refused(self):
        for name, source in REFUSED.items():
            with self.subTest(name):
                code, out = self.ban(source)
                self.assertEqual(code, 1, out)
                self.assertIn("lib.rs:1: ", out)

    def test_given_a_long_comment_before_an_import_when_read_then_the_line_is_right(self):
        code, out = self.ban("/* one\ntwo\nthree */\nuse std::{fs, /* ; */ process};\n")
        self.assertEqual(code, 1)
        self.assertIn("lib.rs:4: ", out)

    def test_given_source_that_names_none_when_read_then_it_passes(self):
        for name, source in ALLOWED.items():
            with self.subTest(name):
                self.assertEqual(self.ban(source), (0, ""))

    def test_given_build_output_or_another_checkout_when_read_then_it_is_left_out(self):
        with tempfile.TemporaryDirectory() as folder:
            for name in ("target/made.rs", ".worktrees/a/lib.rs", "src/target/mine.rs"):
                Path(folder, name).parent.mkdir(parents=True)
                Path(folder, name).write_text("use std::process;")
            code, out = run([sys.executable, "-I", ROOT / "development/gate/process_ban.py", folder], folder)
        self.assertEqual((code, out.count("\n")), (1, 1))
        self.assertIn("src/target/mine.rs", out)

    def test_given_no_rust_file_at_all_when_read_then_it_fails_instead_of_passing(self):
        self.assertEqual(self.ban(None)[0], 2)


if __name__ == "__main__":
    unittest.main()
