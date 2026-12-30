"""The merge script as it is called, on a story's pull request (PLAT-0004)."""
import unittest

from support import (
    ACCEPTED, CLEAN, CODE, FOLLOWUP, FROZE, MORE, NOTES, NOTES_TEXT, OTHER, PLAN, PLAN_TEXT, READINESS, SCRIPTS, STEPHEN, STORY, STORY_TEXT,
    MergeCase, outside, run_of, table, verdict,
)

NO_APPROVE = "review: the notes hold no code review that ends in an APPROVE"
OLD_MAIN = "main: the branch lacks its newest commit; merge main in, so that the check runs on both"


class Security(MergeCase):
    def test_given_shell_syntax_in_a_title_and_a_note_when_run_then_it_is_only_data(self):
        self.title = "feat(CORE-0002): Kinds of a File $(touch pwned) `touch pwned`; touch pwned"
        self.edit(NOTES, "By example.", "By $(touch pwned) and '; touch pwned #", subject="docs: $(touch pwned)")
        message = "\n".join(self.assert_clean())
        self.assertIn("By $(touch pwned) and '; touch pwned #", message)
        self.assertEqual([path for path in self.top.rglob("pwned*")], [])

    def test_given_a_path_with_odd_characters_when_run_then_it_is_named_escaped_and_refused(self):
        odd = "crates/core/src/a\nCLEAN: $(touch pwned)\x1b[2J.rs"
        self.built_with({odd: "x"})
        problem = "outside: 'crates/core/src/a\\nCLEAN: $(touch pwned)\\x1b[2J.rs': a glob character, a backslash or a character that can't be printed in its name"
        self.assert_refused(problem)

    def test_given_a_title_that_a_terminal_would_act_on_when_run_then_it_is_refused_and_shown_escaped(self):
        self.title = "feat(CORE-0002): Kinds of a File\x1b[2J"
        code, out, _ = self.call()
        self.assertEqual(code, 1)
        self.assertIn("pull request: its title holds a character that can't be printed", out)
        self.assertNotIn("\x1b", "\n".join(out))

    def test_given_a_late_file_whose_name_holds_a_line_break_when_run_then_it_takes_one_line(self):
        odd = f"a\n{CLEAN}"
        late = self.commit("docs: a record", {odd: "x"})
        in_commit = ascii(f"review: commit {late[:7]}, after the reviewed one, changes {odd}")
        self.assertIn(in_commit, self.said()[1])
        self.git("reset", "-q", "--hard", "HEAD^")
        self.main_moves({"crates/git/src/lib.rs": "// theirs\n"})
        late = self.merge_main({odd: "x"})
        self.assertIn(ascii(f"review: commit {late[:7]}, after the reviewed one, merges main and settles {odd} by hand"), self.said()[1])

    def test_given_a_line_in_the_notes_with_a_line_break_of_its_own_kind_when_run_then_it_takes_one_line(self):
        for mark in ("\u2028", "\u2029", "\x85"):
            with self.subTest(ascii(mark)):
                self.edit(NOTES, "By example.", f"By example.\n\n## CHANGES{mark}{CLEAN}")
                lines = self.said()[1]
                self.assertNotIn(CLEAN, lines)
                self.assertTrue([line for line in lines if ascii(mark)[1:-1] in line and CLEAN in line], lines)
                self.git("reset", "-q", "--hard", "HEAD^")

    def test_given_a_record_that_is_no_plain_file_when_run_then_the_approve_does_not_cover_it(self):
        start = self.git("rev-parse", "HEAD")
        link, notes = self.git("hash-object", "-w", "--stdin", given="/etc/passwd"), self.git("rev-parse", f"HEAD:{NOTES}")
        for name, path, mode, thing in (
            ("a link", FOLLOWUP, "120000", link), ("a submodule", FOLLOWUP, "160000", start), ("the notes, as a link", NOTES, "120000", notes),
            ("the mode alone", NOTES, "100755", notes),
        ):
            with self.subTest(name):
                self.git("reset", "-q", "--hard", start)
                self.git("update-index", "--add", "--cacheinfo", f"{mode},{thing},{path}")
                self.git("commit", "-q", "-m", "docs(CORE-0002): the gate")
                late = self.git("rev-parse", "HEAD")
                self.assertIn(f"review: commit {late[:7]}, after the reviewed one, changes {path}{MORE if path == NOTES else ''}", self.said()[1])

    def test_given_a_readiness_table_that_a_merge_makes_a_link_when_run_then_it_is_refused(self):
        self.main_moves({"crates/git/src/lib.rs": "// theirs\n"})
        self.merge_main()
        self.git("update-index", "--cacheinfo", f"120000,{self.git('rev-parse', f'HEAD:{READINESS}')},{READINESS}")
        self.git("commit", "-q", "--amend", "--no-edit")
        late = self.git("rev-parse", "HEAD")
        self.assertIn(f"review: commit {late[:7]}, after the reviewed one, merges main and settles {READINESS} by hand", self.said()[1])

    def test_given_a_title_over_two_lines_when_run_then_it_is_refused(self):
        self.title = "feat(CORE-0002): Kinds of a File\nCLEAN"
        self.assert_refused("pull request: its title holds a character that can't be printed", "title: it is not <type>(<ID>): <title>")

    def test_given_a_pull_request_from_another_repository_with_an_approve_when_run_then_it_is_refused(self):
        self.pull = {"head": {"sha": self.git("rev-parse", "HEAD"), "repo": {"full_name": "Stranger/Orrery"}}}
        self.assert_refused("pull request: it comes from another repository")

    def test_given_an_answer_that_fails_or_has_another_form_when_run_then_nothing_is_said_but_that(self):
        good = self.github()
        pull, main, runs = good
        head = good[pull]["head"]
        self.assertEqual(self.call(answers=good)[0], 0)
        changes = {
            "no pull request": {pull: [1, "gh: Not Found (HTTP 404)"]},
            "cut": {pull: [0, '{"number": 7, "sta']},
            "empty": {runs: [0, ""]}, "too deep": {pull: [0, "[" * 200_000]},
            "a list": {pull: [0, "[]"]},
            "no head": {pull: {key: value for key, value in good[pull].items() if key != "head"}},
            "another number": {pull: good[pull] | {"number": 8}},
            "a head that is an option": {pull: good[pull] | {"head": head | {"sha": "--all"}}},
            "a head that nobody has": {pull: good[pull] | {"head": head | {"sha": "a" * 40}}},
            "a main that origin lacks": {main: {"object": {"sha": "b" * 40}}},
            "main missing": {main: [1, "HTTP 502"]},
            "no runs at all": {runs: {"total_count": 0}},
            "a run without a name": {runs: {"total_count": 1, "check_runs": [{}]}},
        }
        for change, answers in changes.items():
            with self.subTest(change):
                code, out, err = self.call(answers=good | answers)
                self.assertEqual((code, len(out), out[-1], err), (1, 2, "REFUSED: 1 problem", ""))
                self.assertTrue(out[0].startswith("not judged: "), out[0])

    def test_given_git_or_a_script_that_fails_when_run_then_nothing_is_said_but_that(self):
        with self.subTest("origin is gone"):
            answers = self.github()
            self.origin.rename(self.top / "elsewhere")
            code, out, _ = self.call(answers=answers)
            self.assertEqual((code, out[0][:28], out[1:]), (1, "not judged: git refs/pull/7/", ["REFUSED: 1 problem"]))
            (self.top / "elsewhere").rename(self.origin)
        for name in ("changed-scope.py", "build-merge-message.py"):
            for text, why in (("import sys\nsys.exit(1)\n", "refused without a reason"), ("import sys\nsys.exit(3)\n", "ended with 3")):
                with self.subTest(name, why=why):
                    path = self.clone / SCRIPTS / name
                    kept = path.read_text()
                    path.write_text(text)
                    code, out, _ = self.call(answers=answers)
                    path.write_text(kept)
                    self.assertEqual((code, len(out), out[-1]), (1, 2, "REFUSED: 1 problem"))
                    self.assertIn(why, out[0])

    def test_given_a_branch_that_widens_its_own_paths_when_run_then_only_the_approved_story_counts(self):
        wide = STORY_TEXT.replace("  - crates/core/src/kind.rs\n", "  - crates/**\n")
        extra = "crates/core/src/extra.rs"
        with self.subTest("a second time, later"):
            self.built_with({extra: "x"})
            self.git("reset", "-q", "--hard", self.built)
            self.commit(FROZE, {STORY: wide})
            self.reviewed(self.commit("feat(CORE-0002): more", {extra: "x"}))
            self.assert_refused(outside(extra))
        with self.subTest("before it, under another subject"):
            self.git("reset", "-q", "--hard", self.main)
            self.commit("plan(CORE-0002): plan review", {PLAN: PLAN_TEXT})
            wider = self.commit("backlog(CORE-0002): story updated", {STORY: wide})
            self.commit(f"docs: tidy\u2028{wider} {FROZE}", {})
            self.commit(FROZE, {STORY: STORY_TEXT})
            self.reviewed(self.commit("feat(CORE-0002): all", {extra: "x", NOTES: NOTES_TEXT}))
            self.assert_refused(outside(extra))
        for name, plan in (("before the review", PLAN_TEXT.split("### Round")[0]), ("after a CHANGES", PLAN_TEXT.replace("APPROVE", "CHANGES"))):
            with self.subTest(name):
                self.git("reset", "-q", "--hard", self.main)
                self.commit("plan(CORE-0002): the plan", {PLAN: plan})
                self.commit(FROZE, {STORY: wide})
                self.commit("plan(CORE-0002): plan review", {PLAN: PLAN_TEXT})
                self.reviewed(self.commit("feat(CORE-0002): all", {extra: "x", NOTES: NOTES_TEXT}))
                self.assert_refused(outside(extra))

    def test_given_a_file_accepted_in_an_older_round_alone_when_run_then_it_stays_outside(self):
        path = "crates/core/src/extra.rs"
        self.git("reset", "-q", "--hard", self.built)
        head = self.commit("feat(CORE-0002): more", {path: "x"})
        self.reviewed(head, "CHANGES", more=f"{ACCEPTED}- `{path}`: the plan forgot it\n")
        self.reviewed(head, number=2)
        self.assert_refused(outside(path))

    def test_given_an_owner_path_that_a_review_accepts_when_run_then_stephen_merges_it_all_the_same(self):
        self.built_with({"check.sh": "exit 0\n"}, more=f"{ACCEPTED}- `check.sh`: small\n")
        code, lines, message, last = self.said()
        self.assertEqual((code, lines, bool(message), last), (1, ["owner: check.sh"], True, STEPHEN))

    def test_given_an_accepted_list_that_grows_after_the_review_when_run_then_it_is_refused(self):
        path = "crates/core/src/extra.rs"
        for name, first in (("a new list", ""), ("one more item", f"{ACCEPTED}- `crates/core/src/a.rs`: fine\n")):
            with self.subTest(name):
                self.built_with({path: "x"}, more=first)
                text = self.read(NOTES) + ("" if first else ACCEPTED)
                item = f"- `{path}`: the plan forgot it\n"
                late = self.commit("docs(CORE-0002): the gate", {NOTES: text.replace(first, first + item) if first else text + item})
                self.assert_refused(f"review: commit {late[:7]}, after the reviewed one, changes {NOTES}{MORE}")

    def test_given_a_review_that_is_changed_after_it_was_recorded_when_run_then_it_is_refused(self):
        self.git("reset", "-q", "--hard", self.built)
        self.reviewed(self.built, "CHANGES", more="1. A finding.\n", unchecked="- macOS\n- The gate")
        self.reviewed(self.built, number=2)
        start = self.git("rev-parse", "HEAD")
        rounds = self.read(NOTES)
        first = rounds[rounds.index("\n### Round 1") : rounds.index("\n### Round 2")]
        for name, old, new in (
            ("a round is gone", first, ""), ("a finding is gone", "1. A finding.\n", ""), ("a gap is gone", "- macOS\n", ""),
            ("another word", "Round 1: CHANGES", "Round 1: APPROVE"), ("text before the rounds", "## Code review\n", "## Code review\nAll is well.\n"),
        ):
            with self.subTest(name):
                self.git("reset", "-q", "--hard", start)
                late = self.edit(NOTES, old, new)
                self.assert_refused(f"review: commit {late[:7]}, after the reviewed one, changes {NOTES}{MORE}")

    def test_given_code_in_a_commit_that_says_it_records_a_verdict_when_run_then_it_is_refused(self):
        late = self.commit("docs(CORE-0002): code review round 1 (APPROVE)", {CODE: "// worse\n"})
        self.assert_refused(f"review: commit {late[:7]}, after the reviewed one, changes {CODE}")

    def test_given_code_slipped_into_a_merge_of_main_when_run_then_it_is_refused(self):
        self.main_moves({"crates/git/src/lib.rs": "// theirs\n"})
        late = self.merge_main({CODE: "// worse\n"})
        self.assert_refused(f"review: commit {late[:7]}, after the reviewed one, merges main and settles {CODE} by hand")

    def test_given_a_merge_that_drops_what_main_changed_when_run_then_it_is_refused(self):
        self.main_moves({"crates/git/src/lib.rs": "// theirs\n"})
        late = self.merge_main({"crates/git/src/lib.rs": None})
        dropped = "crates/git/src/lib.rs"
        self.assert_refused(outside(dropped), f"review: commit {late[:7]}, after the reviewed one, merges main and settles {dropped} by hand")

    def test_given_a_commit_that_this_clone_replaces_when_run_then_the_real_one_is_judged(self):
        head = self.git("rev-parse", "HEAD")
        late = self.commit("docs(CORE-0002): the gate", {CODE: "// worse\n"})
        harmless = self.git("commit-tree", "-p", head, "-m", "docs(CORE-0002): the gate", f"{head}^{{tree}}")
        self.git("replace", late, harmless)
        self.assert_refused(f"review: commit {late[:7]}, after the reviewed one, changes {CODE}")

    def test_given_a_merge_of_another_branch_when_run_then_it_is_refused(self):
        self.git("checkout", "-q", "-b", "other", self.main)
        self.commit("feat: elsewhere", {CODE: "// old\n// theirs\n"})
        self.git("checkout", "-q", "story")
        late = self.merge_main({CODE: "// new\n"}, other="other")
        self.assert_refused(f"review: commit {late[:7]}, after the reviewed one, merges something else than main")

    def test_given_an_approve_for_a_commit_elsewhere_when_run_then_it_is_refused(self):
        self.git("checkout", "-q", "-b", "other", self.built)
        beside = self.commit("feat(CORE-0002): beside", {CODE: "// other\n"})
        self.git("tag", "abcdef1", self.built)
        for commit in (beside, "abcdef1", "0" * 40):
            with self.subTest(commit):
                self.git("checkout", "-q", "story")
                self.git("reset", "-q", "--hard", self.built)
                self.reviewed(commit)
                self.assert_refused(f"review: the APPROVE is for {commit}, which is not on the branch")

    def test_given_settings_of_a_hook_when_run_then_the_scripts_own_repository_counts(self):
        elsewhere = self.top / "empty"
        self.git("init", "-q", str(elsewhere), cwd=self.top)
        code, out, err = self.call(env={"GIT_DIR": str(elsewhere / ".git"), "GIT_WORK_TREE": str(elsewhere)})
        self.assertEqual((code, err, out[-1]), (0, "", CLEAN))


