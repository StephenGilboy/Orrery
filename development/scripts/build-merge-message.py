"""Builds the squash message of a story's pull request from its files (D-110).

    python3 -I development/scripts/build-merge-message.py --dir FACTS --out OUT

The layout is development/merge-message-template.md. FACTS holds these files, and each has to be
there, since one that is missing could mean that whoever gathered them failed:

    story.md, plan.md, notes.md    as they are on the pull request's head
    notes-before.md                the notes as main has them; empty when main has none
    title, number                  of the pull request
    decisions-added                the decisions it adds, one D-nn on a line; may be empty
    trailers                       the attribution lines of its commits; may be empty

OUT gets subject.txt and body.txt. Exit 0 when they are written; 1 when the message is refused,
with a line for each reason and nothing written; 2 on bad usage.
"""
import argparse
import re
import sys
import textwrap
from dataclasses import dataclass
from itertools import takewhile
from pathlib import Path

# With -I, Python does not look in this folder by itself.
sys.path.append(str(Path(__file__).parent / "lib"))
import front_matter
import verdicts

FACTS = ("story.md", "plan.md", "notes.md", "notes-before.md", "title", "number", "decisions-added", "trailers")
WIDTH = 72
BACKLOG = "development/backlog"
BUILT = "What was built"
# The headings that AGENTS.md asks of every notes file.
REQUIRED = (
    BUILT, "Why", "How it's tested", "Deviations from the approved plan", "New dependencies", "Blockers",
    "Surprises", "What slowed me down",
)
TITLE = re.compile(r"(feat|fix|refactor|docs|chore|test)\(([A-Z]+-[0-9]{4})\): (\S.*)")
TRAILER = re.compile(
    r"(?i:Co-Authored-By): [^<>]*[^<>\s] <[^<>\s@]+@[^<>\s@]+>|Claude-Session: https://claude\.ai/code/session_\w+"
)
PRIVATE = {
    "an email address": re.compile(r"[\w.%+-]+@(?:[\w-]+\.)+[^\W\d_]{2,}"),
    "a session link": re.compile(r"claude\.ai/(?:code|chat|share|project)/\S|\b(?:session|cse)_[0-9A-Za-z]{16,}", re.I),
}
ITEM = re.compile(r"([ \t]*)([-*+]|[0-9]+[.)])[ \t]+(.*)")
NONE = re.compile(r"(?:none|nothing)\.?", re.I)


@dataclass(frozen=True)
class Block:
    """A paragraph, an item of a list, or lines that are kept as they are, laid out for the message."""
    text: str
    # Whether an empty line stands before it.
    apart: bool
    paragraph: bool = False

    def leads(self, other):
        """Whether another block, further down, can stand below this one: any item, or for an item a deeper one."""
        depth, other_depth = (len(block.text) - len(block.text.lstrip()) for block in (self, other))
        return not other.paragraph and (self.paragraph or other_depth > depth)


def wrap(text, first="", rest=""):
    return textwrap.fill(
        " ".join(text.split()), WIDTH, initial_indent=first, subsequent_indent=rest,
        break_long_words=False, break_on_hyphens=False,
    )


def blocks(lines):
    """The blocks of a section."""
    found, kind, held, apart = [], None, [], False

    def close():
        nonlocal kind, held
        if kind == "kept":
            found.append(Block("\n".join(held), apart))
        elif kind:
            first, rest, words = held[0]
            found.append(Block(wrap(" ".join([words, *held[1:]]), first, rest), apart, paragraph=not first))
        kind, held = None, []

    empty = False
    for line in lines:
        text = line.text.rstrip()
        if not text and not line.quoted:
            close()
            empty = True
            continue
        kept = line.quoted or line.level or text.lstrip().startswith("|")
        item = None if kept else ITEM.fullmatch(text)
        if kept and kind == "kept" or not kept and not item and kind == "words":
            held.append(text)
            continue
        close()
        apart, empty = empty, False
        if kept:
            kind, held = "kept", [text]
        elif item:
            first = f"{item[1]}{item[2]} "
            kind, held = "words", [(first, " " * len(first), item[3])]
        else:
            indent = text[: len(text) - len(text.lstrip())]
            kind, held = "words", [(indent, indent, text)]
    close()
    return found


def laid_out(found):
    return "".join(("\n\n" if block.apart else "\n") * bool(i) + block.text for i, block in enumerate(found))


