"""Looks for secrets in every commit that HEAD reaches, and names the file without the secret.

    python3 -I development/gate/secret_scan.py

Gitleaks does the search (D-64). As it comes it would pass over a merge commit and a binary file,
obey an ignore file that lies in the checkout, and find nothing when git fails. The options, the
folder it is given and the small `git` below close those.
Exit 0 clean, 1 with one finding a line, or when the scan did not finish.
"""
import json
import os
import shlex
import shutil
import subprocess
import sys
import tempfile
from pathlib import Path

RULES = Path(__file__).with_name("secret-rules.toml")
FOUND = 3
# Gitleaks ignores how git ends, but passes on what git writes to its error output.
WATCHED_GIT = '#!/bin/sh\n{git} "$@" || echo "git ended with an error" >&2\n'


def git(*args):
    return subprocess.run(["git", *args], check=True, stdout=subprocess.PIPE, text=True).stdout.strip()


def scan(git_folder):
    """Runs gitleaks and returns how it ended."""
    with tempfile.TemporaryDirectory() as folder:
        watched = Path(folder, "git")
        watched.write_text(WATCHED_GIT.format(git=shlex.quote(shutil.which("git"))))
        watched.chmod(0o755)
        options = ["--no-banner", "--no-color", "--log-level=error", "--redact", f"--exit-code={FOUND}"]
        options += ["--ignore-gitleaks-allow", "--gitleaks-ignore-path=/dev/null", f"--config={RULES}"]
        options += ["--report-format=json", "--report-path=-", "--log-opts=--text -m HEAD"]
        env = {**os.environ, "PATH": f"{folder}:{os.environ['PATH']}"}
        return subprocess.run(["gitleaks", "git", *options, git_folder], env=env, capture_output=True, text=True)


def main():
    if git("rev-parse", "--is-shallow-repository") != "false":
        print("this checkout lacks older commits, so they can't be searched. Run: git fetch --unshallow")
        return 1
    # The git folder and not the checkout, where gitleaks would read .gitleaksignore.
    done = scan(git("rev-parse", "--absolute-git-dir"))
    if done.stderr or done.returncode not in (0, FOUND):
        print(f"the scan did not finish (exit {done.returncode}):\n{done.stderr}")
        return 1
    # The report also holds the commit's message and author, which are not printed.
    found = {f"{f['File']}:{f['StartLine']}: {f['RuleID']} in commit {f['Commit'][:12]}" for f in json.loads(done.stdout)}
    for line in sorted(found):
        print(line)
    if found:
        print("A secret that was pushed is public: replace it where it is used, then take the commit out.")
    return 1 if found or done.returncode else 0


if __name__ == "__main__":
    sys.exit(main())
