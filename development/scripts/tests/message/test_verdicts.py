"""How the last verdict of a review is read."""
import unittest

from support import APPROVE, CHANGES, ROOT

import verdicts
from verdicts import FORM, Line, Unreadable, Verdict

OLD = "### Round 1: CHANGES (top tier, 2026-12-24, commit 1111111)"


def read(*lines, name="Code review"):
    return verdicts.all_verdicts(verdicts.sections("\n".join(["## Code review", *lines])), name)


class Case(unittest.TestCase):
    def assert_unreadable(self, reason, *lines):
        with self.assertRaises(Unreadable) as caught:
            read(*lines)
        self.assertEqual(str(caught.exception), reason)


class Security(Case):
    def test_given_a_verdict_in_a_code_block_or_a_comment_when_read_then_it_does_not_count(self):
        for before, after in (
            ("```", "```"), ("```text", "`````"), ("~~~ a`b", "~~~"), ("<!--", "-->"), ("<!-- a", "b -->  "),
            ("````\n```", "````"), ("```\n~~~", "```"), ("```\n    ```", "```"), ("```\n``` text", "```"), ("```\n```\u00a0", "```"),
        ):
            with self.subTest(before):
                self.assertEqual([verdict.word for verdict in read(OLD, APPROVE, before, CHANGES, after)], ["CHANGES", "APPROVE"])
        self.assertEqual(read("<!--", APPROVE, "-->"), [])
        self.assertEqual(read(f"<!-- {APPROVE} -->"), [])

    def test_given_marks_that_only_look_like_a_comment_or_a_code_block_when_read_then_what_a_reader_sees_counts(self):
        for before, after in (
            ("The mark `<!--` opens one.", "And `-->` closes it."), ("Open <!-- here", "closed --> here"),
            ("```` ```a``` ````", ""), ("```a```", "```b```"), ("<!-->", "-->"), ("<!--->", "-->"), ("    ```", "    ```"),
        ):
            with self.subTest(before):
                self.assertEqual(read(OLD, APPROVE, before, CHANGES, after)[-1].word, "CHANGES")

    def test_given_a_block_that_a_reader_may_see_end_elsewhere_when_read_then_the_file_is_refused(self):
        left = "it stands further left than the code block it is in"
        control = "a control character or a byte order mark"
        html = "HTML other than a comment at the start of a line"
        for reason, lines in (
            ("a comment is never closed", (APPROVE, "<!-- open", CHANGES)),
            ("a code block is never closed", (APPROVE, "```", CHANGES)),
            ("a code block is never closed", (APPROVE, "````", CHANGES, "```")),
            (f"line 5: {left}", (APPROVE, "- An item", "  ```", CHANGES, "  ```")),
            (f"line 5: {left}", (APPROVE, "- An item", "  ```", " code", "  ```")),
            ("line 3: text behind a comment", (APPROVE, f"<!-- a --> {CHANGES}")),
            ("line 4: text behind a comment", (APPROVE, "<!--", "--> Round 3: CHANGES")),
            (f"line 2: {html}", ("<pre>", APPROVE, "</pre>")),
            (f"line 2: {html}", ("<details>", CHANGES, "</details>", APPROVE)),
            (f"line 2: {html}", ("  <!--", APPROVE, "-->")),
            (f"line 2: {html}", ("</div", APPROVE)),
            (f"line 2: {html}", ("<?x", APPROVE)),
            *((f"line 2: {html}", (line, APPROVE, "<!-->")) for line in ("- <!--", "    <pre>", "12) > <pre>", "+ <pre>", "-\t<pre>", "\t* <details>")),
            (f"line 3: {control}", (APPROVE, f"Text\r{CHANGES}")),
            (f"line 3: {control}", (APPROVE, "Text\x1b[2K")),
        ):
            with self.subTest(lines):
                self.assert_unreadable(reason, *lines)

    def test_given_a_code_block_that_began_behind_a_list_mark_when_read_then_a_verdict_after_it_is_never_passed_over(self):
        # For the script, the end of each looks like the start of another.
        for opened, closed in (("- ```", "  ```"), ("1. ~~~", "   ~~~"), ("- a\n  - b\n     ```", "   ```")):
            for line in (f"   {CHANGES}", "   Round 3: CHANGES", "   ### The verdict is CHANGES"):
                with self.subTest(opened, line=line):
                    with self.assertRaisesRegex(Unreadable, "a verdict in an indented code block, which may not be one$"):
                        read(APPROVE, opened, closed, line, "  ```")

    def test_given_an_indented_code_block_without_a_verdict_when_read_then_it_is_quoted(self):
        self.assertEqual(read(APPROVE, "#### Not checked", "- a", "  ```", " " * 3 + "b", " ", "  ```")[0].not_checked[1:], tuple(
            Line(text, quoted=True) for text in ("  ```", "   b", " ", "  ```")
        ))

    def test_given_a_byte_order_mark_when_read_then_the_file_is_refused(self):
        with self.assertRaisesRegex(Unreadable, "^line 1: a control character or a byte order mark$"):
            verdicts.sections(f"\ufeff<!--\n## Code review\n{APPROVE}\n-->")

    def test_given_a_link_in_angle_brackets_when_read_then_it_is_text(self):
        self.assertEqual(read("<https://example.com>", APPROVE)[0].word, "APPROVE")

    def test_given_a_verdict_in_another_form_when_read_then_it_is_refused_and_never_passed_over(self):
        for line in (
            "Round 3: CHANGES", "**Round 3: CHANGES**", "__Round 3: CHANGES__", "> ### Round 3: CHANGES", "- Round 3, CHANGES", f"  {CHANGES}", f"\t{CHANGES}",
            "Code review round 3: CHANGES", "Verdict: CHANGES", "CHANGES", "**ESCALATE**", "#### Round 3: CHANGES", "#### The verdict is CHANGES", "  ### The verdict is CHANGES",
            "### Round 3", "### Round 3: Changes", "### Notes", "### Round 3: CHANGES", "### Round 0: CHANGES (mid tier, 2026-12-26, commit 5555555)", "### Round 100: CHANGES (mid tier, 2026-12-26, commit 5555555)",
            "###\u00a0Round 3: CHANGES (mid tier, 2026-12-26, commit 5555555)", "###Round 3: CHANGES (mid tier, 2026-12-26, commit 5555555)",
            "### Round 3: CHANGES (low tier, 2026-12-26, commit 5555555)", "### Round 3: CHANGES (mid tier, today, commit 5555555)",
            "### Round 3: CHANGES (mid tier, 2026-12-26, commit 555555)", "### Round 3: CHANGES (mid tier, 2026-12-26, commit 555555g)",
            f"### Round 3: CHANGES (mid tier, 2026-12-26, commit {'5' * 41})", f"{CHANGES} but fixed", "Text\u2028### Round 3: CHANGES (mid tier, 2026-12-26, commit 5555555)".removeprefix("Text"),
        ):
            with self.subTest(line):
                self.assert_unreadable(f"not a verdict of the form {FORM}: {line.strip()}", APPROVE, line)

    def test_given_a_verdict_outside_its_section_when_read_then_the_file_is_refused(self):
        for line in (CHANGES, f"See {CHANGES[4:]}", "#### CHANGES", "  ### Round 3: CHANGES"):
            with self.subTest(line):
                self.assert_unreadable(f"a verdict outside ## Code review: {line.strip()}", APPROVE, "## Surprises", line)
        for line in ("## Round 3: CHANGES", "# Round 3: CHANGES"):
            with self.subTest(line):
                self.assert_unreadable(f"a verdict is a ### heading in the section of its review: {line}", APPROVE, line)
        self.assert_unreadable("## Code review is there twice", APPROVE, "## Code review", CHANGES)

    def test_given_a_quoted_verdict_outside_the_section_when_read_then_it_is_no_verdict(self):
        self.assertEqual(len(read(APPROVE, "## Surprises", "```", CHANGES, "```")), 1)

    def test_given_text_that_mentions_a_verdict_when_read_then_it_is_text(self):
        for line in (
            "Round 1's findings are fixed.", "The code changes nothing.", "After the APPROVE of round 2 nothing came.",
            "#### Round 1's findings, checked", "It took one round and ended with CHANGES.", "UNCHANGES",
            "I went back over round 2 and its CHANGES.",
        ):
            with self.subTest(line):
                self.assertEqual([verdict.word for verdict in read(APPROVE, line, "## Surprises", "- Round 3, APPROVE: taken in.")], ["APPROVE"])


