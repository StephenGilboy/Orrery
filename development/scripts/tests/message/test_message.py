"""What the squash message says, and when there is none."""
import subprocess
import sys
import unittest

from support import APPROVE, CHANGES, FIRST, NOTES, PLAN, SCRIPT, SECOND_REVIEW, STORED, TRAILERS, MessageCase

ADDRESS = "someone@example.com"
LINK = "https://claude.ai/code/session_0123456789abcdefghijklmn"
REQUIRED = (
    "What was built", "Why", "How it's tested", "Deviations from the approved plan", "New dependencies", "Blockers",
    "Surprises", "What slowed me down",
)


def without(text, heading, instead=""):
    """The text with this in place of what stands below a heading."""
    before, after = text.split(f"## {heading}\n", 1)
    rest = after.split("\n## ", 1)
    return f"{before}## {heading}\n{instead}" + (f"\n## {rest[1]}" if len(rest) == 2 else "")


class Security(MessageCase):
    def test_given_an_address_or_a_session_link_in_a_file_when_built_then_it_is_refused_with_the_file_and_line_alone(self):
        for private, what in (
            (ADDRESS, "an email address"), ("a.b+c@mail.example.co.uk", "an email address"), (f"<{ADDRESS}>", "an email address"),
            (LINK, "a session link"), ("claude.ai/share/abc", "a session link"), ("CLAUDE.AI/chat/abc", "a session link"),
            ("session_0123456789abcdef", "a session link"), ("cse_0123456789abcdef", "a session link"),
        ):
            for name, heading in (("story.md", "Out of scope"), ("plan.md", "Research"), ("notes.md", "Looking back")):
                with self.subTest(private, file=name):
                    self.setUp()
                    # In a comment too: the files are public as they are.
                    self.replace(name, f"## {heading}\n", f"## {heading}\n<!-- {private} -->\n")
                    line = self.facts[name].split("\n").index(f"<!-- {private} -->") + 1
                    self.assert_refused(f"{name}: {what} on line {line}")
        self.setUp()
        self.facts["title"] = f"feat(CORE-0002): Kinds {ADDRESS}"
        self.assert_refused("title: an email address on line 1")

    def test_given_what_only_looks_private_when_built_then_it_passes(self):
        self.replace("notes.md", "PRIVATE-SLOWED", "actions/checkout@v7.0.1, a@b, claude.ai and session_timeout")
        self.built()

    def test_given_a_verdict_in_a_code_block_or_a_comment_when_built_then_it_does_not_count(self):
        for name, section, line in (
            ("notes.md", "Code review", APPROVE), ("plan.md", "Plan review", "### Round 2: APPROVE (top tier, 2026-12-24, commit 2222222)"),
        ):
            for before, after in (("```", "```"), ("<!--", "-->")):
                with self.subTest(name, before=before):
                    self.setUp()
                    self.replace(name, line, f"{before}\n{line}\n{after}")
                    self.assert_refused(f"{name}: the last verdict in ## {section} is CHANGES")

    def test_given_a_trailer_that_is_no_attribution_when_built_then_it_is_refused(self):
        for line in (
            ADDRESS, f"Signed-off-by: A <{ADDRESS}>", f"Co-Authored-By: <{ADDRESS}>", "Co-Authored-By: A", f"Co-Authored-By: A <{ADDRESS}> b",
            f"Co-Authored-By: A <{ADDRESS}> <{ADDRESS}>", "Claude-Session: https://example.com/code/session_01", f"Claude-Session: {LINK} b",
            f"Co-Authored-By: A\u2028b <{ADDRESS}>", f"Co-Authored-By: A\x1b <{ADDRESS}>",
        ):
            with self.subTest(line):
                self.facts["trailers"] = f"{TRAILERS}{line}\n"
                self.assert_refused("trailers: line 3 is not an attribution")

    def test_given_an_earlier_review_that_was_lost_or_edited_when_built_then_it_is_refused(self):
        gone = "notes.md: a code review that main has is gone or was changed"
        old = "### Round 1 (PR 1): APPROVE (mid tier, 2026-12-24, commit 3333333)"
        for new in (old.replace("24", "25"), old.replace("3333333", "3333334"), old.replace("mid", "top"), old.replace("(PR 1)", "(PR 2)"), old.replace("1 (", "2 ("), "Text"):
            with self.subTest(new):
                self.second_part()
                self.replace("notes.md", old, new)
                self.assert_refused(gone)
        # The new one stands before main's.
        self.second_part()
        self.facts["notes.md"] = self.facts["notes.md"].replace(SECOND_REVIEW, "").replace("## Code review\n", f"## Code review\n{SECOND_REVIEW}")
        self.assert_refused(gone)

    def test_given_a_part_with_no_review_of_its_own_when_built_then_it_is_refused(self):
        self.second_part()
        self.replace("notes.md", SECOND_REVIEW, "")
        self.assert_refused("notes.md: no code review that main doesn't have, so the notes hold no review of this part")

    def test_given_a_file_that_cannot_be_read_when_built_then_it_is_refused_by_name(self):
        for name in ("story.md", "plan.md", "notes.md", "notes-before.md"):
            with self.subTest(name):
                self.second_part()
                self.facts["plan.md"] = PLAN
                self.facts["story.md"] = self.facts["story.md"].removesuffix("<!-- open")
                self.facts[name] += "<!-- open"
                self.assert_refused(f"{name}: a comment is never closed")


