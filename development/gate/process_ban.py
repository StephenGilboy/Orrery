"""Refuses any Rust source that names std::process or tokio::process.

    python3 -I development/gate/process_ban.py FOLDER

Clippy bans the same things, but it can't ban ExitCode and it never sees code that is
compiled only for macOS (D-59). This reads every .rs file in the folder but those of its own
target/ and .worktrees/, once as it is and once without its comments. It also refuses the ways
to hide the path: another name for std or tokio, or a * import.
Exit 0 clean, 1 with one finding a line, 2 when there is nothing to read.
"""
import re
import sys
from pathlib import Path

CRATE = r"\b(?:std|tokio)"
BANNED = {
    "a process module": rf"{CRATE}\s*::\s*(?:r#)?process\b|{CRATE}\s*::\s*\{{[^;]*?\bprocess\b",
    "another name for the crate": rf"{CRATE}\s+as\b|{CRATE}\s*::\s*\{{[^;]*?\bself\s+as\b",
    "an import of everything": rf"{CRATE}\s*::\s*(?:\*|\{{(?:[^;]*?,)?\s*\*)",
}
INNERMOST_COMMENT = re.compile(r"/\*(?:(?!/\*|\*/).)*\*/", re.S)
LINE_COMMENT = re.compile(r"//[^\n]*")
SKIPPED = {"target", ".worktrees"}


def without_comments(source):
    """The same text with spaces for comments, so that every line keeps its number."""
    source = LINE_COMMENT.sub(blank, source)
    while INNERMOST_COMMENT.search(source):
        source = INNERMOST_COMMENT.sub(blank, source)
    return source


def blank(match):
    return re.sub(r"[^\n]", " ", match[0])


def findings(source):
    """The line and the reason of each match in one file."""
    found = set()
    for text in (source, without_comments(source)):
        for why, pattern in BANNED.items():
            found |= {(text.count("\n", 0, m.start()) + 1, why) for m in re.finditer(pattern, text)}
    return sorted(found)


def main(folder):
    folder = Path(folder)
    files = sorted(p for p in folder.rglob("*.rs") if p.relative_to(folder).parts[0] not in SKIPPED)
    if not files:
        print(f"no Rust files under {folder}")
        return 2
    clean = True
    for path in files:
        for line, why in findings(path.read_text(errors="replace")):
            clean = False
            print(f"{path}:{line}: {why}: nothing in the workspace starts a process (D-35)")
    return 0 if clean else 1


if __name__ == "__main__":
    sys.exit(main(*sys.argv[1:]))
