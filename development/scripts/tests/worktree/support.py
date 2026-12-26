"""What the worktree script's tests share: an origin, a clone with the script in it, and a look at all it may change."""
import os
import shutil
import subprocess
import tempfile
import unittest
from pathlib import Path

ROOT = Path(__file__).resolve().parents[4]
SCRIPTS = "development/scripts"
SCRIPT = f"{SCRIPTS}/new-worktree.sh"
STORIES = "development/backlog/stories"
BRANCH = "story/CORE-0002-layout"
# Stands before the real git and does something of its own when it is called with these words.
FAKE_GIT = """#!/usr/bin/env bash
if [[ "$*" == {words} ]]; then
  {before}
  {git} "$@"; status=$?
  {after}
  exit $status
fi
exec {git} "$@"
"""


class WorktreeCase(unittest.TestCase):
    """CORE-0002 is a story on origin's main."""

    def setUp(self):
        folder = tempfile.TemporaryDirectory()
        self.addCleanup(folder.cleanup)
        self.top = Path(folder.name).resolve()
        # The settings of whoever runs the tests, or of a hook they run in, don't count.
        self.env = {name: value for name, value in os.environ.items() if not name.startswith("GIT_")}
        self.env |= {"GIT_CONFIG_GLOBAL": os.devnull, "HOME": str(self.top)}
        self.origin, self.clone = self.repository("ours")
        self.worktree = self.clone / ".worktrees" / BRANCH

    def repository(self, name):
        """An origin and a clone of it."""
        origin, clone = self.top / f"{name}.git", self.top / name
        self.git(self.top, "init", "-q", "--bare", "-b", "main", str(origin))
        self.git(self.top, "clone", "-q", str(origin), str(clone))
        (clone / SCRIPTS / "lib").mkdir(parents=True)
        for path in (SCRIPT, f"{SCRIPTS}/lib/front_matter.py"):
            shutil.copy(ROOT / path, clone / path)
        shutil.copy(ROOT / ".gitignore", clone / ".gitignore")
        self.git(clone, "checkout", "-q", "-B", "main")
        self.push_story("CORE-0002-layout", clone=clone)
        return origin, clone

    def git(self, folder, *args):
        command = ["git", "-c", "user.name=Test", "-c", "user.email=test@example.invalid", *args]
        done = subprocess.run(command, cwd=folder, env=self.env, capture_output=True, text=True)
        self.assertEqual(done.returncode, 0, done.stderr)
        return done.stdout.strip()

    def push_story(self, name, text=None, clone=None):
        """Puts a story file on origin's main, through the clone. The branch is the file's name unless the text says otherwise."""
        clone = clone or self.clone
        path = clone / STORIES / f"{name}.md"
        path.parent.mkdir(parents=True, exist_ok=True)
        path.write_text(text if text is not None else f"---\nid: {name[:9]}\nbranch: story/{name}\n---\n\n## Intent\nText.\n")
        self.git(clone, "add", "-A")
        self.git(clone, "commit", "-q", "-m", name)
        self.git(clone, "push", "-q", "origin", "main")

    def move_main(self):
        """Origin's main moves on, and the clone doesn't know. Gives the new commit."""
        other = self.top / "other"
        self.git(self.top, "clone", "-q", str(self.origin), str(other))
        self.push_story("CORE-0003-later", clone=other)
        return self.git(other, "rev-parse", "HEAD")

    def command(self, *args, clone=None):
        return [str((clone or self.clone) / SCRIPT), *args]

    def call(self, *args, cwd=None, env=None, clone=None):
        """The exit code, standard output and standard error of one call."""
        done = subprocess.run(
            self.command(*args, clone=clone), cwd=cwd or self.top, env=self.env | (env or {}), capture_output=True, text=True
        )
        return done.returncode, done.stdout, done.stderr

    def fake_git(self, words, before=":", after=":"):
        """The environment in which a call to git with these words, a pattern of bash, does more than that."""
        folder = self.top / "bin"
        folder.mkdir()
        text = FAKE_GIT.format(words=words, before=before, after=after, git=shutil.which("git"))
        (folder / "git").write_text(text)
        (folder / "git").chmod(0o755)
        return {"PATH": f"{folder}{os.pathsep}{os.environ['PATH']}"}

    def hook(self, text):
        """What git runs once the files of a new worktree are written."""
        hook = self.clone / ".git/hooks/post-checkout"
        hook.parent.mkdir(exist_ok=True)
        hook.write_text(f"#!/bin/sh\n{text}\n")
        hook.chmod(0o755)

    def state(self, clone=None):
        """All that a call may change: branches and other refs, git's settings, its worktrees, and every path outside .git."""
        clone = clone or self.clone
        paths = sorted(str(p) for p in self.top.rglob("*") if ".git" not in p.parts and "bin" not in p.parts and "ours.git" not in p.parts)
        records = sorted(p.name for p in (clone / ".git/worktrees").glob("*"))
        return (
            self.git(clone, "for-each-ref"), (clone / ".git/config").read_text(),
            self.git(clone, "worktree", "list", "--porcelain"), records, paths,
        )

    def assert_refused(self, *args, why, **how):
        """Refused for this reason, and nothing was made, changed or taken away."""
        self.assert_each_refused([args], why, **how)

    def assert_each_refused(self, calls, why, **how):
        """The same for some calls, one after the other."""
        before = self.state()
        for args in calls:
            with self.subTest(args):
                code, out, err = self.call(*args, **how)
                self.assertEqual((code, out), (1, ""), err)
                self.assertIn(why, err)
        self.assertEqual(self.state(), before)

    def assert_made(self, result, branch=BRANCH, at=None, clone=None):
        """The folder is there, whole, on the branch and at the commit, and its path is all that was printed."""
        clone = clone or self.clone
        folder = clone / ".worktrees" / branch
        self.assertEqual(result, (0, f"{folder}\n", ""))
        self.assertEqual(self.git(folder, "symbolic-ref", "HEAD"), f"refs/heads/{branch}")
        self.assertEqual(self.git(folder, "rev-parse", "HEAD"), at or self.git(clone, "rev-parse", "main"))
        self.assertEqual(self.git(folder, "status", "--porcelain"), "")
        self.assertTrue((folder / SCRIPT).is_file())