class Message(MessageCase):
    def test_the_message_equals_the_stored_one(self):
        subject, body = self.built()
        self.assertEqual(subject, "feat(CORE-0002): Kinds of a File (#40)\n")
        self.assertEqual(body, (STORED / "whole.txt").read_text())
        self.assertNotIn("PRIVATE", body)

    def test_the_message_of_a_second_part_equals_the_stored_one(self):
        self.second_part()
        subject, body = self.built()
        self.assertEqual(subject, "feat(CORE-0002): Kinds of a File: renames (#40)\n")
        self.assertEqual(body, (STORED / "second-part.txt").read_text())

    def test_a_required_section_that_is_missing_or_empty_is_refused_by_name(self):
        for section in REQUIRED:
            for text in (without(NOTES, section), without(NOTES, section, "<!-- None. -->\n\n"), NOTES.replace(f"## {section}\n", "")):
                with self.subTest(section):
                    self.facts["notes.md"] = text
                    self.assert_refused(f"notes.md: ## {section} is missing or empty")
        self.facts["notes.md"] = NOTES
        for name, section in (("story.md", "Intent"), ("plan.md", "Research")):
            with self.subTest(section):
                self.setUp()
                self.facts[name] = without(self.facts[name], section)
                self.assert_refused(f"{name}: ## {section} is missing or empty")

    def test_every_reason_is_told_at_once_and_an_empty_notes_file_is_no_pass(self):
        self.facts |= {"notes.md": "", "plan.md": without(PLAN, "Research"), "title": "Kinds"}
        self.assert_refused(
            "title: it is not <type>(<ID>): <title> with the id of the story",
            "plan.md: ## Research is missing or empty",
            *(f"notes.md: ## {section} is missing or empty" for section in REQUIRED),
            "notes.md: no verdict in ## Code review",
        )

    def test_a_last_verdict_that_is_no_approve_is_refused(self):
        for word in ("CHANGES", "ESCALATE"):
            with self.subTest(word):
                self.facts["notes.md"] = f"{NOTES}\n{CHANGES.replace('CHANGES', word)}\n#### Not checked\nnothing\n"
                self.assert_refused(f"notes.md: the last verdict in ## Code review is {word}")
                self.setUp()
                self.facts["plan.md"] = f"{PLAN}\n{CHANGES.replace('CHANGES', word)}\n"
                self.assert_refused(f"plan.md: the last verdict in ## Plan review is {word}")
                self.setUp()

    def test_a_code_review_without_a_not_checked_list_is_refused(self):
        missing = "notes.md: the last code review has no list under #### Not checked"
        for old, new in (("- The whole gate. I ran the tests\n  of `core` alone.\n- macOS.\n", "\n"), ("- Not in the message.\n\n#### Not checked", "- Not in the message.\n\n#### Checked")):
            with self.subTest(new):
                self.setUp()
                self.replace("notes.md", old, new)
                self.assert_refused(missing)

    def test_a_title_of_another_story_or_form_is_refused(self):
        for title in ("feat(CORE-0003): Kinds", "Kinds of a File", "feature(CORE-0002): Kinds", "feat(CORE-0002) Kinds", "feat(CORE-0002): ", "feat(CORE-0002): a\nb"):
            with self.subTest(title):
                self.facts["title"] = title
                self.assert_refused("title: it is not <type>(<ID>): <title> with the id of the story")

    def test_a_story_without_a_field_that_the_message_needs_is_refused(self):
        for key in ("title", "branch", "decisions"):
            with self.subTest(key):
                self.setUp()
                self.facts["story.md"] = "\n".join(line for line in self.facts["story.md"].split("\n") if not line.startswith(f"{key}:"))
                self.assert_refused(f"story.md: it has no {key}")

    def test_facts_that_are_missing_or_broken_are_bad_usage(self):
        whole = dict(self.facts)
        broken = [({**whole, name: None}, name) for name in whole]
        broken += [({**whole, "number": text}, "number") for text in ("", "0", "4a", "#40", "40\n41", "1" * 10)]
        broken += [({**whole, "decisions-added": text}, "decisions-added") for text in ("D-26 D-110", "26", "D-26\n\n")]
        broken.append(({**whole, "notes.md": b"\xff"}, "utf-8"))
        for facts, name in broken:
            with self.subTest(name, facts=facts.get(name)):
                self.facts = {key: text for key, text in facts.items() if text is not None}
                code, lines, error = self.run_script()
                self.assertEqual((code, lines, self.out.exists()), (2, [], False))
                self.assertIn(name, error)

    def test_a_call_without_both_folders_is_bad_usage(self):
        for args in (["--dir", str(self.folder)], ["--out", str(self.out)]):
            with self.subTest(args):
                self.assertEqual(subprocess.run([sys.executable, "-I", str(SCRIPT), *args], capture_output=True).returncode, 2)


