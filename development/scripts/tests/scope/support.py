"""What the scope check's tests share: a story, and the script run as its caller runs it."""
import subprocess
import sys
import tempfile
import unittest
from pathlib import Path

ROOT = Path(__file__).resolve().parents[4]
SCRIPT = ROOT / "development/scripts/changed-scope.py"
BACKLOG = "development/backlog"
OWN = f"{BACKLOG}/stories/CORE-0002-layout.md"
READINESS = f"{BACKLOG}/readiness.md"
OUTSIDE = "outside the story's paths"
NAME = "a glob character, a backslash or a character that can't be printed in its name"
PARTS = "an empty, . or .. part in its path"


def story(*paths, own="CORE-0002", branch="story/CORE-0002-layout"):
    items = "".join(f'  - "{path}"\n' for path in paths)
    return f"---\nid: {own}\nbranch: {branch}\npaths:\n{items}---\n\n## Intent\nText.\n"


class ScopeCase(unittest.TestCase):
    """CORE-0002 may change one folder and one file."""

    def setUp(self):
        folder = tempfile.TemporaryDirectory()
        self.addCleanup(folder.cleanup)
        self.folder = Path(folder.name)
        self.story("crates/core/**", "docs/map.md")

    def story(self, *paths, **fields):
        self.write("story.md", story(*paths, **fields))

    def write(self, name, text):
        """Writes a file, from text or from bytes, and gives its path."""
        path = self.folder / name
        path.write_bytes(text if isinstance(text, bytes) else text.encode())
        return str(path)

    def run_on(self, listed, *args, own="CORE-0002"):
        """The exit code, the lines printed, and the error output, for these bytes on standard input."""
        command = [sys.executable, "-I", str(SCRIPT), "--story", str(self.folder / "story.md"), "--story-id", own, *args]
        done = subprocess.run(command, input=listed, capture_output=True)
        return done.returncode, done.stdout.decode().splitlines(), done.stderr.decode()

    def check(self, *changed, args=()):
        return self.run_on(b"".join(path.encode() + b"\0" for path in changed), *args)

    def assert_passes(self, *changed, args=(), owner=()):
        self.assertEqual(self.check(*changed, args=args), (0, [f"owner: {path}" for path in owner], ""))

    def assert_outside(self, *changed, refused, args=(), owner=()):
        """Exactly these are refused as outside, and exactly these are Stephen's."""
        lines = [f"outside: {path}: {OUTSIDE}" for path in refused] + [f"owner: {path}" for path in owner]
        self.assertEqual(self.check(*changed, args=args), (1, lines, ""))
