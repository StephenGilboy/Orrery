#!/usr/bin/env python3
"""Print Orrery's one-page scoreboard, from the repository and GitHub.

    python3 development/scripts/scoreboard.py
    python3 development/scripts/scoreboard.py --since 2026-12-23 --until 2027-01-15

Reads files in the working tree, and GitHub through the `gh` command. It changes
nothing. The dates (UTC, both included) limit the middle section to one period.
A number it could not read is printed as "not checked", never as zero.
"""
import argparse
import json
import re
import subprocess
import sys
from datetime import datetime, timezone
from pathlib import Path
from statistics import median

sys.path.append(str(Path(__file__).resolve().parent / "lib"))
import front_matter
from repo_paths import is_owner_path

ROOT = Path(__file__).resolve().parents[2]
REPO = ("StephenGilboy", "Orrery")
# Not hand-written code or tests, so not counted against the size budget in AGENTS.md.
UNCOUNTED = (
    "Cargo.lock",
    "development/backlog/plans/",
    "development/backlog/pr-notes/",
    "development/backlog/readiness.md",
)
BIG = 1000
NOT_CHECKED = "not checked"
STORY_ID = re.compile(r"\(([A-Z]{2,5}-\d{4})\)")
VERDICT = re.compile(r"^### Round (\d+)(?: \(PR (\d+)\))?: (APPROVE|CHANGES|ESCALATE)\b(?:.*?(\d{4}-\d\d-\d\d))?", re.M)

QUERY = """
query($owner: String!, $name: String!, $after: String) {
  repository(owner: $owner, name: $name) {
    pullRequests(first: 50, after: $after, states: [OPEN, MERGED]) {
      pageInfo { hasNextPage endCursor }
      nodes {
        number title state isDraft createdAt mergedAt
        additions deletions changedFiles
        files(first: 100) { nodes { path additions deletions } }
        timelineItems(last: 1, itemTypes: [READY_FOR_REVIEW_EVENT]) {
          nodes { ... on ReadyForReviewEvent { createdAt } }
        }
      }
    }
  }
}
"""


def when(text):
    return datetime.fromisoformat(text.replace("Z", "+00:00"))


def section(text, heading):
    """The text under a `## heading`, up to the next one, without HTML comments."""
    found = re.search(rf"^## {re.escape(heading)}[ \t]*$(.*?)(?=^## |\Z)", text, re.M | re.S)
    return re.sub(r"<!--.*?-->", "", found.group(1), flags=re.S).strip() if found else ""


def rounds(text, heading):
    """The verdicts under a review heading, as (round, verdict, day or an empty string)."""
    return [(int(n), verdict, day) for n, _, verdict, day in VERDICT.findall(section(text, heading))]


def table_rows(text):
    """The rows of the first Markdown table, without its header."""
    lines = [line for line in text.splitlines() if line.startswith("|")]
    return [[cell.strip() for cell in re.split(r"(?<!\\)\|", line.strip())[1:-1]] for line in lines[2:]]


def waits_on_stephen(pr, has_gate):
    """Whether an open pull request is Stephen's to merge ("Merging" in development/orchestrator.md)."""
    if pr["isDraft"]:
        return False
    listed = pr["files"]["nodes"]
    touches_owner_path = any(is_owner_path(f["path"]) for f in listed)
    cut_short = pr["changedFiles"] > len(listed)
    return not has_gate or not STORY_ID.search(pr["title"]) or touches_owner_path or cut_short


def size(pr):
    """Lines changed by hand. GitHub lists 100 files at most, so past that every line counts."""
    if pr["changedFiles"] > len(pr["files"]["nodes"]):
        return pr["additions"] + pr["deletions"]
    return sum(
        f["additions"] + f["deletions"]
        for f in pr["files"]["nodes"]
        if not f["path"].startswith(UNCOUNTED)
    )


