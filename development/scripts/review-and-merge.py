"""Says whether a pull request may merge: its scope, its reviews and its check (D-42, D-208).

    python3 -I development/scripts/review-and-merge.py --dry-run NUMBER

Start it from a checkout of main, never from the pull request's own branch: a copy can't vouch for
itself. It reads git and GitHub, runs changed-scope.py and build-merge-message.py from its own
folder, and writes nothing to GitHub. It needs git 2.38 or newer, and gh.
Prints a line for each problem, `note:` lines that refuse nothing, and the squash message whenever
it can be built. Exit 0 when nothing stands in the way; 1 when something does, also when it is only
that Stephen merges it; 2 on bad usage.
"""
import argparse
import json
import os
import re
import subprocess
import sys
import tempfile
from functools import cache
from pathlib import Path

HERE = Path(__file__).resolve().parent
ROOT = HERE.parents[1]
# With -I, Python does not look in this folder by itself.
sys.path.append(str(HERE / "lib"))
import front_matter
import merge_rules
import verdicts

REPOSITORY = "StephenGilboy/Orrery"
SCRIPTS = "development/scripts"
MANIFEST = "Cargo.toml"
TITLE = re.compile(r"(?:feat|fix|refactor|docs|chore|test)\(([A-Z]+-[0-9]{4})\): \S.*")
DECISION = re.compile(r"(?:development|requirements)/decisions/D-0*([0-9]{2,4})-[^/]+\.md")
OBJECT = re.compile(r"[0-9a-f]{40}")


class Failed(Exception):
    """Something could not be read, so nothing can be said."""


def run(command, given=None, codes=(0,)):
    """What a program printed, and its exit code. Any other code than these ends the script."""
    done = subprocess.run([str(part) for part in command], input=given, capture_output=True, cwd=ROOT, env=environment())
    if done.returncode not in codes:
        said = done.stderr.decode(errors="replace").strip().split("\n")[-1]
        raise Failed(f"{Path(command[0]).name} {command[-1]} ended with {done.returncode}: {said}")
    return done.stdout, done.returncode


@cache
def environment():
    """Ours without what a hook sets, which would make git work on another repository."""
    named = subprocess.run(["git", "rev-parse", "--local-env-vars"], capture_output=True, text=True, check=True).stdout.split()
    drop = set(named) - {"GIT_CONFIG_COUNT", "GIT_CONFIG_PARAMETERS"}
    return {name: value for name, value in os.environ.items() if name not in drop} | {"GIT_NO_REPLACE_OBJECTS": "1"}


def git(*args, codes=(0,)):
    return run(["git", *args], codes=codes)


def lines(*args):
    # Not by splitlines, which also cuts at characters that a commit can have in its subject.
    return git(*args)[0].decode(errors="surrogateescape").split("\n")[:-1]


def github(path):
    """What GitHub's REST API answers."""
    return json.loads(run(["gh", "api", "--hostname", "github.com", f"repos/{REPOSITORY}/{path}"])[0])


@cache
def files(tree):
    """Every file of a commit or a tree: its mode and its object, by path."""
    listed = git("ls-tree", "-r", "-z", "--full-tree", tree)[0].decode(errors="surrogateescape")
    entries = (entry.split("\t", 1) for entry in listed.split("\0")[:-1])
    return {path: tuple(about.split(" ")) for about, path in entries}


def text(tree, path):
    """The bytes of a file, or None when the commit has none of this name."""
    if path not in files(tree):
        return None
    _, kind, blob = files(tree)[path]
    return git("cat-file", kind, blob)[0]


def changed(before, after):
    """The paths that differ, both names of a file that moved."""
    old, new = files(before), files(after)
    return sorted(path for path in {*old, *new} if old.get(path) != new.get(path))


def changed_texts(before, after):
    """The same with both texts, where a rule reads them: those of plain files, and None for a link or anything else."""
    def plain(tree, path):
        return text(tree, path) if path.endswith(".md") and files(tree).get(path, " ")[0] == "100644" else None

    return {path: (plain(before, path), plain(after, path)) for path in changed(before, after)}


def is_ancestor(older, newer):
    return git("merge-base", "--is-ancestor", older, newer, codes=(0, 1))[1] == 0


def own_differences(main):
    """Which of the files that decide are not as they are on main, or not there at all."""
    ours = {path for path in (HERE / "lib").rglob("*") if (path.is_file() or path.is_symlink()) and "__pycache__" not in path.parts}
    ours |= {HERE / name for name in ("review-and-merge.py", "changed-scope.py", "build-merge-message.py")}
    here = {f"{SCRIPTS}/{path.relative_to(HERE)}": path for path in ours}
    there = {path for path in files(main) if path.startswith(f"{SCRIPTS}/lib/")}
    return sorted(path for path in {*here, *there} if path not in here or path not in files(main) or here[path].read_bytes() != text(main, path))


