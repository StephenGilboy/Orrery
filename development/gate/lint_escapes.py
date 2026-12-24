"""Refuses Rust source that switches a lint or a test off (D-64).

    python3 -I development/gate/lint_escapes.py

Clippy can't report what an attribute told it to pass over, and never sees some code at all. This
reads every .rs file that git knows or would add, once as it is and once without its comments: a
false alarm is cheap to reword. An attribute is also looked for with the strings taken out. So that
no source is left unread, a file taken in by its path ends in .rs.
Exit 0 clean, 1 with one finding a line.
"""
import re
import subprocess
import sys
from pathlib import Path

# With -I, Python does not look in this folder by itself.
sys.path.append(str(Path(__file__).parent))
from process_ban import without_comments

UNSAFE = r"\bunsafe\s*(?:\{|(?:fn|impl|trait|extern)\b)"
# Up to the item that the attribute stands on.
CFG_ATTR = r"\bcfg_attr\s*\([^;{]*?"
LIFTS = r"(?<![.\w#])(?:r#)?(?:allow|expect)\s*\("
REFUSED = {
    "an attribute that lifts a lint": rf"#\s*!?\s*\[\s*{LIFTS}|{CFG_ATTR}{LIFTS}",
    "a test that is skipped": rf"#\s*\[\s*ignore\b|{CFG_ATTR}\bignore\b",
    "code that clippy would not see": r"\bcfg(?:_attr)?\s*!?\s*\([^;{]*?\bclippy\b(?!\s*::)",
}
# These need the strings, or the comments, that the ones above can do without.
REFUSED_AS_WRITTEN = {
    "source in a file that does not end in .rs": r'(?:#\s*\[\s*|\bcfg_attr\s*\([^;{]*?\b)path\s*=(?!\s*"[^"]*\.rs")'
    r'|\binclude\s*!(?!\s*[(\[{]\s*"[^"]*\.rs"\s*[)\]}])',
    "unsafe code in a doc example": rf"//[/!].*{UNSAFE}|/\*[*!](?:(?!\*/)[\s\S])*?{UNSAFE}",
}


def findings(source):
    """The line and the reason of each match in one file."""
    found = set()
    written = {**REFUSED, **REFUSED_AS_WRITTEN}
    texts = [(source, written), (without_comments(source), written), (without_comments(source, strings=False), REFUSED)]
    for text, rules in texts:
        for why, pattern in rules.items():
            found |= {(text.count("\n", 0, m.start()) + 1, why) for m in re.finditer(pattern, text)}
    return sorted(found)


def main():
    listed = ["git", "ls-files", "-z", "--cached", "--others", "--exclude-standard", "--", "*.rs"]
    names = subprocess.run(listed, check=True, stdout=subprocess.PIPE, text=True).stdout.split("\0")
    clean = True
    for path in (Path(name) for name in names if name):
        # A file can be deleted and still be in git's index.
        for line, why in findings(path.read_text(errors="replace")) if path.is_file() else ():
            clean = False
            print(f"{path}:{line}: {why}")
    return 0 if clean else 1


if __name__ == "__main__":
    sys.exit(main())
