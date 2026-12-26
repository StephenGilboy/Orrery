"""Checks the story files, and that the readiness table says what they say (D-93).

    python3 -I development/scripts/backlog-lint.py [--root DIR] [--write]

The table is compared only when nothing else is wrong, since one made from half the stories would
be wrong too. --write puts a new one between the markers in readiness.md and leaves the rest.
Exit 0 clean or written, 1 with one finding a line, 2 on bad usage.
"""
import argparse
import re
import sys
from graphlib import CycleError, TopologicalSorter
from pathlib import Path

# With -I, Python does not look in this folder by itself.
sys.path.append(str(Path(__file__).parent / "lib"))
import front_matter
import readiness
import repo_paths

STORIES = "development/backlog/stories"
READINESS = "development/backlog/readiness.md"
DECISIONS = ("development/decisions", "requirements/decisions")
COMMAND = "python3 -I development/scripts/backlog-lint.py --write"

REQUIRED = (
    "id", "context", "epic", "title", "type", "wave", "branch", "model_tier",
    "paths", "depends_on", "decisions", "blocked_by_oq", "acceptance", "tasks",
)
OPTIONAL = ("security", "status")
CONTEXTS = ("Platform", "app", "core", "git", "index", "mcp", "service", "store")
EPICS = ("APP", "CORE", "GIT", "IDX", "MCP", "PLAT", "STO", "SVC")
TYPES = ("domain", "platform", "security", "shell", "spike")
TIERS = ("mid", "top")

SLUG = r"[a-z0-9]+(?:-[a-z0-9]+)*"
STORY_ID = re.compile(r"[A-Z]+-[0-9]{4}")
STORY_NAME = re.compile(rf"{STORY_ID.pattern}-{SLUG}\.md")
# The id is taken from a wrong name too, so that the stories that need this one are not at fault.
STORY_FILE = re.compile(rf"({STORY_ID.pattern})\b.*")
DECISION_ID = re.compile(r"D-[0-9]+")
DECISION_NAME = re.compile(rf"D-([0-9]{{4}})-{SLUG}\.md")
HEADING = re.compile(r"^### D-([0-9]+)", re.M)


def is_list_of(value, form):
    return isinstance(value, tuple) and all(form.fullmatch(item) for item in value)


def story_problems(name, fields, text):
    """What is wrong in one story, by its file name, its fields and its text."""
    found = [f"{key} is missing" for key in REQUIRED if key not in fields]
    found += [f"{key} is not a field of a story" for key in fields if key not in REQUIRED + OPTIONAL]

    def expect(key, holds, problem):
        if key in fields and not holds(fields[key]):
            found.append(problem)

    for key, allowed in (("context", CONTEXTS), ("epic", EPICS), ("type", TYPES), ("model_tier", TIERS)):
        expect(key, allowed.__contains__, f"{key} is one of {', '.join(allowed)}")
    for key in ("paths", "acceptance", "tasks", "security"):
        expect(key, lambda v: isinstance(v, tuple) and v and all(v), f"{key} is a list with something in it")
    entries = fields.get("paths")
    wrong = [entry for entry in entries if entry and not repo_paths.is_entry(entry)] if isinstance(entries, tuple) else []
    # A wrong entry is told now, since the paths of a story can't be mended once its plan is approved.
    found += [f"paths names {entry!r}, and {repo_paths.FORM}" for entry in wrong]
    expect("title", lambda v: v and isinstance(v, str), "title is empty or a list")
    # In the table it would be taken for the marker, and no later run could write the table.
    expect("title", lambda v: readiness.BEGIN not in v and readiness.END not in v, "title holds a marker of the readiness table")
    expect("wave", lambda v: isinstance(v, str) and re.fullmatch("[0-9]+", v), "wave is a whole number")
    stem = name.removesuffix(".md")
    expect("branch", lambda v: v == f"story/{stem}", f"branch is story/{stem}, as the file is named")
    expect("depends_on", lambda v: is_list_of(v, STORY_ID), "depends_on is a list of ids like CORE-0001, or []")
    expect("decisions", lambda v: is_list_of(v, DECISION_ID), "decisions is a list of numbers like D-07, or []")
    expect("blocked_by_oq", lambda v: v == (), "blocked_by_oq is []: a chunk that waits for an open question gets no stories yet")
    # One spelling, so that a search for the line finds every story that is done.
    expect("status", lambda v: v == "done" and "\nstatus: done\n" in text, "status is left out, or the line is exactly status: done")

    own, epic = fields.get("id"), fields.get("epic")
    if own is not None and not (isinstance(own, str) and STORY_ID.fullmatch(own) and epic in (None, own.split("-")[0])):
        found.append("id is the epic and four digits, like CORE-0001")
    elif own is not None and not (STORY_NAME.fullmatch(name) and name.startswith(f"{own}-")):
        found.append(f"the file of {own} is named {own}-<slug>.md")
    return found


def shared(ids):
    """The paths whose id another path has too, from {path: id}."""
    taken = list(ids.values())
    return [path for path, own in ids.items() if taken.count(own) > 1]


