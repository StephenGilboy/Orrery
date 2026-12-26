"""What the tests of the squash message share: the facts of one pull request, and the script run on them."""
import subprocess
import sys
import tempfile
import unittest
from pathlib import Path

ROOT = Path(__file__).resolve().parents[4]
SCRIPT = ROOT / "development/scripts/build-merge-message.py"
STORED = Path(__file__).parent / "stored"
sys.path.append(str(ROOT / "development/scripts/lib"))

STORY = """---
id: CORE-0002
title: Kinds of a File
branch: story/CORE-0002-kinds
decisions: [D-16, D-26]
security:
  - "Given a path with a line break in it, when its Kind is asked for, then it is one of the seven and nothing else is read from it"
status: done
---

## Intent
A File has one Kind, so that the Steps
can be put in Reading order.

## Out of scope
Kinds that a Repository names itself.
"""
PLAN = """---
story: CORE-0002
plan_round: 2
---

# Plan for CORE-0002: Kinds of a File

## Research
Not a security story: it reads a path and nothing else.

## Plan review
<!-- The Plan reviewer writes here. -->

### Round 1: CHANGES (top tier, 2026-12-24, commit 1111111)
1. A finding.

#### Not checked
- What the first round left.

### Round 2: APPROVE (top tier, 2026-12-24, commit 2222222)

#### Not checked
nothing
"""
NOTES = """# Notes for CORE-0002: Kinds of a File

## What was built
- `core::kind::kind_of`, which gives a path its Kind by the first rule of D-16 that fits, from a table in the order of the decision.
  - The table can be read as it stands.
- A test that no path has two Kinds.

## Why
The Kind comes from the path alone,
since a File's text can't be trusted.

It is one table, so that a rule can be added in one place.

## How it's tested
Every rule by an example and a near miss:

| Path | Kind |
| --- | --- |
| a very long path that would never fit in the seventy-two characters/a.md | Docs |

```sh
./check.sh   # OK in an agent's container
```

## Deviations from the approved plan
None.

## New dependencies
None.

## Blockers
None.

## Follow-ups
- FU-0011 is done.
- FU-0012, new, and once more FU-0011.

## Surprises
A `.md` File in a test folder is Docs, see https://example.com/a/very/long/address/that/no/line/of/seventy-two/can/hold.

## What slowed me down
PRIVATE-SLOWED.

## Looking back
PRIVATE-LOOKING-BACK.

## Handoff
PRIVATE-HANDOFF.

## Code review

### Round 1: CHANGES (mid tier, 2026-12-24, commit 3333333)
1. A finding.

#### Not checked
- What only the first round left.

### Round 2: APPROVE (mid tier, 2026-12-25, commit 4444444aaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaa)

#### Mutations
- Not in the message.

#### Not checked
- The whole gate. I ran the tests
  of `core` alone.
- macOS.
"""
APPROVE = "### Round 2: APPROVE (mid tier, 2026-12-25, commit 4444444aaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaa)"
CHANGES = "### Round 3: CHANGES (mid tier, 2026-12-26, commit 5555555)"
TRAILERS = "Co-Authored-By: Some Model 5 <someone@example.com>\nClaude-Session: https://claude.ai/code/session_0123456789abcdefghijklmn\n"

# The notes as main has them after a first part, and as the second part's head has them.
FIRST = """## What was built
- The table.
- `kind_of`.

## Why
One table is
easier to read.

## How it's tested
- The table by eye.

## Deviations from the approved plan
None.

## New dependencies
None.

## Blockers
None.

## Follow-ups
- FU-0011, new.

## Surprises
- A surprise.

## What slowed me down
Nothing.

## Code review

### Round 1 (PR 1): APPROVE (mid tier, 2026-12-24, commit 3333333)

#### Not checked
- What the first part left.
"""
SECOND_REVIEW = """
### Round 1 (PR 2): APPROVE (mid tier, 2026-12-25, commit 4444444)

#### Not checked
- nothing
"""
SECOND = (
    FIRST.replace("- `kind_of`.\n", "- `kind_of`, now for a renamed File too.\n\nThe second pull request:\n- The Kind of a removed File.\n")
    .replace("easier to read.", "easier\nto read.")
    .replace("- The table by eye.\n", "- The table by eye.\n- Each rename.\n")
    .replace("- FU-0011, new.\n", "- FU-0011, new.\n- FU-0012, new.\n")
    + SECOND_REVIEW
)


class MessageCase(unittest.TestCase):
    def setUp(self):
        folder = tempfile.TemporaryDirectory()
        self.addCleanup(folder.cleanup)
        self.folder = Path(folder.name)
        self.out = self.folder / "new/out"
        self.facts = {
            "story.md": STORY, "plan.md": PLAN, "notes.md": NOTES, "notes-before.md": "",
            "title": "feat(CORE-0002): Kinds of a File\n", "number": "40\n",
            "decisions-added": "D-26\nD-110\n", "trailers": TRAILERS,
        }

    def second_part(self):
        self.facts |= {"notes.md": SECOND, "notes-before.md": FIRST, "title": "feat(CORE-0002): Kinds of a File, renames\n"}

    def replace(self, name, old, new):
        """Changes the one place where a file has this text."""
        self.assertEqual(self.facts[name].count(old), 1, old)
        self.facts[name] = self.facts[name].replace(old, new)

    def run_script(self):
        """The exit code, the lines printed and the error output."""
        facts = self.folder / "facts"
        facts.mkdir(exist_ok=True)
        for old in facts.iterdir():
            old.unlink()
        for name, text in self.facts.items():
            (facts / name).write_bytes(text if isinstance(text, bytes) else text.encode())
        command = [sys.executable, "-I", str(SCRIPT), "--dir", str(facts), "--out", str(self.out)]
        done = subprocess.run(command, capture_output=True)
        return done.returncode, done.stdout.decode().splitlines(), done.stderr.decode()

    def built(self):
        """The subject and the body."""
        self.assertEqual(self.run_script(), (0, [], ""))
        self.assertEqual(sorted(path.name for path in self.out.iterdir()), ["body.txt", "subject.txt"])
        return (self.out / "subject.txt").read_text(), (self.out / "body.txt").read_text()

    def paragraph(self, start):
        """The part of the body from the line that starts so to the next empty line."""
        body = self.built()[1]
        self.assertIn(f"\n{start}", f"\n{body}")
        return f"\n{body}".split(f"\n{start}", 1)[1].split("\n\n", 1)[0]

    def assert_refused(self, *reasons):
        """Exactly these reasons, and nothing written."""
        self.assertEqual(self.run_script(), (1, list(reasons), ""))
        self.assertFalse(self.out.exists())
