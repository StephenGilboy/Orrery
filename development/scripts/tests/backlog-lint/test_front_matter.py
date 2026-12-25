"""What front matter may hold, and that everything else is refused with its line."""
import sys
import unittest
from pathlib import Path

sys.path.append(str(Path(__file__).resolve().parents[2] / "lib"))
import front_matter

FORM = "expected key: value, or key: with lines of the form '  - item' below"


def read(lines):
    return front_matter.read(f"---\n{lines}\n---\nThe rest: is\tnot read\r\n".encode())


class Reads(unittest.TestCase):
    def test_given_each_form_then_its_value_is_text_or_a_list_of_texts(self):
        for lines, value in {
            "key: some text": "some text",
            "key: café, it's a-b, c#d:e": "café, it's a-b, c#d:e",
            "key: 12": "12",
            "key: true": "true",
            'key: ""': "",
            'key: "a: b # c"': "a: b # c",
            'key: "say \\"a\\\\b\\""': 'say "a\\b"',
            "key: []": (),
            "key: [a]": ("a",),
            "key: [D-01, crates/a.rs]": ("D-01", "crates/a.rs"),
            'key:\n  - a b\n  - "c, d"': ("a b", "c, d"),
        }.items():
            with self.subTest(lines):
                self.assertEqual(read(lines), {"key": value})

    def test_given_several_keys_then_all_are_read(self):
        self.assertEqual(read("a: 1\nb_c:\n  - x\nd: []"), {"a": "1", "b_c": ("x",), "d": ()})


class Refuses(unittest.TestCase):
    def assert_refused(self, data, words):
        with self.assertRaises(front_matter.Unreadable) as caught:
            front_matter.read(data)
        self.assertEqual(str(caught.exception), words)

    def test_given_a_line_of_another_form_then_its_number_is_told(self):
        for line in ("key", "key:value", "key:  two spaces", "Key: a", "- a", "  - a", " key: a", "", "# a", "ke y: a"):
            with self.subTest(line):
                self.assert_refused(f"---\na: 1\n{line}\n---\n".encode(), f"line 3: {FORM}")

    def test_given_a_wrong_line_in_a_list_then_its_number_is_told(self):
        for line in ("   - b", " - b", "  -b", "    b", "  -  b", "- b"):
            with self.subTest(line):
                self.assert_refused(f"---\nkey:\n  - a\n{line}\n---\n".encode(), f"line 4: {FORM}")

    def test_given_an_item_below_a_key_that_has_its_value_then_its_line_is_told(self):
        for value in ("[]", "text"):
            with self.subTest(value):
                self.assert_refused(f"---\na:\n  - x\nkey: {value}\n  - y\n---\n".encode(), f"line 5: {FORM}")

    def test_given_an_item_that_starts_like_a_list_then_quotes_are_asked_for(self):
        self.assert_refused(b"---\nkey:\n  - a\n  - [b]\n---\n", "line 4: put this text in double quotes")

    def test_given_a_value_that_yaml_reads_otherwise_then_quotes_are_asked_for(self):
        for value in ("a: b", "a #b", "a:", *(f"{sign}a" for sign in "-?:,]{}#&*!|>'%@`")):
            for lines in (f"key: {value}", f"key:\n  - {value}"):
                with self.subTest(lines):
                    number = lines.count("\n") + 2
                    self.assert_refused(f"---\n{lines}\n---\n".encode(), f"line {number}: put this text in double quotes")

    def test_given_a_wrong_quoted_text_then_its_line_is_told(self):
        words = 'line 2: quoted text ends at the end of the line, and only \\" and \\\\ stand after a backslash'
        for value in ('"a', '"', '"a" b', '"a"b"', '"a\\n"', '"a\\"', '"a" # b'):
            with self.subTest(value):
                self.assert_refused(f"---\nkey: {value}\n---\n".encode(), words)

    def test_given_a_wrong_list_on_one_line_then_its_line_is_told(self):
        words = "line 2: a list on one line is [a, b], of words without spaces or quotes"
        for value in ("[a", "[a,b]", "[a, ]", "[a b]", '["a"]', "[a, [b]]", "[ a ]", "[a] b", "[,]"):
            with self.subTest(value):
                self.assert_refused(f"---\nkey: {value}\n---\n".encode(), words)

    def test_given_a_key_without_a_value_then_its_line_is_told(self):
        for lines in ("a: 1\nkey:\nb: 1", "a: 1\nkey:"):
            with self.subTest(lines):
                self.assert_refused(f"---\n{lines}\n---\n".encode(), "line 3: key has no value; an empty list is []")

    def test_given_a_key_twice_then_the_second_is_told(self):
        self.assert_refused(b"---\nkey: 1\nb: 2\nkey: 1\n---\n", "line 4: key is there twice")

    def test_given_a_character_that_cant_be_seen_then_its_line_is_told(self):
        words = "line 3: a tab, a carriage return, another control character or a space at the end of the line"
        for line in ("b: 1\r", "b:\t1", "b: 1 ", "b: a\x00", "b: a\x85c", "b: a\u2028c", 'b: "a\x1b"'):
            with self.subTest(line):
                self.assert_refused(f"---\na: 1\n{line}\n---\n".encode(), words)

    def test_given_no_front_matter_or_no_end_then_line_1_is_told(self):
        words = "line 1: front matter stands between a first line --- and another line ---"
        for text in ("", "# Title\n", "\n---\na: 1\n---\n", "---\na: 1\n", "---", "---\r\na: 1\r\n---\r\n", "\ufeff---\na: 1\n---\n"):
            with self.subTest(text):
                self.assert_refused(text.encode(), words)

    def test_given_bytes_that_are_not_utf8_then_their_line_is_told(self):
        self.assert_refused(b"---\na: 1\n---\n\nT\xff\n", "line 5: not UTF-8")


if __name__ == "__main__":
    unittest.main()