def labelled(label, found):
    """`Label: text` for one paragraph, and else the blocks below the label."""
    if len(found) == 1 and found[0].paragraph:
        return wrap(f"{label}: {found[0].text}")
    return f"{label}:\n{laid_out(found)}"


def subject_of(kind, story_id, title, number):
    """At most 72 characters: a long title is cut at a word, and nothing else is."""
    head, tail = f"{kind}({story_id}): ", f" (#{number})"
    return head + textwrap.shorten(title, WIDTH - len(head) - len(tail), placeholder="...", break_on_hyphens=False) + tail


def research_of(found):
    """The sources in the plan's table with the day each was read, or the plan's own words."""
    rows = [[cell.strip() for cell in row.strip("|").split("|")] for block in found for row in block.text.split("\n") if row.startswith("|")]
    if len(rows) > 2:
        day = rows[0].index("Read on") if "Read on" in rows[0] else None
        sources = [row[0] + (f" (read {row[day]})" if day is not None and len(row) > day else "") for row in rows[2:]]
        return [Block(wrap(source, "- ", "  "), False) for source in sources]
    if found and found[0].text.lower().startswith("not a security story"):
        return [Block("not a security story", False, paragraph=True)]
    return found


def said(verdict):
    amendment = " of the amendment" if verdict.amendment else ""
    label = f" ({verdict.label})" if verdict.label else ""
    return f"{verdict.word} in round {verdict.round}{amendment}{label}, by {verdict.tier} tier, at {verdict.commit[:7]}"


class Refusals(list):
    """Every reason why there is no message."""

    def read(self, name, reader, *args):
        """What a reader makes of a file, or None and its reason."""
        try:
            return reader(*args)
        except (front_matter.Unreadable, verdicts.Unreadable) as problem:
            self.append(f"{name}: {problem}")

    def verdicts(self, name, found, section):
        """Every verdict of a review, whose last has to be an APPROVE."""
        read = self.read(name, verdicts.all_verdicts, found, section)
        if read == []:
            self.append(f"{name}: no verdict in ## {section}")
        elif read and read[-1].word != "APPROVE":
            self.append(f"{name}: the last verdict in ## {section} is {read[-1].word}")
        return read or []


