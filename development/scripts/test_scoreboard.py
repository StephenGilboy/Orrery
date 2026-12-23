"""Tests for scoreboard.py. No network: GitHub's answers are written here.

    python3 development/scripts/test_scoreboard.py
"""
import unittest
from datetime import datetime, timezone

import scoreboard

NOW = datetime(2027, 1, 2, 12, 0, tzinfo=timezone.utc)


def pr(number, title="docs: x", state="MERGED", files=(("a.rs", 10, 5),), draft=False, ready=None, merged="2027-01-01T12:00:00Z"):
    return {
        "number": number,
        "title": title,
        "state": state,
        "isDraft": draft,
        "createdAt": "2027-01-01T00:00:00Z",
        "mergedAt": merged if state == "MERGED" else None,
        "additions": sum(f[1] for f in files),
        "deletions": sum(f[2] for f in files),
        "changedFiles": len(files),
        "files": {"nodes": [{"path": p, "additions": a, "deletions": d} for p, a, d in files]},
        "timelineItems": {"nodes": [{"createdAt": ready}] if ready else []},
    }


def files(**given):
    empty = {"stories": {}, "plans": {}, "notes": {}, "followups": {}, "lessons": {}, "asks": []}
    return {**empty, **given}


def value(text, label):
    """The value beside a label in the scoreboard's tables."""
    return next(line.split("|")[2].strip() for line in text.splitlines() if line.startswith(f"| {label}"))


class Scoreboard(unittest.TestCase):
    def test_what_github_did_not_answer_is_not_checked_and_never_zero(self):
        text = scoreboard.board(files(), None, None, NOW)
        for label in ("In flight", "Pull requests merged", "Median hours", "Over 1000", "CI runs"):
            self.assertEqual(value(text, label), "not checked")
        self.assertIn("- Pull requests: not checked", text)

    def test_waiting_time_starts_when_the_draft_is_marked_ready(self):
        text = scoreboard.board(files(), [pr(1, ready="2027-01-01T09:00:00Z")], [], NOW)
        self.assertEqual(value(text, "Median hours"), "3")

    def test_plans_notes_and_lockfiles_do_not_count_as_size(self):
        changed = [("a.rs", 10, 5), ("Cargo.lock", 900, 900), ("development/backlog/plans/X.md", 80, 0)]
        self.assertEqual(scoreboard.size(pr(1, files=changed)), 15)

    def test_a_file_list_github_cut_short_falls_back_to_the_total(self):
        cut = {**pr(1), "changedFiles": 101, "additions": 5000, "deletions": 1}
        self.assertEqual(scoreboard.size(cut), 5001)

    def test_only_an_open_ready_pull_request_on_an_owner_path_waits_on_stephen(self):
        owner = (("requirements/product.md", 1, 0),)
        text = scoreboard.board(
            files(asks=[["2027-01-01", "Approve the colours", "taste", ""], ["2027-01-01", "Old one", "task", "2027-01-02"]]),
            [
                pr(1, "docs: owner", "OPEN", owner),
                pr(2, "docs: draft", "OPEN", owner, draft=True),
                pr(3, "feat(CORE-0001): model", "OPEN"),
                pr(4, "docs: merged", files=owner),
            ],
            [],
            NOW,
        )
        waiting = text.split("Waiting on Stephen:")[1].split("## ")[0]
        self.assertIn("#1 docs: owner", waiting)
        self.assertIn("Approve the colours", waiting)
        for absent in ("#2", "#3", "#4", "Old one"):
            self.assertNotIn(absent, waiting)
        self.assertEqual(value(text, "In flight"), "CORE-0001")
        self.assertEqual(value(text, "Times Stephen was asked"), "2, 1 still open")

    def test_the_window_keeps_only_what_merged_inside_it(self):
        prs = [pr(1, merged="2026-12-31T23:59:00Z"), pr(2), pr(3, merged="2027-01-02T00:00:00Z")]
        text = scoreboard.board(files(), prs, [], NOW, "2027-01-01", "2027-01-01")
        self.assertEqual(value(text, "Pull requests merged"), "1")

    def test_cancelled_and_running_checks_are_neither_passed_nor_failed(self):
        runs = [{"conclusion": c, "createdAt": "2027-01-01T00:00:00Z"} for c in ("success", "failure", "cancelled", "")]
        self.assertEqual(value(scoreboard.board(files(), [], runs, NOW), "CI runs"), "1 of 2")

    def test_reviews_and_sessions_come_from_the_verdict_lines(self):
        plan = "## Plan review\n### Round 1: CHANGES (mid tier, 2027-01-01, commit a)\n### Round 2: APPROVE (mid tier)\n"
        notes = (
            "## What slowed me down\nNothing.\n\n## Code review\n"
            "<!-- ### Round 9: CHANGES -->\n### Round 1 (PR 1): APPROVE (mid tier)\n"
        )
        text = scoreboard.board(files(plans={"A": plan}, notes={"A": notes}), [], [], NOW)
        self.assertEqual(value(text, "Plans approved"), "0 of 1")
        self.assertEqual(value(text, "Code approved"), "1 of 1")
        self.assertEqual(value(text, "Agent sessions"), "4 (1 building, 3 reviewing)")
        self.assertEqual(value(text, "Stories where"), "0 of 1")

    def test_a_note_that_names_a_hindrance_is_counted(self):
        notes = {"A": "## What slowed me down\nThe build took nine minutes.\n\n## Code review\n", "B": "## What slowed me down\nnothing\n"}
        self.assertEqual(value(scoreboard.board(files(notes=notes), [], [], NOW), "Stories where"), "1 of 2")


if __name__ == "__main__":
    unittest.main()
