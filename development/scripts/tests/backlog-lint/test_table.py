"""The readiness table: what it says, when it is refused, and what --write leaves alone."""
import unittest

from support import BEGIN, END, HEAD, LAYOUT, READINESS, ROWS, STORIES, TABLE_DIFFERS, WINDOW, BacklogCase, table


class Table(BacklogCase):
    def readiness(self):
        return (self.root / READINESS).read_bytes().decode()

    def test_given_a_table_that_differs_then_it_is_refused_and_the_command_is_named(self):
        for rows in (ROWS.replace("| no |", "| yes |", 1), ROWS.splitlines(keepends=True)[0], ROWS + "\n", ""):
            with self.subTest(rows):
                self.write(READINESS, table(rows))
                self.assert_found(TABLE_DIFFERS)

    def test_given_a_story_that_became_done_then_the_table_differs(self):
        self.story(LAYOUT, title="The layout", wave="2", depends_on="[CORE-0001]", status="done")
        self.assert_found(TABLE_DIFFERS)

    def test_when_written_then_every_byte_outside_the_markers_stays(self):
        for before, after in (("# Readiness\r\n\r\nCafé\t \n", "\r\n\r\nafter, with no end"), ("", ""), ("\n\n\n", "\n\n\n")):
            with self.subTest(before):
                self.write(READINESS, f"{before}{BEGIN}\r\nold\r\n{END}{after}")
                self.assertEqual(self.lint("--write"), (0, [], ""))
                self.assertEqual(self.readiness(), f"{before}{table(ROWS)}{after}")
                self.assert_clean()

    def test_when_written_twice_then_the_file_is_not_touched_again(self):
        self.write(READINESS, table(""))
        self.lint("--write")
        path = self.root / READINESS
        path.chmod(0o444)
        before = path.stat().st_mtime_ns
        self.assertEqual(self.lint("--write"), (0, [], ""))
        self.assertEqual(path.stat().st_mtime_ns, before)

    def test_given_another_finding_when_written_then_nothing_is_written(self):
        self.write(READINESS, table(""))
        self.story(WINDOW, wave="two")
        self.assertEqual(self.lint("--write"), (1, [f"{WINDOW}: wave is a whole number"], ""))
        self.assertEqual(self.readiness(), table(""))

    def test_the_rows_are_in_the_order_of_wave_then_id_and_name_each_dependency_in_the_storys_order(self):
        self.story(f"{STORIES}/CORE-0010-tenth.md", title='"Pipes | and \\\\| more"', wave="10", depends_on="[CORE-0002, APP-0001, CORE-0001]")
        self.story(f"{STORIES}/APP-0002-second.md", title="Second", wave="2")
        self.assertEqual(self.lint("--write"), (0, [], ""))
        first, layout, window = ROWS.splitlines(keepends=True)
        second = "| 2 | APP-0002 Second | now | no |\n"
        tenth = "| 10 | CORE-0010 Pipes \\| and \\\\\\| more | CORE-0002, APP-0001 and CORE-0001 merged | no |\n"
        self.assertEqual(self.readiness(), f"# Readiness\n\n{BEGIN}\n\n{HEAD}{first}{second}{layout}{window}{tenth}\n{END}\n")

    def test_given_markers_that_are_not_one_pair_then_it_is_refused_and_not_written(self):
        for text in ("", BEGIN, END, f"{END}\n{BEGIN}", table(ROWS) + BEGIN, table(ROWS) + f"\nA note on {END}", table(ROWS).replace("do not edit", "edit")):
            with self.subTest(text):
                self.write(READINESS, text)
                found = f"{READINESS}: the table stands between one {BEGIN} and one {END} after it"
                self.assertEqual(self.lint("--write"), (1, [found], ""))
                self.assertEqual(self.readiness(), text)

    def test_given_no_readiness_file_or_one_that_is_not_utf8_then_it_is_named(self):
        self.write(READINESS, table(ROWS).encode() + b"\ncaf\xe9")
        self.assert_found(f"{READINESS}: line {table(ROWS).count(chr(10)) + 2}: not UTF-8")
        (self.root / READINESS).unlink()
        self.assert_found(f"{READINESS}: not a file")


if __name__ == "__main__":
    unittest.main()
