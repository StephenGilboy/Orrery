"""What the tests of the merge script share: an origin, a clone with the real scripts, and a gh that answers from files.

The answers of GitHub have the form of real ones, read from this repository on 2026-12-30, with only
the fields that the script reads and some beside them.
"""
import json
import os
import shutil
import subprocess
import sys
import tempfile
import unittest
from pathlib import Path

ROOT = Path(__file__).resolve().parents[4]
SCRIPTS = "development/scripts"
sys.path.append(str(ROOT / SCRIPTS / "lib"))
import readiness

SCRIPT = f"{SCRIPTS}/review-and-merge.py"
BACKLOG = "development/backlog"
STORY = f"{BACKLOG}/stories/CORE-0002-kinds.md"
OTHER = f"{BACKLOG}/stories/CORE-0003-steps.md"
PLAN = f"{BACKLOG}/plans/CORE-0002.md"
NOTES = f"{BACKLOG}/pr-notes/CORE-0002.md"
READINESS = f"{BACKLOG}/readiness.md"
FOLLOWUP = f"{BACKLOG}/followups/FU-0001-later.md"
STATE = "development/orchestrator.md"
CODE = "crates/core/src/kind.rs"
FROZE = "backlog(CORE-0002): story updated from approved plan"
CLEAN = "CLEAN: nothing stands in the way"
STEPHEN = "STEPHEN merges this one: it changes a path that is Stephen's. Nothing else stands in the way."
NUMBER = 7
MORE = " in more than the sections that may still change"
ACCEPTED = "\n#### Accepted outside the paths\n"

STORY_TEXT = """---
id: CORE-0002
title: Kinds of a File
branch: story/CORE-0002-kinds
paths:
  - crates/core/src/kind.rs
decisions: [D-16]
status: done
---

## Intent
A File has one Kind.
"""
PLAN_TEXT = """# Plan for CORE-0002: Kinds of a File

## Research
Not a security story: it reads a path.

## Plan review

### Round 1: APPROVE (mid tier, 2026-12-24, commit 1111111)

#### Not checked
nothing
"""
NOTES_TEXT = """# Notes for CORE-0002: Kinds of a File

## What was built
- `kind_of`.

## Why
The path is enough.

## How it's tested
By example.

## Deviations from the approved plan
None.

## New dependencies
None.

## Blockers
None.

## Follow-ups
None.

## Surprises
None.

## What slowed me down
Nothing.

## Code review
"""
STATE_TEXT = "# Orchestrator\n\n## Merging\nOnly the script merges.\n\n## State\nNothing is done.\n"
TABLE = "# Readiness\n\n{begin}\n{rows}\n{end}\n"
FAKE_GH = """#!{python} -I
import json, os, sys
folder = os.environ["FAKE_GITHUB"]
with open(folder + "/calls", "a") as calls:
    calls.write(json.dumps([sys.argv[1:], "" if sys.stdin.isatty() else sys.stdin.read()]) + "\\n")
answers = json.load(open(folder + "/answers"))
code, said = answers.get(sys.argv[-1], [1, "no answer for this"])
print(said, file=sys.stderr if code else sys.stdout)
sys.exit(code)
"""


def verdict(word, commit, number=1, more="", unchecked="nothing"):
    return f"\n### Round {number}: {word} (mid tier, 2026-12-25, commit {commit})\n{more}\n#### Not checked\n{unchecked}\n"


def table(rows):
    return TABLE.format(begin=readiness.BEGIN, end=readiness.END, rows=rows)


def outside(path):
    return f"outside: {path}: outside the story's paths"


def run_of(name="check", app="github-actions", status="completed", conclusion="success"):
    return {"id": 1, "name": name, "status": status, "conclusion": conclusion, "app": app and {"id": 2, "slug": app}}