class Subject(MessageCase):
    def subject(self, title, number="40"):
        self.replace("story.md", "title: Kinds of a File\n", f"title: {title}\n")
        self.facts |= {"title": f"fix(CORE-0002): {title}", "number": number}
        subject = self.built()[0].removesuffix("\n")
        self.setUp()
        return subject

    def test_a_title_that_fits_in_72_characters_is_whole_and_a_longer_one_is_cut_at_a_word(self):
        # The id, the type and the number take 22 of the 72.
        fits = "word " * 9 + "words"
        self.assertEqual(self.subject(fits), f"fix(CORE-0002): {fits} (#40)")
        self.assertEqual(len(self.subject(fits)), 72)
        self.assertEqual(self.subject(f"{fits}s"), f"fix(CORE-0002): {'word ' * 8}word... (#40)")
        self.assertEqual(self.subject(fits, "12345"), f"fix(CORE-0002): {'word ' * 8}word... (#12345)")

    def test_a_title_is_not_cut_at_a_hyphen(self):
        self.assertEqual(self.subject(f"{'word ' * 8}pull-requests and more"), f"fix(CORE-0002): {'word ' * 7}word... (#40)")

    def test_a_first_word_that_is_too_long_leaves_the_id_and_the_number(self):
        self.assertEqual(self.subject("w" * 60), "fix(CORE-0002): ... (#40)")


