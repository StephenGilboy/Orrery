"""No file beside the code, and no crate outside the workspace, gets past the gate (D-59)."""
import unittest

from support import LOCK, SAMPLE, SPIKE, WorkspaceCase

FILES = (
    ".cargo/config.toml",
    ".cargo/config",
    "crates/sample/.cargo/config.toml",
    "crates/sample/clippy.toml",
    ".clippy.toml",
    "rustfmt.toml",
    "crates/.rustfmt.toml",
    "rust-toolchain",
    "crates/sample/rust-toolchain.toml",
)
HELPER = '[package]\nname = "helper"\nversion = "0.0.0"\nedition = "2024"\n'


class SecuritySettings(WorkspaceCase):
    def test_given_a_settings_file_beside_the_code_when_checked_then_it_is_named(self):
        for name in FILES:
            with self.subTest(name):
                # Settings that change nothing, since Cargo runs once before the gate does.
                self.write(name, (self.root / "rust-toolchain.toml").read_text() if "rust-toolchain" in name else "")
                self.addCleanup((self.root / name).unlink, missing_ok=True)
                self.assert_refused("settings", f"{name}: ")
                (self.root / name).unlink()

    def test_given_a_committed_file_where_the_gate_does_not_read_when_checked_then_it_is_named(self):
        for name in ("target/gate/cargo/config.toml", ".worktrees/hidden.rs"):
            with self.subTest(name):
                self.write(name, "")
                self.git(self.root, "add", "--force", name)
                self.assert_refused("settings", f"{name}: ")
                self.git(self.root, "rm", "-q", "--cached", name)
                (self.root / name).unlink()

    def test_given_a_linked_worktree_inside_the_checkout_when_checked_then_it_passes(self):
        self.git(self.root, "-c", "user.name=Test", "-c", "user.email=", "commit", "-q", "--allow-empty", "-m", "start")
        self.git(self.root, "worktree", "add", "-q", ".worktrees/other")
        self.write(".worktrees/other/.cargo/config.toml", "")
        code, out = self.check()
        self.assertEqual(code, 0, out)

    def test_given_a_dependency_in_another_folder_when_checked_then_it_is_named(self):
        for folder in ("../helper", "spikes/helper"):
            with self.subTest(folder):
                self.write(f"{folder}/Cargo.toml", HELPER)
                self.write(f"{folder}/src/lib.rs", SAMPLE)
                self.manifest(f'helper = {{ path = "../../{folder}" }}\n')
                self.assert_refused("settings", "helper: a crate built from a folder")

    def test_given_a_crate_left_out_of_the_workspace_when_another_uses_it_then_it_is_named(self):
        settings = (self.root / "Cargo.toml").read_text()
        self.write("Cargo.toml", settings.replace("[workspace]\n", '[workspace]\nexclude = ["crates/helper"]\n'))
        self.write("crates/helper/Cargo.toml", HELPER)
        self.write("crates/helper/src/lib.rs", SAMPLE)
        for optional in ("", ", optional = true"):
            with self.subTest(optional):
                self.manifest(f'helper = {{ path = "../helper"{optional} }}\n')
                self.assert_refused("settings", "crates/helper: a crate built from a folder")

    def test_given_a_crate_with_its_tests_switched_off_when_checked_then_it_is_named(self):
        for name in ("tests/some", "examples/shown", "benches/timed"):
            self.write(f"crates/sample/{name}.rs", "//! Some.\n\nfn main() {}\n")
        path = self.root / "crates/sample/Cargo.toml"
        manifest = path.read_text()
        for settings, part in {
            "\n[lib]\ntest = false\n": "sample",
            "\n[lib]\nharness = false\n": "the library",
            '\n[[test]]\nname = "some"\nharness = false\n': "some",
            '\n[[test]]\nname = "some"\nrequired-features = ["nope"]\n': "some",
            '\n[[bin]]\nname = "tool"\npath = "src/lib.rs"\nharness = false\n': "tool",
            '\n[[example]]\nname = "shown"\nharness = false\n': "shown",
            '\n[[bench]]\nname = "timed"\nharness = false\n': "timed",
            '\n[[bench]]\nname = "timed"\nbench = false\n': "timed",
            "\n[lib]\ndoctest = false\n": "sample's doc comments",
        }.items():
            with self.subTest(settings):
                path.write_text(manifest + settings)
                self.assert_refused("settings", f"the tests of {part} are switched off")
        for key, folder in {
            "autolib": "src/lib.rs",
            "autotests": "tests/",
            "autoexamples": "examples/",
            "autobenches": "benches/",
            "autobins": "src/bin/",
        }.items():
            with self.subTest(key):
                path.write_text(manifest.replace("[package]\n", f"[package]\n{key} = false\n"))
                self.assert_refused("settings", f"the tests of {folder} are switched off")

    def test_given_a_crate_of_an_edition_that_looks_for_no_tests_when_checked_then_it_is_named(self):
        path = self.root / "crates/sample/Cargo.toml"
        path.write_text(path.read_text().replace('"2024"', '"2015"'))
        self.assert_refused("settings", "by edition 2015, are switched off")

    def test_given_a_test_that_asks_for_a_feature_of_the_crate_when_checked_then_it_is_no_finding(self):
        self.write("crates/sample/tests/some.rs", "//! Some.\n")
        path = self.root / "crates/sample/Cargo.toml"
        path.write_text(path.read_text() + '\n[[test]]\nname = "some"\nrequired-features = ["extra"]\n')
        self.assert_passes("settings")

    def test_given_a_python_test_that_no_step_runs_when_checked_then_it_is_named(self):
        for name in (
            "development/gate/test_x.py",
            "development/scripts/tests/test_x.py",
            "development/scripts/tests/gate/deeper/test_x.py",
            "development/scripts/tests/gate/x_test.py",
            "development/scripts/tests/.hidden/test_x.py",
            "development/scripts/test_changed-scope.py",
            "development/scripts/lib/tests.py",
            "spikes/ui/test_x.py",
        ):
            with self.subTest(name):
                self.write(name, "")
                self.assert_refused("settings", f"{name}: no step runs this test")
                (self.root / name).unlink()

    def test_given_a_manifest_that_no_step_reads_when_checked_then_it_is_named(self):
        for name in ("tools/helper/Cargo.toml", "crates/sample/deeper/Cargo.toml", "crates/Cargo.toml", "tools/crates/helper/Cargo.toml", "spikes/ui/target/Cargo.toml"):
            with self.subTest(name):
                self.write(name, HELPER)
                self.assert_refused("settings", f"{name}: no step reads this manifest")
                (self.root / name).unlink()

    def test_given_a_library_when_its_kind_has_no_doc_tests_then_it_is_named(self):
        path = self.root / "crates/sample/Cargo.toml"
        manifest = path.read_text()
        for settings, fine in {
            'crate-type = ["cdylib"]': False,
            'crate-type = ["rlib"]': True,
            'crate-type = ["rlib"]\ndoctest = false': False,
            "proc-macro = true": True,
            "proc-macro = true\ndoctest = false": False,
        }.items():
            with self.subTest(settings):
                path.write_text(f"{manifest}\n[lib]\n{settings}\n")
                if fine:
                    self.assert_passes("settings")
                else:
                    self.assert_refused("settings", "the tests of sample's doc comments are switched off")

    def test_given_a_spike_with_its_tests_switched_off_when_checked_then_it_is_named(self):
        self.write("spikes/ui/src/lib.rs", "")
        self.write("spikes/ui/Cargo.lock", LOCK)
        self.write("spikes/ui/Cargo.toml", SPIKE)
        self.assert_passes("settings")
        self.write("spikes/ui/Cargo.toml", f"{SPIKE}\n[lib]\ntest = false\n")
        self.assert_refused("settings", "spikes/ui: the tests of ui are switched off")

    def test_given_an_example_when_checked_then_it_is_no_finding(self):
        self.write("crates/sample/examples/shown.rs", "//! Shown.\n\nfn main() {}\n")
        code, out = self.check()
        self.assertEqual(code, 0, out)

    def test_given_a_source_file_outside_crates_when_it_names_a_process_then_it_is_refused(self):
        self.write("shared/planted.rs", '#[cfg(target_os = "macos")]\nuse std::process::Command;\n')
        self.assert_refused("process-ban", "shared/planted.rs:2: ")


if __name__ == "__main__":
    unittest.main()
