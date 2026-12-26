"""Checks that a change stays inside what its story may change, and names what Stephen merges (D-107).

    git diff -z --name-only --no-renames BASE...HEAD | python3 -I development/scripts/changed-scope.py \\
        --story FILE --story-id ID [--readiness BEFORE AFTER] [--manifest BEFORE AFTER]

Without --no-renames, git names a moved file by its new path only, and nothing here can tell.
The story is the one frozen when its plan was approved: this script trusts its caller for that.
--readiness and --manifest are both versions of readiness.md and of the workspace's Cargo.toml.
Without them, a changed readiness.md is refused and a changed Cargo.toml counts as Stephen's.
Prints a line for each finding: `story: why`, `outside: PATH: why`, and `owner: PATH` for a path
that only Stephen merges. Exit 1 with a story or an outside line, 0 with none, 2 on bad usage.
"""
import argparse
import re
import sys
import tomllib
from pathlib import Path

# With -I, Python does not look in this folder by itself.
sys.path.append(str(Path(__file__).parent / "lib"))
import front_matter
import readiness
import repo_paths

BACKLOG = "development/backlog"
READINESS = f"{BACKLOG}/readiness.md"
MANIFEST = "Cargo.toml"
CRATE_MANIFEST = re.compile(r"crates/[^/]+/Cargo\.toml")
# What every story may change (D-39, D-60), beside the files named for it.
SHARED = re.compile(
    r"GLOSSARY\.md|development/threat-model\.md|development/learning/lessons/[a-z0-9-]+\.md"
    r"|development/(?:decisions/D|backlog/followups/FU)-[0-9]{4}-[a-z0-9-]+\.md"
)


def read_story(data, story_id):
    """The entries of the story's paths, the path of its own file, and what is wrong with it."""
    try:
        fields = front_matter.read(data)
    except front_matter.Unreadable as problem:
        return (), None, [str(problem)]
    if fields.get("id") != story_id:
        return (), None, [f"its id is not {story_id}"]
    branch, entries = fields.get("branch"), fields.get("paths")
    # The lint holds the branch and the name of the file equal.
    if not isinstance(branch, str) or not re.fullmatch(rf"story/{re.escape(story_id)}-[a-z0-9-]+", branch):
        return (), None, [f"its branch is not story/{story_id}-<slug>"]
    if not isinstance(entries, tuple) or not entries:
        return (), None, ["paths is a list with something in it"]
    wrong = [f"paths names {entry!r}, and {repo_paths.FORM}" for entry in entries if not repo_paths.is_entry(entry)]
    return entries, f"{BACKLOG}/stories/{branch.removeprefix('story/')}.md", wrong


def outside(changed, entries, own_file, story_id, table_only):
    """The changed paths the story may not change, each with the reason."""

    def covered(path):
        return any(repo_paths.covers(entry, path) for entry in entries)

    allowed = {own_file, f"{BACKLOG}/plans/{story_id}.md", f"{BACKLOG}/pr-notes/{story_id}.md"}
    if own_file in changed and table_only:
        allowed.add(READINESS)
    if any(CRATE_MANIFEST.fullmatch(path) and covered(path) for path in changed):
        allowed |= {MANIFEST, "Cargo.lock"}
    found = []
    for path in changed:
        if problem := repo_paths.name_problem(path):
            found.append((path, problem))
        elif not (path in allowed or SHARED.fullmatch(path) or covered(path)):
            found.append((path, "outside the story's paths"))
    return found


def only_table_differs(versions):
    """Whether two versions of readiness.md, as bytes, are the same around the table."""
    try:
        before, after = (readiness.around(front_matter.text_of(data)) for data in versions)
    except front_matter.Unreadable:
        return False
    return before is not None and before == after


def same_lints(versions):
    """Whether two versions of the workspace's manifest, as bytes, are known to have the same lint tables."""
    try:
        read = [tomllib.loads(data.decode()) for data in versions]
        before, after = ((manifest.get("lints"), manifest.get("workspace", {}).get("lints")) for manifest in read)
    except (ValueError, AttributeError):
        return False
    return before == after


def shown(path):
    """The path as it is printed: always on one line, and never bytes that a terminal acts on."""
    return ascii(path) if repo_paths.name_problem(path) else path


def main():
    parser = argparse.ArgumentParser(description="Checks that a change stays inside what its story may change.")
    parser.add_argument("--story", required=True, metavar="FILE", help="the story as it was when its plan was approved")
    parser.add_argument("--story-id", required=True, metavar="ID")
    parser.add_argument("--readiness", nargs=2, default=(), metavar=("BEFORE", "AFTER"))
    parser.add_argument("--manifest", nargs=2, default=(), metavar=("BEFORE", "AFTER"))
    options = parser.parse_args()
    try:
        story = Path(options.story).read_bytes()
        tables = [Path(name).read_bytes() for name in options.readiness]
        manifests = [Path(name).read_bytes() for name in options.manifest]
    except OSError as problem:
        parser.error(str(problem))
    listed = sys.stdin.buffer.read()
    if not listed.endswith(b"\0"):
        parser.error("standard input holds the changed paths, at least one and each ended by a zero byte")
    changed = [path.decode(errors="surrogateescape") for path in listed[:-1].split(b"\0")]

    entries, own_file, wrong = read_story(story, options.story_id)
    # Judged against a story that is wrong, every file would be one more false line.
    found = [] if wrong else outside(changed, entries, own_file, options.story_id, bool(tables) and only_table_differs(tables))
    owners = [
        path for path in changed
        if repo_paths.is_owner_path(path) or (path == MANIFEST and not (manifests and same_lints(manifests)))
    ]
    lines = [f"story: {problem}" for problem in wrong]
    lines += [f"outside: {shown(path)}: {problem}" for path, problem in found]
    lines += [f"owner: {shown(path)}" for path in owners]
    print("\n".join(lines), end="\n" if lines else "")
    return 1 if wrong or found else 0


if __name__ == "__main__":
    sys.exit(main())
