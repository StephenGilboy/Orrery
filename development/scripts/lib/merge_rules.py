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
# The lines that may follow a review (D-208). None of them is a heading of level 1 or 2 for a reader, or makes one of
# its neighbours, in a list, a quotation, a code block or anywhere else, so nobody has to know where they stand:
# an empty line, a heading of level 3 or deeper, or text behind at most one list mark. Text starts with a letter, a
# number that is no list mark, a sign that means nothing there, or one that means something only before a blank.
KNOWN = re.compile(
    r"[ \t]*|#{3,6}[ \t].*|[ \t]*(?:(?:[-*+]|[0-9]+[.)])[ \t]+)?"
    r"(?:[^\W\d]|[0-9]+(?![0-9]|[.)](?:[ \t]|$))|[`~|\"'(){}\]\\/$%&.,:;!?@“”‘’…]|\[(?!\^)|#+[^\s#]|[-*+]+[^\s*+-]).*"
)
# The one kind of HTML that is a heading wherever it stands.
TAG = re.compile(r"<[hH][0-9]")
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
            reasons = {path: why_no_record(path, *texts, notes) for path, texts in commit.changed.items()}
            found += [f"{name} changes {path}{why}" for path, why in reasons.items() if why is not None]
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


def why_no_record(path, before, after, notes=None):
    """None when this change decides nothing, since it writes down what is known already. Else the reason, behind the path."""
    if after is not None and RECORD.fullmatch(path):
        return None
    if path not in (STATE, notes):
        return ""
    if before is None or after is None:
        return MORE
    free = ("State",) if path == STATE else OPEN
    try:
        (held, _, old), (holds, others, new) = (as_written(front_matter.text_of(text), free) for text in (before, after))
    except (front_matter.Unreadable, verdicts.Unreadable):
        return MORE
    if holds != held or [part for _, part in new[: len(old)]] != [part for _, part in old]:
        return MORE
    odd = unknown_line(others + new[len(old) :])
    return odd and f": a reader could take line {odd} for a heading, or its form isn't known (D-208)"


def unknown_line(parts):
    """The number of the first line in these parts that has no known form, or None."""
    lines = (found for start, part in parts for found in enumerate(part.split("\n"), start))
    return next((number for number, line in lines if not KNOWN.fullmatch(line) or TAG.search(line)), None)


def form_notes(notes):
    """What a builder has to know before the review: a commit after it is judged by every line of the open sections."""
    try:
        odd = notes and unknown_line(as_written(front_matter.text_of(notes), OPEN)[1])
    except (front_matter.Unreadable, verdicts.Unreadable):
        return []
    return [f"line {odd} of the story's notes has no known form, so they can't change any more after an APPROVE (D-208)"] if odd else []


def as_written(text, free):
    """What stands outside the free sections, the parts of the free ones, and the code reviews one by one.

    All with comments and headings, but for the names of the free sections. The parts and reviews come with the number
    of their first line. The first review is what stands before them. Empty lines at the end of a part don't count.
    """
    # It refuses a name that is used twice.
    verdicts.sections(text)
    # A heading in a comment or a code block is none.
    marks = [line for line in verdicts.lines_of(text) if line.level in (1, 2, 3)]
    held, parts, reviews, name, start = [], [], [], None, 1
    lines = text.split("\n")
    for mark in [*marks, None]:
        part = "\n".join(lines[start - 1 : mark.number - 1 if mark else None]).rstrip()
        if name not in free:
            held.append(part)
        else:
            (reviews if name == "Code review" else parts).append((start, part))
        if mark:
            if mark.level < 3:
                name = mark.title if mark.level == 2 else None
            start = mark.number + (mark.level < 3 and name in free)
    return held, parts, reviews
