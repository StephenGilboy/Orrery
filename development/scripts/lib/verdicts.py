"""Reads notes and plans by their headings, and the last verdict of a review in them (D-110).

What stands in a fenced code block is quoted, and what stands in an HTML comment isn't there:
neither is ever a heading or a verdict. A verdict is a heading in the form of
development/review/reviewer-brief.md. A line that only looks like one is refused, because
passing over it could hide a CHANGES and leave an older APPROVE last.
"""
import re
from dataclasses import dataclass, field

FORM = "### Round <n>: <verdict> (<tier> tier, <YYYY-MM-DD>, commit <sha>)"
VERDICT = re.compile(
    r"(Amendment, r|R)ound ([1-9][0-9]?)(?: \(([^()]+)\))?: (APPROVE|CHANGES|ESCALATE)"
    r" \((top|mid|cheaper) tier, ([0-9]{4}-[0-9]{2}-[0-9]{2}), commit ([0-9a-f]{7,40})\)"
)
# The list of files that a code review accepts though the story doesn't name them (D-208).
ACCEPTED = "Accepted outside the paths"
WORD = re.compile(r"(?<![A-Za-z])(?:APPROVE|CHANGES|ESCALATE)(?![A-Za-z])")
# A line of text that gives a verdict: behind any marks it opens with the word, or with a round
# and has the word later.
STRAY = re.compile(
    rf"[\W_]*(?:(?i:verdict)[\W_]+)?{WORD.pattern}|[\W_]*(?:\w+\W+){{0,3}}?(?i:round)[\W_]+[0-9]+(?![0-9]).*{WORD.pattern}"
)
# A line that a reader may see as a heading with a verdict in it.
HEADED = re.compile(rf"\s*#.*{WORD.pattern}")
# Headings and comments that are indented are text here: in a list they could be code.
HEADING = re.compile(r"(#{1,6})[ \t]+(.*?)(?:[ \t]+#+)?[ \t]*")
FENCE = re.compile(r"( {0,3})(?:(`{3,})[^`]*|(~{3,}).*)")
# A line that opens HTML, also behind the marks of a list or a quotation. What follows could be shown as it is written, or not at all.
HTML = re.compile(r"[ \t]*(?:(?:[-*+>]|[0-9]+[.)])[ \t]*)*<(?:[!?]|/?[A-Za-z][A-Za-z0-9-]*(?:[ \t/>]|$))")
# U+FEFF at the start of a file is unseen, and moves the first mark away from the start of its line.
CONTROL = re.compile(r"[\x00-\x08\x0b-\x1f\x7f\ufeff]")


class Unreadable(Exception):
    """Why a file, or the review in it, can't be read."""


@dataclass(frozen=True)
class Line:
    text: str
    quoted: bool = False
    # The number of # when it is a heading, and 0 when it is none.
    level: int = 0
    # Where it stands in the file, from 1.
    number: int = field(default=0, compare=False)

    @property
    def title(self):
        return HEADING.fullmatch(self.text)[2]


@dataclass(frozen=True)
class Verdict:
    round: int
    amendment: bool
    label: str | None
    word: str
    tier: str
    date: str
    commit: str
    # The lines of two lists below it. They don't make it another verdict.
    not_checked: tuple[Line, ...] = field(default=(), compare=False)
    accepted: tuple[Line, ...] = field(default=(), compare=False)


def lines_of(text):
    """The lines of a file, without its comments. What a reader might see in another way is refused."""
    lines, fence, margin, comment = [], None, 0, False
    for number, line in enumerate(text.split("\n"), 1):
        line = line.removesuffix("\r")
        # A carriage return alone ends a line for a reader.
        if CONTROL.search(line):
            raise Unreadable(f"line {number}: a control character or a byte order mark")
        if fence:
            # A code block in a list ends with the list, whether or not it was closed.
            if line.strip(" \t") and len(line) - len(line.lstrip(" ")) < margin:
                raise Unreadable(f"line {number}: it stands further left than the code block it is in")
            # What looks like its start could be the end of one that began behind a list mark.
            if margin and (STRAY.match(line) or HEADED.match(line)):
                raise Unreadable(f"line {number}: a verdict in an indented code block, which may not be one")
            lines.append(Line(line, quoted=True, number=number))
            if re.fullmatch(rf" {{0,3}}{fence[0]}{{{len(fence)},}}[ \t]*", line):
                fence = None
        elif comment or line.startswith("<!--"):
            _, end, rest = line.partition("-->")
            if rest.strip(" \t"):
                raise Unreadable(f"line {number}: text behind a comment")
            comment = not end
        elif opened := FENCE.fullmatch(line):
            fence, margin = opened[2] or opened[3], len(opened[1])
            lines.append(Line(line, quoted=True, number=number))
        elif HTML.match(line):
            raise Unreadable(f"line {number}: HTML other than a comment at the start of a line")
        else:
            heading = HEADING.fullmatch(line)
            lines.append(Line(line, level=len(heading[1]) if heading else 0, number=number))
    if fence or comment:
        raise Unreadable(f"a {'code block' if fence else 'comment'} is never closed")
    return lines


def sections(text):
    """The lines below each `## ` heading, by its name; what stands before the first is under None."""
    found, name = {None: []}, None
    for line in lines_of(text):
        if line.level not in (1, 2):
            found[name].append(line)
            continue
        if WORD.search(line.title):
            raise Unreadable(f"a verdict is a ### heading in the section of its review: {line.text}")
        name = line.title if line.level == 2 else None
        if name and name in found:
            raise Unreadable(f"## {name} is there twice")
        found.setdefault(name, [])
    return found


def all_verdicts(found, name):
    """Every verdict in the section of this name, in order. A line that only looks like one is refused."""
    for other, lines in found.items():
        for line in lines:
            if other != name and not line.quoted and (VERDICT.search(line.text) or HEADED.match(line.text)):
                raise Unreadable(f"a verdict outside ## {name}: {line.text.strip()}")
    read, listing = [], None
    names = ("Not checked", ACCEPTED)
    for line in found.get(name, ()):
        if not line.quoted and (line.level == 3 or STRAY.match(line.text) or HEADED.match(line.text)):
            if len(set(WORD.findall(line.text))) > 1:
                raise Unreadable(f"ambiguous, two verdicts on one line: {line.text.strip()}")
            if line.level != 3 or not (parts := VERDICT.fullmatch(line.title)):
                raise Unreadable(f"not a verdict of the form {FORM}: {line.text.strip()}")
            read.append((parts, {name: [] for name in names}))
            listing = None
        elif line.level:
            listing = line.title if line.title in names else None
        elif listing and read:
            read[-1][1][listing].append(line)
    return [
        Verdict(int(parts[2]), parts[1] != "R", *parts.groups()[2:], *(tuple(lists[name]) for name in names)) for parts, lists in read
    ]
