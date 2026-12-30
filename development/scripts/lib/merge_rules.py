"""Decides whether a pull request may merge, from facts that are already gathered (D-42, D-208).

Every function gives the reasons to refuse, as lines, and an empty list when there are none.
Texts are bytes as git has them, and None where a file isn't there.
"""
import re
from dataclasses import dataclass, field

import front_matter
import readiness
import verdicts

BACKLOG = "development/backlog"
READINESS = f"{BACKLOG}/readiness.md"
STATE = "development/orchestrator.md"
# What decides nothing, and so may change after a review. A template or a README does decide something.
RECORD = re.compile(
    r"development/(?:backlog/followups/FU-[0-9]{4}-[a-z0-9-]+\.md|learning/lessons/[a-z0-9-]+\.md|learning/asks\.md)"
)
# The sections of a story's notes that may change after its review.
OPEN = ("How it's tested", "Follow-ups", "What slowed me down", "Looking back", "Handoff", "Code review")
MORE = " in more than the sections that may still change"
OUTSIDE = "outside: {}: outside the story's paths"
# What a reader may see as a heading of level 1 or 2, and lib/verdicts.py takes for text: indented, behind the
# mark of a list, a quotation or a footnote, with nothing in it, or in HTML. The other form is a line of text with this below it.
HEADING = re.compile(r"(?:[ \t]|[-*+>]|[0-9]+[.)]|\[\^[^]]+\]:)*#{1,2}(?:[ \t]|$)|.*<[hH][12]\b")
# In a quotation too, but a mark that stands further in goes on with the text above it.
EMPTY = re.compile(r"(?: {0,3}>)*[ \t]*")
UNDERLINE = re.compile(r"[ \t>]*(?:=+|-+)[ \t]*")
ACCEPTED_ITEM = re.compile(r"[-*] `([^`]+)`: \S.*")


@dataclass(frozen=True)
class Commit:
    """A commit that came after the one a review names."""
    id: str
    parents: int
    # What it changed: the text before and after, by path, and None for one that is no plain file then. Of a merge,
    # what differs from the one git makes by itself.
    changed: dict = field(default_factory=dict)
    # Of a merge: whether the second parent is a commit of main, and the files that git could not merge.
    of_main: bool = False
    conflicts: tuple[str, ...] = ()


def pull_problems(pull, repository):
    """Why this is no pull request that the script may merge at all."""
    head = pull["head"]["repo"]
    found = []
    if pull["state"] != "open":
        found.append("pull request: it is not open")
    if pull["draft"] is not False:
        found.append("pull request: it is a draft")
    if pull["base"]["ref"] != "main":
        found.append("pull request: it doesn't go to main")
    # Anyone can open one from a repository of their own, with notes that say what they like.
    if not head or head["full_name"].casefold() != repository.casefold():
        found.append("pull request: it comes from another repository")
    if not pull["title"].isprintable():
        found.append("pull request: its title holds a character that can't be printed")
    return found


def check_problems(answer):
    """What is wrong with the runs named check on the head. Each of them has to be green."""
    runs = answer["check_runs"]
    if answer["total_count"] != len(runs):
        return [f"check: GitHub names {answer['total_count']} runs and gave {len(runs)}"]
    if not runs or any(run["name"] != "check" for run in runs):
        return ["check: it is missing on the head"]
    found = []
    for run in runs:
        if not run["app"] or run["app"]["slug"] != "github-actions":
            found.append("check: one comes from another app than GitHub Actions")
        elif run["status"] != "completed":
            found.append("check: it is still running")
        elif run["conclusion"] != "success":
            found.append("check: it is red")
    return found


def approved_plan(plan):
    """Whether this text of a plan ends its reviews with an APPROVE."""
    try:
        read = verdicts.all_verdicts(verdicts.sections(front_matter.text_of(plan)), "Plan review") if plan else []
    except (front_matter.Unreadable, verdicts.Unreadable):
        return False
    return bool(read) and read[-1].word == "APPROVE"


def accepted_files(verdict):
    """The files that an APPROVE lets in though no version of the story names them."""
    if verdict is None or verdict.word != "APPROVE":
        return set()
    items = (ACCEPTED_ITEM.fullmatch(line.text.rstrip()) for line in verdict.accepted if not line.quoted)
    return {item[1] for item in items if item}


