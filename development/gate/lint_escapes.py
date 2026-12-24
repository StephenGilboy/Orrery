"""Refuses Rust source that switches a lint or a test off (D-64).

    python3 -I development/gate/lint_escapes.py

Clippy can't report what an attribute told it to pass over, and never sees some code at all. This
reads the text of every .rs file that git knows or would add, comments included: a false alarm is
cheap to reword.
Exit 0 clean, 1 with one finding a line.
"""
import re
import subprocess
import sys
from pathlib import Path

UNSAFE = r"\bunsafe\s*(?:\{|(?:fn|impl|trait|extern)\b)"
REFUSED = {
    "an attribute that lifts a lint": r"#\s*!?\s*\[\s*(?:allow|expect)\s*\(|\bcfg_attr\s*\([^\]]*?\b(?:allow|expect)\s*\(",
    "a test that is skipped": r"#\s*\[\s*ignore\b|\bcfg_attr\s*\([^\]]*?\bignore\b",
    "code that clippy would not see": r"\bcfg(?:_attr)?\s*!?\s*\([^\]{;]*?\bclippy\b(?!\s*::)",
    "unsafe code in a doc example": rf"//[/!].*{UNSAFE}|/\*[*!](?:(?!\*/)[\s\S])*?{UNSAFE}",
}


def findings(source):
    """The line and the reason of each match in one file."""
    return sorted(
        (source.count("\n", 0, match.start()) + 1, why)
        for why, pattern in REFUSED.items()
        for match in re.finditer(pattern, source)
    )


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
