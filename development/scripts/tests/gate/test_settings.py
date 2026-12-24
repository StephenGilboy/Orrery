"""No file beside the code, and no crate outside the workspace, gets past the gate (D-59)."""
import unittest

from support import SAMPLE, WorkspaceCase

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

    def test_given_committed_build_output_when_checked_then_it_is_named(self):
        self.write("target/gate/cargo/config.toml", "")
        self.git(self.root, "add", "--force", "target/gate/cargo/config.toml")
        self.assert_refused("settings", "target/gate/cargo/config.toml: ")

    def test_given_a_dependency_in_another_folder_when_checked_then_it_is_named(self):
        for folder in ("tools/helper", "../helper"):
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
        self.manifest('helper = { path = "../helper" }\n')
        self.assert_refused("settings", "crates/helper: a crate built from a folder")

    def test_given_a_crate_with_its_tests_switched_off_when_checked_then_it_is_named(self):
        self.manifest("\n[lib]\ntest = false\n")
        self.assert_refused("settings", "the tests of sample are switched off")

    def test_given_a_source_file_outside_crates_when_it_names_a_process_then_it_is_refused(self):
        self.write("shared/planted.rs", '#[cfg(target_os = "macos")]\nuse std::process::Command;\n')
        self.assert_refused("process ban", "shared/planted.rs:2: ")


if __name__ == "__main__":
    unittest.main()