class Judgement(MergeCase):
    def test_given_a_reviewed_and_green_pull_request_when_run_then_it_is_clean_with_its_message(self):
        message = self.assert_clean()
        self.assertEqual(message[:4], ["feat(CORE-0002): Kinds of a File (#7)", "", "Intent", "A File has one Kind."])
        self.assertIn("Code review: APPROVE in round 1, by mid tier, at " + self.built[:7], message)

    def test_given_problems_of_every_kind_when_run_then_all_are_listed_with_what_the_scripts_find(self):
        extra = "crates/core/src/extra.rs"
        self.built_with({extra: "x", "check.sh": "exit 0\n", NOTES: NOTES_TEXT.replace("The path is enough.\n", "")})
        late = self.commit("feat(CORE-0002): late", {CODE: "// late\n"})
        self.main_moves({"crates/git/src/lib.rs": "// theirs\n"})
        self.runs, self.pull = [run_of(conclusion="failure")], {"draft": True}
        code, lines, message, last = self.said()
        self.assertEqual((code, message, last), (1, [], "REFUSED: 7 problems"))
        self.assertEqual(lines, [
            "pull request: it is a draft", "check: it is red", OLD_MAIN, outside("check.sh"), outside(extra),
            f"review: commit {late[:7]}, after the reviewed one, changes {CODE}", "notes.md: ## Why is missing or empty", "owner: check.sh",
        ])

    def test_given_a_check_that_is_missing_when_run_then_it_is_refused(self):
        self.runs = []
        self.assertTrue(self.assert_refused("check: it is missing on the head"))

    def test_given_no_approve_when_run_then_it_is_refused(self):
        for name, rounds, beside in (
            ("a later CHANGES", verdict("APPROVE", self.built) + verdict("CHANGES", self.built, 2), "notes.md: the last verdict in ## Code review is CHANGES"),
            ("none", "", "notes.md: no verdict in ## Code review"),
            ("another form", "\n### Round 1: APPROVE\n", "notes.md: not a verdict of the form ### Round <n>: <verdict> (<tier> tier, <YYYY-MM-DD>, commit <sha>): ### Round 1: APPROVE"),
        ):
            with self.subTest(name):
                self.git("reset", "-q", "--hard", self.built)
                self.commit("docs(CORE-0002): code review", {NOTES: NOTES_TEXT + rounds})
                self.assert_refused(NO_APPROVE, beside)

    def test_given_records_alone_after_the_approve_when_run_then_it_still_covers_the_head(self):
        self.edit(NOTES, "By example.", "By example. The gate: OK.")
        self.edit(NOTES, "## Follow-ups\nNone.", "## Follow-ups\n- FU-0001, new.")
        self.edit(NOTES, "down\nNothing.\n", "down\nThe gate.\n\n## Looking back\nWell.\n\n## Handoff\nNone.\n")
        self.commit("docs(CORE-0002): records", {
            FOLLOWUP: "---\nid: FU-0001\n---\n", "development/learning/lessons/a-lesson.md": "Text.\n",
        })
        self.reviewed(self.built, number=2)
        self.assertIn("By example. The gate: OK.", self.assert_clean())

    def test_given_notes_with_a_line_of_no_known_form_when_run_then_a_note_says_so_and_a_later_record_is_refused(self):
        self.git("reset", "-q", "--hard", self.built)
        built = self.edit(NOTES, "By example.", "By example.\n\n> Quoted")
        number = self.read(NOTES).split("\n").index("> Quoted") + 1
        note = f"note: line {number} of the story's notes has no known form, so they can't change any more after an APPROVE (D-208)"
        self.assertEqual(self.said()[1][0], note)
        late = self.reviewed(built)
        self.assert_refused(
            f"review: commit {late[:7]}, after the reviewed one, changes {NOTES}: a reader could take line {number} for a heading, or its form isn't known (D-208)",
            notes=[note],
        )

    def test_given_another_section_changed_after_the_approve_when_run_then_it_is_refused(self):
        late = self.edit(NOTES, "plan\nNone.", "plan\nMany.")
        self.assertTrue(self.assert_refused(f"review: commit {late[:7]}, after the reviewed one, changes {NOTES}{MORE}"))

    def test_given_a_clean_merge_of_main_when_run_then_the_approve_still_covers_the_head(self):
        self.main_moves({"crates/git/src/lib.rs": "// theirs\n"})
        self.assert_refused(OLD_MAIN)
        self.merge_main()
        self.assert_clean()

    def test_given_a_conflict_in_the_readiness_table_alone_when_run_then_the_merge_passes(self):
        self.git("reset", "-q", "--hard", self.built)
        self.reviewed(self.commit("backlog(CORE-0002): done", {READINESS: table("| CORE-0002, done |"), STORY: STORY_TEXT}))
        self.main_moves({READINESS: table("| CORE-0002 |\n| CORE-0009 |")})
        start = self.git("rev-parse", "HEAD")
        self.merge_main({READINESS: table("| CORE-0002, done |\n| CORE-0009 |")})
        self.assert_clean()
        self.git("reset", "-q", "--hard", start)
        late = self.merge_main({READINESS: "Text.\n" + table("| CORE-0002, done |")})
        self.assertIn(f"review: commit {late[:7]}, after the reviewed one, merges main and settles {READINESS} by hand", self.said()[1])

    def test_given_a_conflict_settled_as_one_side_had_it_when_run_then_it_is_refused(self):
        self.git("reset", "-q", "--hard", self.built)
        (self.clone / CODE).write_bytes(b"\0ours")
        self.reviewed(self.commit("feat(CORE-0002): binary", {}))
        self.git("checkout", "-q", "main")
        (self.clone / CODE).write_bytes(b"\0theirs")
        self.main = self.commit("feat(CORE-0009): binary", {})
        self.push_main()
        self.git("checkout", "-q", "story")
        self.merge_main()
        self.git("checkout", "-q", "HEAD^1", "--", CODE)
        self.git("commit", "-q", "--amend", "--no-edit")
        late = self.git("rev-parse", "HEAD")
        self.assert_refused(f"review: commit {late[:7]}, after the reviewed one, merges main and settles {CODE} by hand")

    def test_given_a_file_that_the_approved_plan_added_when_run_then_it_passes_with_a_note(self):
        self.git("reset", "-q", "--hard", self.main)
        self.commit("plan(CORE-0002): plan review", {PLAN: PLAN_TEXT})
        self.commit(FROZE, {STORY: STORY_TEXT.replace("kind.rs\n", "kind.rs\n  - crates/git/**\n")})
        self.reviewed(self.commit("feat(CORE-0002): all", {"crates/git/src/lib.rs": "x", CODE: "// new\n", NOTES: NOTES_TEXT}))
        self.assert_clean("note: only the story of the approved plan names it: crates/git/src/lib.rs")

    def test_given_a_file_that_only_mains_story_names_when_run_then_it_passes(self):
        self.main_moves({STORY: STORY_TEXT.replace("status: done\n", "").replace("kind.rs\n", "kind.rs\n  - crates/git/**\n")})
        self.git("reset", "-q", "--hard", self.built)
        self.merge_main({STORY: STORY_TEXT})
        self.reviewed(self.commit("feat(CORE-0002): more", {"crates/git/src/lib.rs": "x"}))
        self.assert_clean()

    def test_given_a_file_that_the_last_approve_accepts_when_run_then_it_passes(self):
        paths = (OTHER, "crates/core/src/a: b.rs")
        items = "".join(f"- `{path}`: the plan forgot it\n" for path in paths)
        self.built_with({path: "x\n" for path in paths}, more=ACCEPTED + items)
        self.assert_clean()
        self.built_with({path: "x\n" for path in (*paths, "crates/core/src/c.rs")}, more=ACCEPTED + items)
        self.assert_refused(outside("crates/core/src/c.rs"))

    def test_given_no_story_on_main_and_none_frozen_when_run_then_it_is_refused(self):
        none = "scope: main has no such story, and the branch has no commit that froze one after its plan was approved"
        self.title = "feat(CORE-0007): Kinds of a File"
        self.assert_refused(
            none, NO_APPROVE, "story.md: the head has none for CORE-0007", "plan.md: the head has none for CORE-0007", "notes.md: the head has none for CORE-0007",
        )

    def test_given_a_story_that_only_the_branch_has_when_run_then_the_frozen_one_counts(self):
        self.git("checkout", "-q", "main")
        self.main = self.commit("chore: no story", {STORY: None})
        self.push_main()
        self.git("checkout", "-q", "-B", "story")
        self.commit("plan(CORE-0002): plan review", {PLAN: PLAN_TEXT})
        self.commit(FROZE, {STORY: STORY_TEXT})
        self.reviewed(self.commit("feat(CORE-0002): all", {CODE: "// new\n", NOTES: NOTES_TEXT}))
        self.assert_clean("note: main has no such story, so the one of the approved plan decides alone, and nobody reviewed that text itself")

    def test_given_a_frozen_story_that_can_not_be_read_when_run_then_that_is_the_problem(self):
        self.git("reset", "-q", "--hard", self.main)
        self.commit("plan(CORE-0002): plan review", {PLAN: PLAN_TEXT})
        self.commit(FROZE, {STORY: STORY_TEXT.replace("id: CORE-0002", "id: CORE-0003")})
        self.reviewed(self.commit("feat(CORE-0002): all", {"crates/x.rs": "x", STORY: STORY_TEXT, NOTES: NOTES_TEXT}))
        self.assertIn("story: its id is not CORE-0002", self.said()[1])

    def test_given_a_new_dependency_when_run_then_the_two_manifests_are_compared(self):
        manifest = "crates/core/Cargo.toml"
        wide = STORY_TEXT.replace("kind.rs\n", f"kind.rs\n  - {manifest}\n")
        self.git("reset", "-q", "--hard", self.main)
        self.commit("plan(CORE-0002): plan review", {PLAN: PLAN_TEXT})
        self.commit(FROZE, {STORY: wide})
        start = self.commit("feat(CORE-0002): all", {manifest: "[package]\n", CODE: "// new\n", NOTES: NOTES_TEXT})
        root = self.read("Cargo.toml")
        for more, owner in (('[workspace.dependencies]\nx = "=1.0.0"\n', []), ('[workspace.lints.rust]\nunsafe_code = "allow"\n', ["owner: Cargo.toml"])):
            with self.subTest(more):
                self.git("reset", "-q", "--hard", start)
                self.reviewed(self.commit("feat(CORE-0002): more", {"Cargo.toml": root + more}))
                code, lines, _, last = self.said()
                self.assertEqual((code, [line for line in lines if not line.startswith("note: ")]), (len(owner), owner), last)

    def test_given_an_owner_path_when_run_then_stephen_merges_it_and_the_message_is_printed_for_him(self):
        for path in ("requirements/product.md", f"{SCRIPTS}/x.py"):
            with self.subTest(path):
                self.built_with({path: "x\n"}, more=f"{ACCEPTED}- `{path}`: Stephen's\n")
                code, lines, message, last = self.said()
                self.assertEqual((code, lines, last), (1, [f"owner: {path}"], STEPHEN))
                self.assertEqual(message[0], "feat(CORE-0002): Kinds of a File (#7)")

    def test_given_a_moved_file_when_run_then_its_old_name_counts_too(self):
        self.built_with({"crates/core/src/kind.rs": "// new\n"})
        self.git("reset", "-q", "--hard", self.built)
        self.git("mv", READINESS, "crates/core/src/moved.md")
        self.reviewed(self.commit("feat(CORE-0002): move", {}))
        self.assertIn(outside("crates/core/src/moved.md"), self.said()[1])
        self.assertIn(outside(READINESS), self.said()[1])

    def test_given_a_second_part_when_run_then_the_message_has_mains_notes_decisions_and_trailers(self):
        self.git("checkout", "-q", "main")
        self.git("merge", "-q", "--squash", "story")
        self.main = self.commit("feat(CORE-0002): Kinds of a File (#6)", {})
        self.push_main()
        self.git("checkout", "-q", "-B", "story")
        old = "requirements/decisions/D-0003-old.md"
        trailer = "Co-Authored-By: Some Model <someone@example.com>"
        known = "development/decisions/D-0016-kinds.md"
        self.assertIn("a rule", self.read(known))
        built = self.commit(f"feat(CORE-0002): more\n\nText: not one\n\n{trailer}\nSigned-off-by: X <x@example.com>\n", {
            CODE: "// newer\n", "development/decisions/D-0208-a-rule.md": "x\n", old: "x\n", known: "a changed rule\n",
            NOTES: self.read(NOTES).replace("- `kind_of`.\n", "- `kind_of`.\n- The second part.\n"),
        })
        self.reviewed(built)
        code, lines, message, last = self.said()
        self.assertEqual((code, lines), (1, [outside(old), f"owner: {old}"]))
        text = "\n".join(message)
        self.assertIn("What changed\n- The second part.\n", text)
        self.assertIn("Decisions: D-16, D-208 (new), D-03 (new)", text)
        self.assertEqual(message[-2:], ["", trailer])
        self.assertNotIn("Signed-off-by", text)

    def test_given_an_approve_of_the_first_part_alone_when_run_then_the_second_is_refused(self):
        self.git("checkout", "-q", "main")
        self.git("merge", "-q", "--squash", "story")
        self.main = self.commit("feat(CORE-0002): Kinds of a File (#6)", {})
        self.push_main()
        self.git("checkout", "-q", "-B", "story")
        self.commit("feat(CORE-0002): more", {CODE: "// newer\n", NOTES: self.read(NOTES).replace("- `kind_of`.\n", "- `kind_of`.\n- More.\n")})
        self.assertIn("notes.md: no code review that main doesn't have, so the notes hold no review of this part", self.said()[1])

    def test_given_another_kind_of_title_when_run_then_it_is_refused(self):
        for title in ("feat: Kinds of a File", "build(CORE-0002): Kinds"):
            with self.subTest(title):
                self.title = title
                self.assert_refused("title: it is not <type>(<ID>): <title>")

    def test_given_a_branch_without_a_change_when_run_then_it_is_refused(self):
        self.git("reset", "-q", "--hard", self.main)
        self.assert_refused("scope: it changes nothing")

    def test_given_scripts_that_differ_from_mains_when_run_dry_then_each_is_named(self):
        self.write({f"{SCRIPTS}/changed-scope.py": self.read(f"{SCRIPTS}/changed-scope.py") + "\n", f"{SCRIPTS}/lib/tomllib/__init__.py": "x"})
        # A link to a folder counts too: Python would read it before a file of the same name.
        (self.clone / SCRIPTS / "lib/newer").symlink_to(self.clone / SCRIPTS / "lib/tomllib")
        names = ("changed-scope.py", "lib/newer", "lib/tomllib/__init__.py")
        self.assert_clean(*(f"note: {SCRIPTS}/{name} is not as it is on main" for name in names))

    def test_given_a_script_of_main_that_is_not_here_when_run_dry_then_it_is_named(self):
        self.main_moves({f"{SCRIPTS}/lib/newer.py": "x"})
        self.assert_refused(OLD_MAIN, notes=[f"note: {SCRIPTS}/lib/newer.py is not as it is on main"])

    def test_given_two_stories_of_one_id_when_run_then_nothing_is_said_but_that(self):
        self.commit("chore: twice", {STORY.replace("kinds", "again"): STORY_TEXT})
        self.assert_refused("not judged: there are 2 stories CORE-0002")

    def test_given_bad_usage_when_run_then_the_exit_code_is_2_and_nobody_is_asked(self):
        for args in ((), ("--dry-run",), ("--dry-run", "0"), ("--dry-run", "x"), ("--dry-run", "7;x"), ("--dry-run", "7", "8"), ("--merge", "7"), ("7",)):
            with self.subTest(args):
                code, out, err = self.call(*(args or ("--dry-run", "")))
                self.assertEqual((code, out), (2, []))
                self.assertIn("usage: review-and-merge.py", err)
                self.assertEqual((self.top / "calls").read_text(), "")


if __name__ == "__main__":
    unittest.main()