def story_path(tree, story_id):
    """The file of a story, or None."""
    named = re.compile(rf"{merge_rules.BACKLOG}/stories/{story_id}-[a-z0-9-]+\.md")
    found = [path for path in files(tree) if named.fullmatch(path)]
    if len(found) > 1:
        raise Failed(f"there are {len(found)} stories {story_id}")
    return found[0] if found else None


def frozen_story(main, head, story_id):
    """The story as the first commit after its plan's APPROVE has it, or None."""
    subject = f"backlog({story_id}): story updated from approved plan"
    for line in lines("rev-list", "--reverse", "--topo-order", "--no-commit-header", "--format=%H %s", f"{main}..{head}"):
        commit, _, said = line.partition(" ")
        if said == subject and merge_rules.approved_plan(text(commit, f"{merge_rules.BACKLOG}/plans/{story_id}.md")):
            path = story_path(commit, story_id)
            return path and text(commit, path)
    return None


def commits_after(reviewed, head, main):
    """The commits after the reviewed one, or None when it is not on the head's way of first parents."""
    way = lines("rev-list", "--first-parent", "--parents", head)
    # Not by rev-parse, which would take a branch of that name too.
    found = [place for place, line in enumerate(way) if line.startswith(reviewed)]
    if len(found) != 1:
        return None
    commits = []
    for line in reversed(way[: found[0]]):
        commit, *parents = line.split()
        facts = {"changed": {}}
        if len(parents) == 1:
            facts["changed"] = changed_texts(parents[0], commit)
        elif len(parents) == 2 and is_ancestor(parents[1], main):
            merged = git("merge-tree", "--write-tree", "--no-messages", "--name-only", "-z", *parents, codes=(0, 1))
            tree, *conflicts = merged[0].decode(errors="surrogateescape").rstrip("\0").split("\0")
            if merged[1] and not conflicts:
                raise Failed(f"git could not merge the parents of {commit[:7]} and named no file")
            facts = {"of_main": True, "conflicts": tuple(conflicts), "changed": changed_texts(tree, commit)}
        commits.append(merge_rules.Commit(commit, len(parents), **facts))
    return commits


def script(name, args, given=None):
    """What one of the two scripts found: its lines, and whether it refused."""
    out, code = run([sys.executable, "-I", "-B", HERE / name, *args], given, codes=(0, 1))
    # Not by splitlines, for the same reason as above.
    found = [line for line in out.decode().split("\n") if line]
    if code and not found:
        raise Failed(f"{name} refused without a reason")
    return found, code


def scope(paths, stories, base, head, story_id, folder):
    """The lines of the scope check for each version of the story, and what only Stephen merges."""
    options = []
    for option, path in (("--readiness", merge_rules.READINESS), ("--manifest", MANIFEST)):
        versions = [text(base, path), text(head, path)]
        if path in paths and None not in versions:
            options.append(option)
            for when, version in zip(("before", "after"), versions):
                (folder / f"{when}{option}").write_bytes(version)
                options.append(folder / f"{when}{option}")
    listed = "".join(f"{path}\0" for path in paths).encode(errors="surrogateescape")
    found, owners = [], []
    for story in stories:
        (folder / "story").write_bytes(story)
        said, _ = script("changed-scope.py", ["--story", folder / "story", "--story-id", story_id, *options], listed)
        owners = [line for line in said if line.startswith("owner: ")]
        found.append([line for line in said if line not in owners])
    return found, owners


def message(pull, base, head, story_id, added, folder):
    """The squash message, or why there is none."""
    own = story_path(head, story_id)
    where = {"plan.md": f"{merge_rules.BACKLOG}/plans/{story_id}.md", "notes.md": f"{merge_rules.BACKLOG}/pr-notes/{story_id}.md"}
    facts = {"story.md": own and text(head, own)} | {name: text(head, path) for name, path in where.items()}
    if missing := [f"{name}: the head has none for {story_id}" for name, found in facts.items() if found is None]:
        return None, missing
    trailers = lines("rev-list", "--reverse", "--no-commit-header", "--format=%(trailers:only,unfold)", f"{base}..{head}")
    ours = [line for line in trailers if re.match(r"(?i:co-authored-by|claude-session):", line)]
    facts |= {
        "notes-before.md": text(base, where["notes.md"]) or b"",
        "title": pull["title"].encode(), "number": str(pull["number"]).encode(),
        "decisions-added": "".join(f"D-{name}\n" for name in added).encode(),
        "trailers": "".join(f"{line}\n" for line in ours).encode(errors="surrogateescape"),
    }
    (folder / "facts").mkdir()
    for name, found in facts.items():
        (folder / "facts" / name).write_bytes(found)
    refused, code = script("build-merge-message.py", ["--dir", folder / "facts", "--out", folder / "out"])
    if code:
        return None, refused
    return tuple((folder / "out" / name).read_text(encoding="utf-8") for name in ("subject.txt", "body.txt")), []