def ready_at(pr):
    """When it was last marked ready for review, or opened if it never was a draft."""
    events = pr["timelineItems"]["nodes"]
    return when(events[-1]["createdAt"] if events else pr["createdAt"])


def middle(values):
    return f"{median(values):.2f}".rstrip("0").rstrip(".") if values else "none yet"


def share(part, whole):
    return f"{part} of {whole}" if whole else "none yet"


def gh(*args):
    """What `gh` answered, or None when it is missing, signed out or refused."""
    try:
        done = subprocess.run(["gh", *args], capture_output=True, text=True, timeout=60)
    except (OSError, subprocess.TimeoutExpired) as problem:
        print(f"gh: {problem}", file=sys.stderr)
        return None
    if done.returncode:
        print(f"gh: {done.stderr.strip()}", file=sys.stderr)
        return None
    return json.loads(done.stdout)


def pull_requests():
    found, after = [], None
    while True:
        args = ["api", "graphql", "-f", f"query={QUERY}", "-f", f"owner={REPO[0]}", "-f", f"name={REPO[1]}"]
        answer = gh(*args, *(["-f", f"after={after}"] if after else []))
        if answer is None:
            return None
        page = answer["data"]["repository"]["pullRequests"]
        found += page["nodes"]
        if not page["pageInfo"]["hasNextPage"]:
            return found
        after = page["pageInfo"]["endCursor"]


def check_runs():
    return gh("run", "list", "--repo", "/".join(REPO), "--limit", "1000", "--json", "conclusion,createdAt")


def read_files(root):
    """Everything the scoreboard takes from the working tree."""
    backlog, learning = root / "development/backlog", root / "development/learning"

    def texts(folder):
        return {
            p.stem: p.read_text(encoding="utf-8")
            for p in sorted(folder.glob("*.md"))
            if p.stem not in ("README", "TEMPLATE")
        }

    def fields(path):
        try:
            return front_matter.read(path.read_bytes())
        except front_matter.Unreadable as problem:
            sys.exit(f"FAILED: {path.relative_to(root)}: {problem}. Fix it and run this again.")

    asks = learning / "asks.md"
    rows = table_rows(asks.read_text(encoding="utf-8")) if asks.exists() else []
    if any(len(row) != 4 for row in rows):
        sys.exit("FAILED: a row in development/learning/asks.md does not have four cells. Fix it and run this again.")
    return {
        "has_gate": (root / "check.sh").exists(),
        "stories": {path.stem: fields(path) for path in sorted((backlog / "stories").glob("*.md"))},
        "plans": texts(backlog / "plans"),
        "notes": texts(backlog / "pr-notes"),
        "followups": texts(backlog / "followups"),
        "lessons": texts(learning / "lessons"),
        "asks": rows,
    }


def first_time(reviews):
    """'2 of 5': reviews approved in round 1, out of all reviews that have a verdict."""
    firsts = [verdict for number, verdict, _ in reviews if number == 1]
    return share(firsts.count("APPROVE"), len(firsts))