class Verdicts(Case):
    def test_given_several_rounds_then_each_is_read_in_order_with_every_field(self):
        found = read(
            OLD, "#### Not checked", "- One.",
            "### Round 2 (PR 3, the fix only): ESCALATE (cheaper tier, 2026-12-25, commit 2222222aa)",
            "### Amendment, round 12 (PR 3): APPROVE (mid tier, 2027-01-02, commit " + "a" * 40 + ") ###",
        )
        self.assertEqual(found, [
            Verdict(1, False, None, "CHANGES", "top", "2026-12-24", "1111111"),
            Verdict(2, False, "PR 3, the fix only", "ESCALATE", "cheaper", "2026-12-25", "2222222aa"),
            Verdict(12, True, "PR 3", "APPROVE", "mid", "2027-01-02", "a" * 40),
        ])

    def test_given_windows_line_ends_then_the_verdict_is_read_the_same(self):
        self.assertEqual(verdicts.all_verdicts(verdicts.sections(f"## Code review\r\n{APPROVE}\r\n"), "Code review"), read(APPROVE))

    def test_given_two_different_words_on_one_line_then_it_is_refused_as_ambiguous(self):
        for line in (
            "### Round 3: APPROVE (mid tier, 2026-12-26, commit 5555555), was CHANGES", "Round 3: CHANGES or ESCALATE",
            "### Round 3 (after CHANGES): APPROVE (mid tier, 2026-12-26, commit 5555555)",
        ):
            with self.subTest(line):
                self.assert_unreadable(f"ambiguous, two verdicts on one line: {line}", APPROVE, f" {line}")

    def test_given_no_verdict_or_no_section_then_there_is_none(self):
        self.assertEqual(read("Nobody looked yet."), [])
        self.assertEqual(verdicts.all_verdicts(verdicts.sections("## Why\nText."), "Code review"), [])

    def test_not_checked_is_the_list_below_its_own_round(self):
        found = read(
            OLD, "#### Not checked", "- Old.", APPROVE, "Text.", "#### Not checked", "- One", "", "```", "#### Not checked", "```",
            "#### Mutations", "- Two.",
        )
        self.assertEqual(found[0].not_checked, (Line("- Old."),))
        self.assertEqual(
            found[1].not_checked,
            (Line("- One"), Line(""), Line("```", quoted=True), Line("#### Not checked", quoted=True), Line("```", quoted=True)),
        )
        self.assertEqual(read(OLD, "#### Not checked", "- Old.", APPROVE)[1].not_checked, ())
        self.assertEqual(read(APPROVE, "#### Not checked at all", "- One")[0].not_checked, ())

    def test_every_review_in_the_repository_can_be_read(self):
        for folder, name in (("plans", "Plan review"), ("pr-notes", "Code review")):
            files = sorted((ROOT / "development/backlog" / folder).glob("[A-Z]*-[0-9]*.md"))
            self.assertGreater(len(files), 38)
            for path in files:
                with self.subTest(path.name):
                    verdicts.all_verdicts(verdicts.sections(path.read_text(encoding="utf-8")), name)


if __name__ == "__main__":
    unittest.main()