def last_review(notes):
    """The last code review in the notes, or None. Why they can't be read is said by the message's script."""
    try:
        found = verdicts.all_verdicts(verdicts.sections(front_matter.text_of(notes)), "Code review") if notes else []
    except (front_matter.Unreadable, verdicts.Unreadable):
        return None
    return found[-1] if found else None


def judge(number, folder):
    """The problems, what only Stephen merges, notes, and the message if there is one."""
    pull = github(f"pulls/{number}")
    main, head = github("git/ref/heads/main")["object"]["sha"], pull["head"]["sha"]
    if pull["number"] != number or not (OBJECT.fullmatch(main) and OBJECT.fullmatch(head)):
        raise Failed("GitHub's answer is not on this pull request")
    git(
        "fetch", "--quiet", "--no-tags", "--no-write-fetch-head", "--no-recurse-submodules", "--refmap=",
        "origin", "refs/heads/main", f"refs/pull/{number}/head",
    )
    for commit in (main, head):
        git("cat-file", "-e", f"{commit}^{{commit}}")
    notes = [f"{path} is not as it is on main" for path in own_differences(main)]
    problems = merge_rules.pull_problems(pull, REPOSITORY)
    problems += merge_rules.check_problems(github(f"commits/{head}/check-runs?check_name=check&per_page=100"))
    base = main
    if not is_ancestor(main, head):
        problems.append("main: the branch lacks its newest commit; merge main in, so that the check runs on both")
        base = lines("merge-base", main, head)[0]
    title = TITLE.fullmatch(pull["title"])
    if not title:
        return [*problems, "title: it is not <type>(<ID>): <title>"], [], notes, None

    story_id, paths = title[1], changed(base, head)
    if not paths:
        return [*problems, "scope: it changes nothing"], [], notes, None
    notes_path = f"{merge_rules.BACKLOG}/pr-notes/{story_id}.md"
    review = last_review(text(head, notes_path))
    on_main = story_path(main, story_id)
    frozen = frozen_story(main, head, story_id)
    stories = [story for story in (on_main and text(main, on_main), frozen) if story is not None]
    # An owner path is one whatever the story says.
    found, owners = scope(paths, stories or [b""], base, head, story_id, folder)
    problems += merge_rules.scope_problems(found if stories else [], merge_rules.accepted_files(review))
    notes += merge_rules.form_notes(text(head, notes_path))
    notes += merge_rules.scope_notes(found[0] if on_main else None, None if frozen is None else found[-1])

    if review is None or review.word != "APPROVE":
        problems.append("review: the notes hold no code review that ends in an APPROVE")
    else:
        after = commits_after(review.commit, head, main)
        problems += (
            [f"review: the APPROVE is for {review.commit}, which is not on the branch"] if after is None
            else merge_rules.after_review(after, notes_path)
        )
    added = [found[1] for path in paths if path not in files(base) and (found := DECISION.fullmatch(path))]
    built, refused = message(pull, base, head, story_id, added, folder)
    return problems + refused, owners, notes, built


def shown(line):
    """One line, with nothing in it that a terminal acts on."""
    return line if line.isprintable() else ascii(line)


def main():
    parser = argparse.ArgumentParser(description="Says whether a pull request may merge.")
    parser.add_argument("--dry-run", action="store_true", help="say it and write nothing")
    parser.add_argument("number", metavar="NUMBER")
    options = parser.parse_args()
    if not re.fullmatch(r"[1-9][0-9]{0,8}", options.number):
        parser.error("NUMBER is the number of a pull request")
    if not options.dry_run:
        parser.error("it can't merge yet, only --dry-run works (PLAT-0004)")
    try:
        with tempfile.TemporaryDirectory() as folder:
            problems, owners, notes, built = judge(int(options.number), Path(folder))
    except (Failed, OSError, subprocess.SubprocessError) as problem:
        problems, owners, notes, built = [f"not judged: {problem}"], [], [], None
    except (AttributeError, IndexError, KeyError, TypeError, ValueError, RecursionError) as problem:
        problems, owners, notes, built = [f"not judged: an answer has another form ({type(problem).__name__})"], [], [], None
    for line in [*(f"note: {line}" for line in notes), *problems, *owners]:
        print(shown(line))
    if built:
        print(*map(shown, f"--- The squash message\n{built[0]}\n{built[1]}---".split("\n")), sep="\n")
    if problems:
        print(f"REFUSED: {len(problems)} problem{'s' * (len(problems) > 1)}")
    elif owners:
        print("STEPHEN merges this one: it changes a path that is Stephen's. Nothing else stands in the way.")
    else:
        print("CLEAN: nothing stands in the way")
    return 1 if problems or owners else 0


if __name__ == "__main__":
    sys.exit(main())