def reference_findings(stories, ids, numbers):
    """What the stories name that is not there."""
    found = [(path, f"{ids[path]} is the id of another story too") for path in shared(ids)]
    for path, fields in stories.items():
        depends_on, decisions = fields.get("depends_on"), fields.get("decisions")
        if is_list_of(depends_on, STORY_ID):
            missing = [dep for dep in depends_on if dep not in ids.values()]
            found += [(path, f"depends_on names {dep}, and there is no such story") for dep in missing]
            twice = [dep for dep in dict.fromkeys(depends_on) if depends_on.count(dep) > 1]
            found += [(path, f"depends_on names {dep} twice") for dep in twice]
        if is_list_of(decisions, DECISION_ID):
            missing = [decision for decision in decisions if int(decision[2:]) not in numbers.values()]
            found += [(path, f"decisions names {decision}, and no file has that number") for decision in missing]
    return found


def loop_findings(stories, ids):
    """Each loop of dependencies, named from its smallest id. One link of it is cut to look for the next."""
    graph, paths = {}, {}
    for path, fields in stories.items():
        if path in ids:
            depends_on = fields.get("depends_on")
            graph[ids[path]] = list(depends_on) if isinstance(depends_on, tuple) else []
            paths[ids[path]] = path
    found = []
    while True:
        try:
            TopologicalSorter(graph).prepare()
            return found
        except CycleError as problem:
            # Python names each before the one that depends on it, and the first again at the end.
            loop = problem.args[1][:0:-1]
        start = loop.index(min(loop))
        loop = [*loop[start:], *loop[:start], loop[start]]
        found.append((paths[loop[0]], f"a loop, each depends on the next: {', '.join(loop)}"))
        graph[loop[0]] = [dep for dep in graph[loop[0]] if dep != loop[1]]


def decision_findings(texts, numbers):
    """What is wrong in the decision files. The text of one that can't be read is None."""
    found = [(path, "a decision's file is named D-<four digits>-<slug>.md") for path in texts if path not in numbers]
    found += [(path, f"D-{numbers[path]:02} is the number of another file too") for path in shared(numbers)]
    for path, number in numbers.items():
        if texts[path] is not None and [int(n) for n in HEADING.findall(texts[path])] != [number]:
            found.append((path, f"its one heading of the form ### D-nn is D-{number:02}, as the file is named"))
    return found


def table(stories):
    rows = ["| Wave | Story | Can start when | Done |", "| --- | --- | --- | --- |"]
    for story in sorted(stories.values(), key=lambda s: (int(s["wave"]), s["id"])):
        title = story["title"].replace("\\", "\\\\").replace("|", "\\|")
        *first, last = story["depends_on"] or ("",)
        start = f"{', '.join(first)}{' and ' if first else ''}{last} merged" if last else "now"
        rows.append(f"| {story['wave']} | {story['id']} {title} | {start} | {'yes' if 'status' in story else 'no'} |")
    return "\n".join(rows)


def with_table(text, new):
    """The text of readiness.md with this table, or None when its markers are not one pair."""
    if (around := readiness.around(text)) is None:
        return None
    return f"{around[0]}{readiness.BEGIN}\n\n{new}\n\n{readiness.END}{around[1]}"


def read_folder(root, folder, read, found):
    """What `read` makes of each Markdown file of a folder, by path, or None with a finding."""
    paths = sorted(f"{folder}/{path.name}" for path in (root / folder).glob("*.md"))
    return {path: read_file(root, path, read, found) for path in paths}


def read_file(root, path, read, found):
    try:
        return read((root / path).read_bytes())
    except front_matter.Unreadable as problem:
        found.append((path, str(problem)))
    except OSError:
        found.append((path, "not a file"))
    return None


def named(paths, form):
    """The id in each file name that has the right form, by path."""
    names = {path: form.fullmatch(Path(path).name) for path in paths}
    return {path: name[1] for path, name in names.items() if name}


def check(root, write):
    """Every finding, as (path, what is wrong). Writes the table when asked and nothing else is wrong."""
    found = []
    files = read_folder(root, STORIES, lambda data: (front_matter.read(data), front_matter.text_of(data)), found)
    texts = {}
    for folder in DECISIONS:
        texts |= read_folder(root, folder, front_matter.text_of, found)
    if not files:
        found.append((STORIES, "no story here"))
    # A story goes by the id in its name, so that one that can't be read is still there for the others.
    ids = named(files, STORY_FILE)
    numbers = {path: int(number) for path, number in named(texts, DECISION_NAME).items()}
    stories = {path: file[0] for path, file in files.items() if file}
    for path, file in files.items():
        if file:
            found += [(path, problem) for problem in story_problems(Path(path).name, *file)]
    found += reference_findings(stories, ids, numbers) + loop_findings(stories, ids) + decision_findings(texts, numbers)
    old = read_file(root, READINESS, front_matter.text_of, found)
    if found:
        return found
    new = with_table(old, table(stories))
    if new is None:
        return [(READINESS, f"the table stands between one {readiness.BEGIN} and one {readiness.END} after it")]
    if new != old and not write:
        return [(READINESS, f"the table differs from the stories; to write it anew: {COMMAND}")]
    if new != old:
        (root / READINESS).write_bytes(new.encode())
    return []


def main():
    parser = argparse.ArgumentParser(description="Checks the story files and the readiness table.")
    parser.add_argument("--root", type=Path, default=Path(__file__).resolve().parents[2], help="the checkout, if not this one")
    parser.add_argument("--write", action="store_true", help="write the readiness table from the stories")
    options = parser.parse_args()
    if not (options.root / STORIES).is_dir():
        parser.error(f"no {STORIES} in {options.root}")
    found = check(options.root, options.write)
    for path, problem in sorted(found):
        print(f"{path}: {problem}")
    return 1 if found else 0


if __name__ == "__main__":
    sys.exit(main())