class Parts(MessageCase):
    def setUp(self):
        super().setUp()
        self.second_part()

    def test_a_part_says_that_it_is_one_and_whether_the_story_is_done(self):
        done, more = "A part of the story, which is now done", "A part of the story, with more to follow"
        for title, name in (
            ("Kinds of a File", ""), ("Kinds of a File: renames", ": renames"), ("Kinds of a File, renames", ": renames"),
            ("Renames", ": Renames"),
        ):
            with self.subTest(title):
                self.facts["title"] = f"feat(CORE-0002): {title}"
                self.assertIn(f"Reading order.\n\n{done}{name}\n\n", self.built()[1].replace("Reading\norder", "Reading order"))
                self.assertEqual("renames" in self.built()[0], name == ": renames")
        self.replace("story.md", "status: done\n", "")
        self.assertIn(f"\n\n{more}: Renames\n\n", self.built()[1])
        # The first of several has no notes on main yet.
        self.facts |= {"notes.md": FIRST, "notes-before.md": ""}
        self.assertIn(f"\n\n{more}: Renames\n\n", self.built()[1])
        self.assertIn("\nSecurity, for the whole story\n", self.built()[1])

    def test_nothing_new_under_what_was_built_is_refused(self):
        self.facts["notes.md"] = FIRST.replace("- The table.\n- `kind_of`.", "- `kind_of`.\n- The\n  table.") + SECOND_REVIEW
        self.assert_refused("notes.md: ## What was built says nothing that main doesn't have")

    def test_why_and_the_tests_stand_whole_when_nothing_in_them_is_new(self):
        self.assertEqual(self.paragraph("Why\n"), "One table is easier to read.")
        self.replace("notes.md", "- Each rename.\n", "")
        self.assertEqual(self.paragraph("Tests\n"), "- The table by eye.")

    def test_a_section_that_only_begins_with_none_is_told(self):
        self.replace("notes.md", "## Surprises\n- A surprise.\n", "## Surprises\nNone of them held.\n")
        self.assertTrue(self.paragraph("Follow-ups").endswith("Surprises: None of them held."))

    def test_a_lead_stays_above_a_new_item_and_goes_when_none_below_it_is_new(self):
        old = "- The table by eye.\n"
        for name in ("notes.md", "notes-before.md"):
            self.replace(name, old, f"Tried:\n{old}\nIt passed.\n\nNot tested:\n- Windows.\n\nLeft:\n- x\n\nThe end.\n")
        self.replace("notes.md", "- Windows.\n", "- Windows.\n- macOS.\n")
        self.replace("notes.md", "It passed.\n", "It passed twice.\n")
        self.replace("notes.md", "- x\n", "- y\n")
        self.assertIn("\nTests\nIt passed twice.\n\nNot tested:\n- macOS.\n\nLeft:\n- y\n- Each rename.\n\nReviews\n", self.built()[1])

    def test_an_item_that_leads_stays_above_a_new_item_deeper_in_and_not_above_one_beside_it(self):
        old = "- The table by eye.\n"
        for name in ("notes.md", "notes-before.md"):
            self.replace(name, old, f"{old}- Not tested:\n  - Windows.\n- Tried:\n  - Linux.\n")
        self.replace("notes.md", "  - Windows.\n", "  - Windows.\n  - macOS.\n")
        self.assertEqual(self.paragraph("Tests\n"), "- Not tested:\n  - macOS.\n- Each rename.")

    def test_a_new_paragraph_that_ends_in_a_colon_is_told_with_nothing_new_below_it(self):
        for name in ("notes.md", "notes-before.md"):
            self.replace(name, "- The table by eye.\n", "The first part.\n\n- The table by eye.\n")
        self.replace("notes.md", "- Each rename.\n", "")
        self.replace("notes.md", "The first part.\n", "The first part, as before:\n")
        self.assertIn("\nTests\nThe first part, as before:\n\nReviews\n", self.built()[1])

    def test_what_is_new_is_compared_under_its_own_heading(self):
        self.replace("notes.md", "- A surprise.\n", "- A surprise.\n- The table.\n")
        self.assertTrue(self.paragraph("Follow-ups").endswith("Surprises:\n- The table."))


