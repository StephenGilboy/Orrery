"""Reads the front matter of a story: a small part of YAML, and nothing beside it (D-93).

    key: text        key: "text"        key: [a, b]        key:
                                                             - item

A value is text, or a tuple of texts. Whatever else YAML allows is refused with its line, so
that no file is read in another way than its author meant.
"""
import re

FORM = "expected key: value, or key: with lines of the form '  - item' below"
KEY = re.compile(r"([a-z_]+):(?: (\S.*))?")
ITEM = re.compile(r"  - (\S.*)")
# The words between the brackets, each but the last with a comma and a space after it.
LIST = re.compile(r"\[(?:([\w./-]+(?:, [\w./-]+)*))?\]")
QUOTED = re.compile(r'"((?:[^"\\]|\\["\\])*)"')
UNSEEN = re.compile("[\x00-\x1f\x7f-\x9f\u2028\u2029]| $")
# YAML gives another meaning to a text that starts with one of these, or that holds one of those.
STARTS = tuple("-?:,[]{}#&*!|>'%@`")
HOLDS = re.compile(r": | #|:$")


class Unreadable(Exception):
    """Why a file can't be read, with the line."""

    def __init__(self, line, problem):
        super().__init__(f"line {line}: {problem}")


def text_of(data):
    """The text of a file's bytes."""
    try:
        return data.decode("utf-8")
    except UnicodeDecodeError as problem:
        raise Unreadable(data.count(b"\n", 0, problem.start) + 1, "not UTF-8") from None


def read(data):
    """The fields of a file's bytes, by name."""
    lines = text_of(data).split("\n")
    if lines[0] != "---" or "---" not in lines[1:]:
        raise Unreadable(1, "front matter stands between a first line --- and another line ---")
    fields, items, opened = {}, None, {}
    for number, line in enumerate(lines[1 : lines.index("---", 1)], 2):
        if UNSEEN.search(line):
            raise Unreadable(number, "a tab, a carriage return, another control character or a space at the end of the line")
        if items is not None and (item := ITEM.fullmatch(line)):
            items.append(one_text(item[1], number))
            continue
        if not (found := KEY.fullmatch(line)):
            raise Unreadable(number, FORM)
        key, value = found.groups()
        if key in fields:
            raise Unreadable(number, f"{key} is there twice")
        items = [] if value is None else None
        fields[key] = items if value is None else words(value, number) if value.startswith("[") else one_text(value, number)
        opened[key] = number
    for key, value in fields.items():
        if value == []:
            raise Unreadable(opened[key], f"{key} has no value; an empty list is []")
    return {key: tuple(value) if isinstance(value, list) else value for key, value in fields.items()}


def words(value, number):
    """The words of a list that stands on one line."""
    if not (found := LIST.fullmatch(value)):
        raise Unreadable(number, "a list on one line is [a, b], of words without spaces or quotes")
    return tuple(found[1].split(", ")) if found[1] else ()


def one_text(value, number):
    if value.startswith('"'):
        if not (found := QUOTED.fullmatch(value)):
            raise Unreadable(number, 'quoted text ends at the end of the line, and only \\" and \\\\ stand after a backslash')
        return re.sub(r"\\(.)", r"\1", found[1])
    if value.startswith(STARTS) or HOLDS.search(value):
        raise Unreadable(number, "put this text in double quotes")
    return value
