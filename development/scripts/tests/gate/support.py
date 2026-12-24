"""What the gate's tests share: the checkout, and a small workspace to break."""
import os
import shutil
import subprocess
import tempfile
import unittest
from pathlib import Path

ROOT = Path(__file__).resolve().parents[4]
SAMPLE = "//! A sample crate.\n"


def run(args, cwd, env=None):
    """Runs a program and returns its exit code and everything it printed."""
    done = subprocess.run(
        [str(a) for a in args], cwd=cwd, env=env, text=True, stdout=subprocess.PIPE, stderr=subprocess.STDOUT
    )
    return done.returncode, done.stdout


class WorkspaceCase(unittest.TestCase):
    """A workspace with the real settings, the real check.sh and one crate.

    It has its own small suite, so that check.sh does not start these tests again.
    """

    def setUp(self):
        folder = tempfile.TemporaryDirectory()
        self.addCleanup(folder.cleanup)
        self.outside = Path(folder.name)
        self.root = self.outside / "workspace"
        self.root.mkdir()
        for name in ("Cargo.toml", "clippy.toml", "rust-toolchain.toml", "check.sh", ".gitignore"):
            shutil.copy(ROOT / name, self.root / name)
        shutil.copytree(ROOT / "development/gate", self.root / "development/gate")
        self.write(
            "development/scripts/tests/gate/test_nothing.py",
            "import unittest\n\n\nclass Nothing(unittest.TestCase):\n    def test_nothing(self):\n        pass\n",
        )
        self.manifest()
        self.write("crates/sample/src/lib.rs", SAMPLE)
        self.git(self.root, "init", "-q")

    def write(self, path, text):
        """Writes a file of the workspace; a path that starts with ../ lands beside it."""
        target = self.root / path
        target.parent.mkdir(parents=True, exist_ok=True)
        target.write_text(text)

    def manifest(self, dependencies=""):
        self.write(
            "crates/sample/Cargo.toml",
            '[package]\nname = "sample"\nversion = "0.0.0"\nedition = "2024"\n\n[lints]\nworkspace = true\n\n'
            f"[features]\nextra = []\n\n[dependencies]\n{dependencies}",
        )

    def stand_in(self, name, source):
        """A dependency from a git repository of its own, so the gate's lints do not judge it."""
        folder = self.outside / name
        self.write(f"../{name}/Cargo.toml", f'[package]\nname = "{name}"\nversion = "0.0.0"\nedition = "2024"\n')
        self.write(f"../{name}/src/lib.rs", source)
        self.git(folder, "init", "-q")
        self.git(folder, "add", ".")
        self.git(folder, "-c", "user.name=Test", "-c", "user.email=", "commit", "-q", "-m", "start")
        self.manifest(f'{name} = {{ git = "file://{folder}" }}\n')

    def git(self, folder, *args):
        code, out = run(["git", *args], folder)
        self.assertEqual(code, 0, out)

    def check(self):
        code, out = run(["cargo", "generate-lockfile", "--quiet"], self.root)
        self.assertEqual(code, 0, out)
        return run(["./check.sh"], self.root, {**os.environ, "ORRERY_IN_GATE": "1"})

    def assert_refused(self, step, words):
        code, out = self.check()
        self.assertNotEqual(code, 0, out)
        self.assertEqual(out.splitlines()[-1], f"FAILED: {step}", out)
        self.assertIn(words, out)