def scope_problems(versions, accepted):
    """What is outside in every version of the story, but for what a review accepted.

    Each version is the list of lines that the scope check printed, without those on owner paths.
    """
    if not versions:
        return ["scope: main has no such story, and the branch has no commit that froze one after its plan was approved"]
    # Judged by a story that can't be read, the list says nothing on the files.
    if broken := [line for lines in versions for line in lines if line.startswith("story: ")]:
        return broken
    let_in = {OUTSIDE.format(path) for path in accepted}
    return [line for line in versions[0] if all(line in lines for lines in versions[1:]) and line not in let_in]


def scope_notes(on_main, frozen):
    """What a reader has to know when the story that the branch froze lets a file in. Each is a list like above, or None."""
    if frozen is None:
        return []
    if on_main is None:
        return ["main has no such story, so the one of the approved plan decides alone, and nobody reviewed that text itself"]
    start, end = OUTSIDE.split("{}")
    alone = [line for line in on_main if line not in frozen and line.startswith(start) and line.endswith(end)]
    return [f"only the story of the approved plan names it: {line[len(start):-len(end)]}" for line in alone]


def after_review(commits, notes):
    """What came after the reviewed commit and needs a review of its own. `notes` is the path of the story's notes."""
    found = []
    for commit in commits:
        name = f"review: commit {commit.id[:7]}, after the reviewed one,"
        if commit.parents == 1:
            changed = [path for path, texts in commit.changed.items() if not is_record(path, *texts, notes)]
            found += [f"{name} changes {path}{MORE if path in (STATE, notes) else ''}" for path in changed]
        elif commit.parents != 2 or not commit.of_main:
            found.append(f"{name} merges something else than main")
        else:
            # A file in conflict can come out as one side has it, and then nothing differs.
            wrong = set(commit.conflicts) - {READINESS}
            wrong |= {path for path, texts in commit.changed.items() if path != READINESS or not same_but_table(*texts)}
            found += [f"{name} merges main and settles {path} by hand" for path in sorted(wrong)]
    return found


def same_but_table(before, after):
    """Whether two versions of readiness.md differ in the table alone. The gate holds the table to the stories."""
    try:
        parts = [text is not None and readiness.around(front_matter.text_of(text)) for text in (before, after)]
    except front_matter.Unreadable:
        return False
    return bool(parts[0]) and parts[0] == parts[1]


def is_record(path, before, after, notes=None):
    """Whether this change decides nothing: it writes down what is known already."""
    if after is None:
        return False
    if RECORD.fullmatch(path):
        return True
    if path not in (STATE, notes) or before is None:
        return False
    free = ("State",) if path == STATE else OPEN
    try:
        (held, old), (holds, new) = (as_written(front_matter.text_of(text), free) for text in (before, after))
    except (front_matter.Unreadable, verdicts.Unreadable):
        return False
    return holds == held and new[: len(old)] == old and not odd_heading(front_matter.text_of(after))


def odd_heading(text):
    """Whether something in it may be a heading for a reader alone. It could open a section that nobody reviewed."""
    above = ""
    for line in verdicts.lines_of(text):
        if not line.quoted and (not line.level and HEADING.match(line.text) or UNDERLINE.fullmatch(line.text) and not EMPTY.fullmatch(above)):
            return True
        above = "" if line.quoted or line.level else line.text
    return False


def as_written(text, free):
    """All that stands outside the free sections, and the code reviews one by one, with comments and headings.

    Of the reviews, the first is what stands before them. Empty lines at the end of a part don't count.
    """
    # It refuses a name that is used twice.
    verdicts.sections(text)
    # A heading in a comment or a code block is none.
    marks = [line for line in verdicts.lines_of(text) if line.level in (1, 2, 3)]
    held, reviews, name, start = [], [], None, 0
    lines = text.split("\n")
    for mark in [*marks, None]:
        part = "\n".join(lines[start : mark.number - 1 if mark else None]).rstrip()
        if name == "Code review" and name in free:
            reviews.append(part)
        elif name not in free:
            held.append(part)
        if mark:
            start = mark.number - 1
            if mark.level < 3:
                name = mark.title if mark.level == 2 else None
    return held, reviews
