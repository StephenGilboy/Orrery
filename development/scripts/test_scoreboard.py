"""Tests for scoreboard.py. No network: GitHub's answers are written here.

    python3 development/scripts/test_scoreboard.py
"""
import tempfile
import unittest
from datetime import datetime, timezone
from pathlib import Path
from unittest import mock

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
    empty = {"has_gate": True, "stories": {}, "plans": {}, "notes": {}, "followups": {}, "lessons": {}, "asks": []}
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

    def test_open_ready_pull_requests_that_are_his_to_merge_wait_on_stephen(self):
        owner = (("requirements/product.md", 1, 0),)
        text = scoreboard.board(
            files(asks=[["2027-01-01", "Approve the colours", "taste", ""], ["2027-01-01", "Old one", "task", "2027-01-02"]]),
            [
                pr(1, "docs: owner", "OPEN", owner),
                pr(2, "docs: draft", "OPEN", owner, draft=True),
                pr(3, "feat(CORE-0001): model", "OPEN"),
                pr(4, "docs: merged", files=owner),
                pr(5, "docs: not a story", "OPEN"),
                pr(6, "feat(PLAT-0002): lint", "OPEN", (("a.rs", 1, 0), ("check.sh", 1, 0))),
                pr(8, "feat(PLAT-0002): rules", "OPEN", (("development/gate/settings.py", 1, 0),)),
                pr(9, "feat(PLAT-0002): lists", "OPEN", (("clippy.toml", 1, 0),)),
                pr(10, "feat(PLAT-0002): Rust", "OPEN", (("rust-toolchain.toml", 1, 0),)),
                pr(11, "feat(CORE-0001): words", "OPEN", (("clippy.toml.md", 1, 0),)),
                {**pr(7, "feat(CORE-0002): big", "OPEN"), "changedFiles": 101},
            ],
            [],
            NOW,
        )
        waiting = text.split("Waiting on Stephen:")[1].split("## ")[0]
        for present in ("#1 docs: owner", "#5", "#6", "#7", "#8", "#9", "#10"):
            self.assertIn(present, waiting)
        self.assertIn("Approve the colours", waiting)
        for absent in ("#2", "#3", "#4", "#11", "Old one"):
            self.assertNotIn(absent, waiting)
        self.assertEqual(value(text, "In flight"), "CORE-0001, CORE-0002, PLAT-0002")
        self.assertEqual(value(text, "Times Stephen was asked"), "2")

    def test_before_the_gate_exists_every_ready_pull_request_waits_on_stephen(self):
        story = [pr(3, "feat(CORE-0001): model", "OPEN")]
        self.assertIn("- #3", scoreboard.board(files(has_gate=False), story, [], NOW))
        self.assertIn("- nothing", scoreboard.board(files(), story, [], NOW))

    def test_the_window_keeps_only_what_merged_inside_it(self):
        prs = [pr(1, merged="2026-12-31T23:59:00Z"), pr(2), pr(3, merged="2027-01-02T00:00:00Z")]
        plan = "## Plan review\n### Round 1: CHANGES (mid tier, 2026-12-31, commit a)\n### Round 2: APPROVE (mid tier, 2027-01-01, commit b)\n"
        asks = [["2026-12-31", "Before", "task", ""], ["2027-01-01", "Inside", "task", ""]]
        text = scoreboard.board(files(plans={"A": plan}, asks=asks), prs, [], NOW, "2027-01-01", "2027-01-01")
        self.assertEqual(value(text, "Pull requests merged"), "1")
        self.assertEqual(value(text, "Story sessions"), "1 (0 building, 1 reviewing)")
        self.assertEqual(value(text, "Times Stephen was asked"), "1")
        self.assertIn("Before", text)

    def test_over_a_thousand_lines_starts_at_a_thousand_and_one(self):
        prs = [pr(1, files=(("a.rs", 1000, 0),)), pr(2, files=(("a.rs", 1000, 1),))]
        self.assertEqual(value(scoreboard.board(files(), prs, [], NOW), "Over 1000"), "1 of 2")

    def test_cancelled_and_running_checks_are_neither_passed_nor_failed(self):
        runs = [{"conclusion": c, "createdAt": "2027-01-01T00:00:00Z"} for c in ("success", "failure", "timed_out", "cancelled", "")]
        self.assertEqual(value(scoreboard.board(files(), [], runs, NOW), "CI runs"), "2 of 3")

    def test_reviews_and_sessions_come_from_the_verdict_lines(self):
        plan = "## Plan review\n### Round 1: CHANGES (mid tier, 2027-01-01, commit a)\n### Round 2: APPROVE (mid tier)\n"
        notes = (
            "## What slowed me down\nNothing.\n\n## Code review\n"
            "<!-- ### Round 9: CHANGES -->\n### Round 1 (PR 1): APPROVE (mid tier)\n"
        )
        text = scoreboard.board(files(plans={"A": plan}, notes={"A": notes}), [], [], NOW)
        self.assertEqual(value(text, "Plans approved"), "0 of 1")
        self.assertEqual(value(text, "Code approved"), "1 of 1")
        self.assertEqual(value(text, "Story sessions"), "4 (1 building, 3 reviewing)")
        self.assertEqual(value(text, "Stories where"), "0 of 1")

    def test_a_note_that_names_a_hindrance_is_counted(self):
        notes = {"A": "## What slowed me down\nThe build took nine minutes.\n\n## Code review\n", "B": "## What slowed me down\n- None.\n", "C": "## Why\nno heading\n"}
        self.assertEqual(value(scoreboard.board(files(notes=notes), [], [], NOW), "Stories where"), "1 of 2")

    def test_the_repository_is_read_without_its_templates(self):
        with tempfile.TemporaryDirectory() as folder:
            root = Path(folder)
            for path, text in {
                "development/backlog/stories/CORE-0001-a.md": "---\ntitle: a\nstatus: done\n---\n",
                "development/backlog/stories/CORE-0002-b.md": "---\ntitle: b\n---\n\nA story that is done says:\nstatus: done\n",
                "development/backlog/stories/CORE-0003-c.md": "---\ntitle: c\n---\n",
                "development/backlog/plans/TEMPLATE.md": "x",
                "development/backlog/followups/FU-0001-x.md": "x",
                "development/learning/lessons/TEMPLATE.md": "x",
                "development/learning/lessons/one.md": "x",
                "development/learning/lessons/two.md": "x",
                "development/learning/asks.md": "| Asked | What | Kind | Answered |\n| --- | --- | --- | --- |\n| 2027-01-01 | a \\| b | task | |\n",
            }.items():
                (root / path).parent.mkdir(parents=True, exist_ok=True)
                (root / path).write_text(text, encoding="utf-8")
            found = scoreboard.read_files(root)
            self.assertFalse(found["has_gate"])
            self.assertEqual(found["plans"], {})
            self.assertEqual(found["asks"], [["2027-01-01", "a \\| b", "task", ""]])
            text = scoreboard.board(found, [], [], NOW)
            self.assertEqual(value(text, "Merged"), "1 of 3")
            self.assertEqual(value(text, "Follow-ups filed"), "1")
            self.assertEqual(value(text, "Lessons written"), "2")
            (root / "development/learning/asks.md").write_text("| A |\n| --- |\n| 2027-01-01 | short | task |\n", encoding="utf-8")
            with self.assertRaises(SystemExit):
                scoreboard.read_files(root)

    def test_a_story_that_cant_be_read_stops_it_and_is_named(self):
        with tempfile.TemporaryDirectory() as folder:
            path = Path(folder, "development/backlog/stories/CORE-0001-a.md")
            path.parent.mkdir(parents=True)
            path.write_text("title: a\nstatus: done\n", encoding="utf-8")
            with self.assertRaises(SystemExit) as stopped:
                scoreboard.read_files(Path(folder))
            self.assertIn("CORE-0001-a.md: line 1", str(stopped.exception))

    def test_every_page_is_fetched_and_a_refusal_is_not_an_empty_answer(self):
        def page(number, more):
            return {"data": {"repository": {"pullRequests": {"pageInfo": {"hasNextPage": more, "endCursor": "c"}, "nodes": [pr(number)]}}}}

        with mock.patch.object(scoreboard, "gh", side_effect=[page(1, True), page(2, False)]) as asked:
            self.assertEqual([p["number"] for p in scoreboard.pull_requests()], [1, 2])
            self.assertIn("after=c", asked.call_args_list[1].args)
        with mock.patch.object(scoreboard, "gh", side_effect=[page(1, True), None]):
            self.assertIsNone(scoreboard.pull_requests())
        with mock.patch.object(scoreboard.subprocess, "run", return_value=mock.Mock(returncode=1, stdout="[]", stderr="no")):
            with mock.patch("sys.stderr"):
                self.assertIsNone(scoreboard.gh("run", "list"))


if __name__ == "__main__":
    unittest.main()