class MergeCase(unittest.TestCase):
    """Pull request 7 is the whole of CORE-0002, reviewed and green."""

    def setUp(self):
        folder = tempfile.TemporaryDirectory()
        self.addCleanup(folder.cleanup)
        self.top = Path(folder.name).resolve()
        self.origin, self.clone = self.top / "origin.git", self.top / "clone"
        self.env = {name: value for name, value in os.environ.items() if not name.startswith("GIT_")}
        self.env |= {"GIT_CONFIG_GLOBAL": os.devnull, "HOME": str(self.top), "FAKE_GITHUB": str(self.top)}
        (self.top / "bin").mkdir()
        gh = self.top / "bin/gh"
        gh.write_text(FAKE_GH.format(python=sys.executable))
        gh.chmod(0o755)
        self.env["PATH"] = f"{gh.parent}{os.pathsep}{os.environ['PATH']}"

        self.git("init", "-q", "--bare", "-b", "main", str(self.origin), cwd=self.top)
        self.git("clone", "-q", str(self.origin), str(self.clone), cwd=self.top)
        self.git("checkout", "-q", "-B", "main")
        shutil.copytree(ROOT / SCRIPTS / "lib", self.clone / SCRIPTS / "lib", ignore=shutil.ignore_patterns("__pycache__"))
        for name in ("review-and-merge.py", "changed-scope.py", "build-merge-message.py"):
            shutil.copy(ROOT / SCRIPTS / name, self.clone / SCRIPTS / name)
        shutil.copy(ROOT / ".gitignore", self.clone / ".gitignore")
        self.main = self.commit("The start", {
            STORY: STORY_TEXT.replace("status: done\n", ""), OTHER: "---\nid: CORE-0003\n---\n", CODE: "// old\n",
            READINESS: table("| CORE-0002 |"), STATE: STATE_TEXT, "development/decisions/D-0016-kinds.md": "a rule\n",
            "Cargo.toml": '[workspace]\nmembers = ["crates/core"]\n',
        })
        self.push_main()
        self.git("checkout", "-q", "-b", "story")
        self.commit("plan(CORE-0002): plan review round 1 (APPROVE)", {PLAN: PLAN_TEXT})
        self.frozen = self.commit(FROZE, {STORY: STORY_TEXT})
        self.built = self.commit("feat(CORE-0002): the table", {CODE: "// new\n", NOTES: NOTES_TEXT})
        self.reviewed(self.built)
        self.title = "feat(CORE-0002): Kinds of a File"
        self.runs = [run_of()]
        self.pull, self.answers = {}, {}

    def git(self, *args, cwd=None, given=None):
        command = ["git", "-c", "user.name=Test", "-c", "user.email=test@example.invalid", "-c", "protocol.file.allow=always", *args]
        done = subprocess.run(command, cwd=cwd or self.clone, env=self.env, capture_output=True, text=True, input=given)
        self.assertEqual(done.returncode, 0, done.stderr)
        return done.stdout.strip()

    def write(self, files):
        for name, text in files.items():
            path = self.clone / name
            path.parent.mkdir(parents=True, exist_ok=True)
            if text is None:
                path.unlink()
            else:
                path.write_text(text)

    def commit(self, subject, files):
        """Writes these files, or removes one that is None, and gives the new commit."""
        self.write(files)
        self.git("add", "-A")
        self.git("commit", "-q", "--allow-empty", "-F", "-", given=subject)
        return self.git("rev-parse", "HEAD")

    def read(self, name):
        return (self.clone / name).read_text()

    def edit(self, name, old, new, subject="docs(CORE-0002): the gate"):
        """Changes the one place where a file has this text, in a commit of its own."""
        text = self.read(name)
        self.assertEqual(text.count(old), 1, old)
        return self.commit(subject, {name: text.replace(old, new)})

    def reviewed(self, commit, word="APPROVE", **how):
        """The reviewer's commit: one more round in the notes."""
        return self.commit("docs(CORE-0002): code review", {NOTES: self.read(NOTES) + verdict(word, commit, **how)})

    def built_with(self, files, **how):
        """The branch once more from before its build, with these files in it too, and reviewed."""
        self.git("reset", "-q", "--hard", self.built)
        self.reviewed(self.commit("feat(CORE-0002): more", files), **how)

    def push_main(self):
        self.git("push", "-q", "origin", "HEAD:refs/heads/main")

    def main_moves(self, files, subject="feat(CORE-0009): another story"):
        """Main gets one more commit on origin, and the clone stays on the branch."""
        self.git("checkout", "-q", "main")
        self.main = self.commit(subject, files)
        self.push_main()
        self.git("checkout", "-q", "story")

    def merge_main(self, files=None, other="main"):
        """Takes main in. With files, they are how the merge comes out, whatever git makes of it."""
        command = ["git", "-c", "user.name=T", "-c", "user.email=t@example.invalid", "merge", "-q", "--no-ff", "--no-commit", other]
        subprocess.run(command, cwd=self.clone, env=self.env, capture_output=True)
        return self.commit("Merge main", files or {})

    def github(self):
        """The answers on the pull request as it is now."""
        head = self.git("rev-parse", "HEAD")
        self.git("push", "-q", "--force", "origin", f"HEAD:refs/pull/{NUMBER}/head")
        pull = {
            "number": NUMBER, "state": "open", "draft": False, "merged": False, "title": self.title, "body": "Text.",
            "head": {"sha": head, "ref": "story", "repo": {"full_name": "StephenGilboy/Orrery"}}, "base": {"ref": "main"},
        } | self.pull
        runs = {"total_count": len(self.runs), "check_runs": self.runs}
        return {
            f"pulls/{NUMBER}": pull, "git/ref/heads/main": {"ref": "refs/heads/main", "object": {"sha": self.main}},
            f"commits/{head}/check-runs?check_name=check&per_page=100": runs,
        } | self.answers

    def call(self, *args, answers=None, env=None):
        """The exit code, the lines printed and the error output."""
        asked = self.github() if answers is None else answers
        said = {
            f"repos/StephenGilboy/Orrery/{path}": answer if isinstance(answer, list) else [0, json.dumps(answer)]
            for path, answer in asked.items()
        }
        (self.top / "answers").write_text(json.dumps(said))
        (self.top / "calls").write_text("")
        command = [sys.executable, "-I", str(self.clone / SCRIPT), *(args or ("--dry-run", str(NUMBER)))]
        done = subprocess.run(command, cwd=self.top, env=self.env | (env or {}), capture_output=True, text=True, stdin=subprocess.DEVNULL)
        calls = [json.loads(line) for line in (self.top / "calls").read_text().splitlines()]
        for args, given in calls:
            # Any other form could write something.
            self.assertEqual((args[:3], len(args), given), (["api", "--hostname", "github.com"], 4, ""))
        return done.returncode, done.stdout.splitlines(), done.stderr

    def said(self, **how):
        """The exit code, the lines before the message, the message, and the last line."""
        code, out, err = self.call(**how)
        self.assertEqual(err, "")
        start = "--- The squash message"
        at = out.index(start) if start in out else len(out) - 1
        return code, out[:at], out[at + 1 : -2], out[-1]

    def assert_clean(self, *notes):
        code, lines, message, last = self.said()
        self.assertEqual((code, lines, last), (0, list(notes), CLEAN))
        self.assertTrue(message)
        return message

    def assert_refused(self, *problems, notes=(), **how):
        """Exactly these problems."""
        code, lines, message, last = self.said(**how)
        self.assertEqual(lines, [*notes, *problems])
        self.assertEqual((code, last), (1, f"REFUSED: {len(problems)} problem{'s' * (len(problems) > 1)}"))
        return message