class Layout(MessageCase):
    def laid_out(self, text):
        self.facts["notes.md"] = without(NOTES, "How it's tested", text)
        body = self.built()[1]
        return body.split("\nTests\n", 1)[1].split("\n\nReviews\n", 1)[0]

    def test_text_is_wrapped_and_lists_keep_their_form(self):
        words = "word " * 20
        line = " ".join(["word"] * 14)
        self.assertEqual(self.laid_out(words), f"{line}\nword word word word word word")
        self.assertEqual(
            self.laid_out(f"Lead:\n1. {words}\n   - {words}\n\n     {words}\n* last\nlazy\n"),
            "Lead:\n1. " + " ".join(["word"] * 14) + "\n   " + " ".join(["word"] * 6)
            + "\n   - " + " ".join(["word"] * 13) + "\n     " + " ".join(["word"] * 7)
            + "\n\n     " + " ".join(["word"] * 13) + "\n     " + " ".join(["word"] * 7) + "\n* last lazy",
        )

    def test_code_tables_and_headings_are_kept_as_they_are(self):
        code = "```sh\n" + "a  b " * 20 + "c\n\n  - d\n```"
        table = "| a |\n| --- |\n| " + "b " * 50 + "|"
        self.assertEqual(self.laid_out(f"One.\n  \nTwo.\n\n- Item  \n  {table[:5]}  \n"), f"One.\n\nTwo.\n\n- Item\n  {table[:5]}")
        self.assertEqual(self.laid_out(f"{code}\n\n#### Head\nText\nmore.\n{table}\n"), f"{code}\n\n#### Head\nText more.\n{table}")

    def test_research_names_each_source_with_the_day_it_was_read(self):
        head = "| Source (URL) | Published / updated | Read on | What it changed in this plan |\n| --- | --- | --- | --- |\n"
        for text, told in (
            (f"Read as data.\n\n{head}| https://example.com/a | v1 | 2026-12-24 | Much |\n| A book | 2020 | 2026-12-25 | Little |\n| Short | 2020 |\n",
             "Research:\n- https://example.com/a (read 2026-12-24)\n- A book (read 2026-12-25)\n- Short"),
            ("Not a security story, but:\n\n| Source | Published |\n| --- | --- |\n| A book | 2020 |\n", "Research:\n- A book"),
            ("Not a security story. No dependency.\n", "Research: not a security story"),
            (f"Nothing was read.\n\n{head}", f"Research:\nNothing was read.\n\n{head.strip()}"),
            ("Looked up in the crates.\n", "Research: Looked up in the crates."),
        ):
            with self.subTest(text):
                self.facts["plan.md"] = without(PLAN, "Research", text)
                self.assertIn(f"\n{told}\n\nTests\n", self.built()[1])

    def test_a_story_without_security_lines_decisions_or_follow_ups_says_so(self):
        security = self.facts["story.md"].split("security:\n")[1].split("status")[0]
        self.replace("story.md", f"security:\n{security}", "")
        self.replace("story.md", "[D-16, D-26]", "[]")
        self.facts |= {"decisions-added": "", "trailers": "", "notes.md": NOTES.replace("## Follow-ups\n- FU-0011 is done.\n- FU-0012, new, and once more FU-0011.\n\n", "")}
        self.assertEqual(self.paragraph("Security\n"), "- not at a trust boundary\nResearch: not a security story")
        self.assertEqual(self.paragraph("Decisions: "), "none\nDeviations from the story: none")
        self.assertTrue(self.paragraph("Follow-ups: ").startswith("none\nSurprises: "))
        self.assertTrue(self.built()[1].endswith("\nPR: #40\n"))

    def test_the_review_of_an_amendment_with_its_label_is_named(self):
        new = "### Amendment, round 3 (PR 3, the fix only): APPROVE (cheaper tier, 2026-12-25, commit 4444444a)"
        self.replace("notes.md", APPROVE, new)
        self.assertIn("Code review: APPROVE in round 3 of the amendment (PR 3, the fix only), by cheaper tier, at 4444444\n", self.built()[1])

    def test_an_attribution_that_is_there_twice_is_told_once(self):
        self.facts["trailers"] = f"{TRAILERS}\n{TRAILERS}"
        self.assertTrue(self.built()[1].endswith(f"\n\n{TRAILERS}"))


if __name__ == "__main__":
    unittest.main()