def board(files, prs, runs, now, since=None, until=None):
    """The scoreboard as Markdown. Reads nothing: everything it needs is handed in."""

    def in_window(text):
        day = text[:10]  # GitHub's times are UTC. A verdict with no day counts in no period.
        return (since is None or day >= since) and (until is None or day <= until)

    done = sum(story.get("status") == "done" for story in files["stories"].values())
    plan_reviews = [r for text in files["plans"].values() for r in rounds(text, "Plan review") if in_window(r[2])]
    code_reviews = [r for text in files["notes"].values() for r in rounds(text, "Code review") if in_window(r[2])]
    builders = sum(number == 1 for number, _, _ in plan_reviews)
    hindrances = [section(text, "What slowed me down").strip(" -.\n").lower() for text in files["notes"].values()]
    answered = [h for h in hindrances if h]
    slowed = [h for h in answered if h not in ("nothing", "none")]
    asked = [row for row in files["asks"] if in_window(row[0])]
    waiting_asks = [row for row in files["asks"] if not row[3]]

    merged = flying = waiting = None
    if prs is not None:
        merged = [p for p in prs if p["state"] == "MERGED" and in_window(p["mergedAt"])]
        opened = [p for p in prs if p["state"] == "OPEN"]
        flying = {m.group(1) for p in opened if (m := STORY_ID.search(p["title"]))}
        waiting = [p for p in opened if waits_on_stephen(p, files["has_gate"])]
    finished = None if runs is None else [
        r["conclusion"] for r in runs
        if r["conclusion"] in ("success", "failure", "timed_out") and in_window(r["createdAt"])
    ]

    failed = NOT_CHECKED if finished is None else share(sum(c != "success" for c in finished), len(finished))

    def github(value):
        return NOT_CHECKED if prs is None else value()

    window = f"{since or 'the start'} to {until or 'now'}"
    out = [
        "# Scoreboard",
        "",
        f"As of {now:%Y-%m-%d %H:%M} UTC. True only for that minute: "
        "run `development/scripts/scoreboard.py` again before you quote it.",
        "",
        "## Now",
        "",
        "| Stories | |",
        "| --- | --- |",
        f"| Merged | {done} of {len(files['stories'])} |",
        f"| In flight | {github(lambda: ', '.join(sorted(flying)) or 'none')} |",
        "",
        "Waiting on Stephen:",
        "",
    ]
    if prs is None:
        out.append(f"- Pull requests: {NOT_CHECKED}")
    else:
        out += [f"- #{p['number']} {p['title']}, ready since {ready_at(p):%Y-%m-%d}" for p in waiting]
    out += [f"- {row[1]} ({row[2]}), asked {row[0]}" for row in waiting_asks]
    if prs is not None and not waiting and not waiting_asks:
        out.append("- nothing")

    def over_big():
        return share(sum(size(p) > BIG for p in merged), len(merged))

    out += [
        "",
        f"## From {window}",
        "",
        "| Measure | Value |",
        "| --- | --- |",
        f"| Pull requests merged | {github(lambda: len(merged))} |",
        f"| Median hours from ready to merged | "
        f"{github(lambda: middle([(when(p['mergedAt']) - ready_at(p)).total_seconds() / 3600 for p in merged]))} |",
        f"| Median lines changed, without plans, notes and generated files | "
        f"{github(lambda: middle([size(p) for p in merged]))} |",
        f"| Over {BIG} lines | {github(over_big)} |",
        f"| CI runs that failed | {failed} |",
        f"| Plans approved in round 1 | {first_time(plan_reviews)} |",
        f"| Code approved in round 1 | {first_time(code_reviews)} |",
        f"| Story sessions, at least | {builders + len(plan_reviews) + len(code_reviews)} "
        f"({builders} building, {len(plan_reviews) + len(code_reviews)} reviewing) |",
        f"| Times Stephen was asked, besides pull requests | {len(asked)} |",
        "",
        "## Since the start",
        "",
        "| Measure | Value |",
        "| --- | --- |",
        f"| Stories where something slowed the builder down | {share(len(slowed), len(answered))} |",
        f"| Follow-ups filed | {len(files['followups'])} |",
        f"| Lessons written | {len(files['lessons'])} |",
        "",
    ]
    return "\n".join(out)


def main():
    parser = argparse.ArgumentParser(description="Print Orrery's one-page scoreboard.")
    day = lambda text: datetime.strptime(text, "%Y-%m-%d").date().isoformat()
    parser.add_argument("--since", type=day, metavar="YYYY-MM-DD")
    parser.add_argument("--until", type=day, metavar="YYYY-MM-DD")
    args = parser.parse_args()
    print(board(read_files(ROOT), pull_requests(), check_runs(), datetime.now(timezone.utc), args.since, args.until))


if __name__ == "__main__":
    main()
