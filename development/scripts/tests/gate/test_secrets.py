"""No secret in any commit gets past the gate, and none is printed. The fakes are made when the test runs."""
import random
import string
import unittest

from support import WorkspaceCase, run


def letters(count):
    return "".join(random.choices(string.ascii_letters + string.digits, k=count))


class SecuritySecrets(WorkspaceCase):
    def setUp(self):
        super().setUp()
        self.token = "ghp_" + letters(36)
        self.line = f'token = "{self.token}"\n'

    def assert_found(self, path, secret=None):
        out = self.assert_refused("secrets", f"{path}:")
        self.assertNotIn(secret or self.token, out)
        return out

    def test_given_a_clean_history_when_checked_then_it_passes(self):
        self.assert_passes("secrets")

    def test_given_a_token_or_a_private_key_in_a_commit_when_checked_then_its_file_is_named(self):
        body = "\n".join(letters(64) for _ in range(12))
        edge = "-----{} RSA PRIVATE KEY-----"
        for path, text, secret in (
            ("notes/token.txt", self.line, self.token),
            ("notes/key.pem", f"{edge.format('BEGIN')}\n{body}\n{edge.format('END')}\n", body.splitlines()[0]),
        ):
            with self.subTest(path):
                self.write(path, text)
                # A message is public too, but the report must not repeat it.
                self.commit(f"plant {secret}")
                self.assert_found(path, secret)

    def test_given_a_secret_that_a_later_commit_removes_when_checked_then_it_is_still_found(self):
        self.write("gone.txt", self.line)
        self.commit("plant")
        (self.root / "gone.txt").unlink()
        self.commit("remove")
        self.assert_found("gone.txt")

    def test_given_a_secret_that_only_a_merge_adds_when_checked_then_it_is_found(self):
        self.git(self.root, "checkout", "-q", "-b", "side")
        self.write("side.txt", "side\n")
        self.commit("side")
        self.git(self.root, "checkout", "-q", "-")
        self.git(self.root, "-c", "user.name=Test", "-c", "user.email=", "merge", "-q", "--no-ff", "--no-commit", "side")
        self.write("merged.txt", self.line)
        self.commit("merge")
        self.assert_found("merged.txt")

    def test_given_a_secret_in_a_file_git_calls_binary_when_checked_then_it_is_found(self):
        self.write("binary.dat", f"\0\n{self.line}")
        self.commit("plant")
        self.assert_found("binary.dat")

    def test_given_a_secret_that_the_checkout_excuses_when_checked_then_it_is_found(self):
        self.write("excused.txt", self.line.replace("\n", " # gitleaks:allow\n"))
        self.write(".gitleaks.toml", "[allowlist]\npaths = ['.*']\n")
        self.commit("plant")
        _, commit = run(["git", "rev-parse", "HEAD"], self.root)
        self.write(".gitleaksignore", f"{commit.strip()}:excused.txt:github-pat:1\n")
        self.assert_found("excused.txt")

    def test_given_an_entry_in_the_gates_own_rules_when_checked_then_only_that_excuses_it(self):
        self.write("known.txt", self.line)
        self.commit("plant")
        rules = self.root / "development/gate/secret-rules.toml"
        rules.write_text(f"{rules.read_text()}\n[[allowlists]]\npaths = ['^known\\.txt$']\n")
        self.assert_passes("secrets")
        self.write("other.txt", self.line)
        self.commit("plant another")
        self.assertNotIn("known.txt", self.assert_found("other.txt"))

    def test_given_a_linked_worktree_when_checked_then_its_own_commits_are_read(self):
        self.git(self.root, "worktree", "add", "-q", "-b", "other", "../linked")
        self.root = self.outside / "linked"
        self.write("linked.txt", self.line)
        self.commit("plant")
        self.assert_found("linked.txt")

    def test_given_a_shallow_checkout_when_checked_then_it_fails_and_says_what_to_run(self):
        self.commit("second")
        self.git(self.outside, "clone", "-q", "--depth", "1", f"file://{self.root}", "shallow")
        self.root = self.outside / "shallow"
        self.assert_refused("secrets", "git fetch --unshallow")

    def test_given_a_git_that_fails_when_checked_then_the_scan_does_not_pass(self):
        _, real = run(["sh", "-c", "command -v git"], self.root)
        real = real.strip()
        for name, broken in {
            "with an error": "echo broken >&2; exit 128",
            "silently": "exit 1",
            "killed": "kill -9 $$",
            "halfway": f'{real} "$@" | head -c 100; exit 1',
        }.items():
            with self.subTest(name):
                self.write("../bin/git", f'#!/bin/sh\ncase "$*" in *log*) {broken};; esac\nexec {real} "$@"\n')
                (self.outside / "bin/git").chmod(0o755)
                self.assert_refused("secrets", "did not finish", PATH=f"{self.outside}/bin:{PATH}")


PATH = "/opt/cargo/bin:/usr/local/bin:/usr/bin:/bin"

if __name__ == "__main__":
    unittest.main()
