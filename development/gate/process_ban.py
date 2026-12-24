"""Refuses any Rust source that names std::process or tokio::process.

    python3 -I development/gate/process_ban.py FOLDER

Clippy bans the same things, but it can't ban ExitCode and it never sees code that is
compiled only for macOS (D-59). This reads the text of every .rs file, comments included,
and also refuses the ways to hide the path: another name for std or tokio, or a * import.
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


def findings(source):
    """The line and the reason of each match in one file."""
    found = [(m.start(), why) for why, pattern in BANNED.items() for m in re.finditer(pattern, source)]
    return [(source.count("\n", 0, start) + 1, why) for start, why in sorted(found)]


def main(folder):
    files = sorted(Path(folder).rglob("*.rs"))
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