def build(facts):
    """The subject and the body, and every reason to refuse them."""
    refused = Refusals()
    for name in ("story.md", "plan.md", "notes.md", "title"):
        for number, line in enumerate(facts[name].split("\n"), 1):
            refused += [f"{name}: {what} on line {number}" for what, form in PRIVATE.items() if form.search(line)]

    fields = refused.read("story.md", front_matter.read, facts["story.md"].encode()) or {}
    refused += [f"story.md: it has no {key}" for key in ("title", "branch", "decisions") if fields and key not in fields]
    story, plan, notes, before = (
        refused.read(name, verdicts.sections, facts[name]) or {} for name in ("story.md", "plan.md", "notes.md", "notes-before.md")
    )
    title = TITLE.fullmatch(facts["title"].strip())
    if not title or title[2] != fields.get("id"):
        refused.append("title: it is not <type>(<ID>): <title> with the id of the story")

    def required(name, found, section):
        now = blocks(found.get(section, ()))
        if found and not now:
            refused.append(f"{name}: ## {section} is missing or empty")
        return now

    def new(section):
        """What the notes say in a section and did not say on main, so that a part tells only of itself."""
        there = {block.text for block in blocks(before.get(section, ()))}
        now = blocks(notes.get(section, ()))
        fresh = [block.text not in there for block in now]
        for place, block in enumerate(now):
            # "Not tested:" stays above a new item, which would say the opposite without it.
            if block.text.endswith(":"):
                below = takewhile(lambda at: block.leads(now[at]), range(place + 1, len(now)))
                fresh[place] = fresh[place] or any(fresh[at] for at in below)
        return [block for block, told in zip(now, fresh) if told]

    def told(section):
        now = blocks(notes.get(section, ()))
        nothing = len(now) == 1 and NONE.fullmatch(now[0].text)
        return [Block("none", False, paragraph=True)] if nothing else new(section) or [Block("none new", False, paragraph=True)]

    intent = required("story.md", story, "Intent")
    research = required("plan.md", plan, "Research")
    for section in REQUIRED:
        required("notes.md", notes, section)
    if blocks(notes.get(BUILT, ())) and not new(BUILT):
        refused.append(f"notes.md: ## {BUILT} says nothing that main doesn't have")
    plan_reviews = refused.verdicts("plan.md", plan, "Plan review") if plan else []
    code_reviews = refused.verdicts("notes.md", notes, "Code review") if notes else []
    unchecked = blocks(code_reviews[-1].not_checked) if code_reviews else []
    if code_reviews and not unchecked:
        refused.append("notes.md: the last code review has no list under #### Not checked")
    earlier = refused.read("notes-before.md", verdicts.all_verdicts, before, "Code review") or []
    if code_reviews and code_reviews[: len(earlier)] != earlier:
        refused.append("notes.md: a code review that main has is gone or was changed")
    elif code_reviews and len(code_reviews) == len(earlier):
        refused.append("notes.md: no code review that main doesn't have, so the notes hold no review of this part")
    trailers = [line for line in facts["trailers"].split("\n") if line]
    refused += [f"trailers: line {number} is not an attribution" for number, line in enumerate(trailers, 1) if not (TRAILER.fullmatch(line) and line.isprintable())]
    if refused:
        return None, None, refused

    story_id, whole = fields["id"], fields["title"]
    # A part has a name of its own, most often behind the story's title.
    part = title[3].removeprefix(whole).lstrip(":, ")
    named = f"{whole}: {part}" if part and title[3].startswith(whole) else whole
    done = "status" in fields
    in_parts = not done or facts["notes-before.md"] != ""
    place = ("A part of the story, which is now done" if done else "A part of the story, with more to follow") + (f": {part}" if part else "")
    added = facts["decisions-added"].split()
    decisions = [f"{name} (new)" if name in added else name for name in dict.fromkeys([*fields["decisions"], *added])]
    followups = dict.fromkeys(re.findall(r"\bFU-[0-9]{4}\b", laid_out(new("Follow-ups"))))
    security = [wrap(line, "- ", "  ") for line in fields.get("security", ())] or ["- not at a trust boundary"]
    paragraphs = [
        "Intent\n" + laid_out(intent) + (f"\n\n{wrap(place)}" if in_parts else ""),
        "What changed\n" + laid_out(new(BUILT)),
        "Why\n" + laid_out(new("Why") or blocks(notes["Why"])),
        wrap(f"Decisions: {', '.join(decisions) or 'none'}") + "\n"
        + labelled("Deviations from the story", told("Deviations from the approved plan")),
        "\n".join(["Security" + (", for the whole story" if in_parts else ""), *security, labelled("Research", research_of(research))]),
        "Tests\n" + laid_out(new("How it's tested") or blocks(notes["How it's tested"])),
        f"Reviews\nPlan review: {said(plan_reviews[-1])}\nCode review: {said(code_reviews[-1])}\n" + labelled("Not checked", unchecked),
        wrap(f"Follow-ups: {', '.join(followups) or 'none'}") + "\n" + labelled("Surprises", told("Surprises")),
        f"Story: {BACKLOG}/stories/{fields['branch'].removeprefix('story/')}.md\nPlan: {BACKLOG}/plans/{story_id}.md\n"
        f"Notes: {BACKLOG}/pr-notes/{story_id}.md\nPR: #{facts['number'].strip()}",
    ]
    if trailers:
        paragraphs.append("\n".join(dict.fromkeys(trailers)))
    return subject_of(title[1], story_id, named, facts["number"].strip()), "\n\n".join(paragraphs), refused


def main():
    parser = argparse.ArgumentParser(description="Builds the squash message of a story's pull request.")
    parser.add_argument("--dir", required=True, metavar="FACTS", type=Path)
    parser.add_argument("--out", required=True, metavar="OUT", type=Path)
    options = parser.parse_args()
    try:
        facts = {name: (options.dir / name).read_bytes().decode() for name in FACTS}
    except (OSError, UnicodeDecodeError) as problem:
        parser.error(str(problem))
    if not re.fullmatch(r"[1-9][0-9]{0,8}\n?", facts["number"]):
        parser.error("number holds the number of the pull request")
    if not re.fullmatch(r"(?:D-[0-9]+\n?)*", facts["decisions-added"]):
        parser.error("decisions-added holds one D-nn on each line")
    subject, body, refused = build(facts)
    if refused:
        print("\n".join(refused))
        return 1
    options.out.mkdir(parents=True, exist_ok=True)
    (options.out / "subject.txt").write_text(subject + "\n", encoding="utf-8")
    (options.out / "body.txt").write_text(body + "\n", encoding="utf-8")
    return 0


if __name__ == "__main__":
    sys.exit(main())
