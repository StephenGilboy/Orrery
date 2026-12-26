"""A story gets a folder and a branch of its own, or nothing at all."""
import os
import shutil
import signal
import subprocess
import time
import unittest

from support import BRANCH, ROOT, SCRIPT, STORIES, WorktreeCase

NO_ID = "is not a story id"
NO_NAME = "is not a name for a branch"
USAGE = "usage: new-worktree.sh <ID> [--branch NAME]"


class Security(WorktreeCase):
    def test_given_text_that_is_not_a_story_id_when_called_then_nothing_is_run_or_made(self):
        ids = (
            "CORE-0002;touch pwned", "$(touch pwned)", "`touch pwned`", "CORE-0002 ", " CORE-0002", "CORE-0002\n", "\nCORE-0002",
            "CORE-0002\nx", "../CORE-0002", "CORE-0002/../x", "core-0002", "CORE-002", "CORE-00022", "CORE", "0002", "-CORE-0002",
            "--help", "*", "CORE-????", "", "ÇORE-0002",
        )
        self.assert_each_refused([(text,) for text in ids], NO_ID)

    def test_given_text_that_a_terminal_would_act_on_when_refused_then_it_is_shown_escaped(self):
        for args in (("\x1b[2Jx",), ("CORE-0002", "--branch", "\x1b[2Jx")):
            with self.subTest(args):
                code, _, err = self.call(*args)
                self.assertEqual(code, 1)
                self.assertNotIn("\x1b", err)
                self.assertIn("E[2Jx", err)

    def test_given_an_odd_branch_name_when_called_then_nothing_is_run_or_made(self):
        names = (
            "a;touch pwned", "$(touch pwned)", "a$b", "a'b", 'a"b', "a b", "a\nb", "a\n", "a\\b", "a*", "a?", "a[b]", "a~1", "a^", "a:b",
            "é", "-x", "--force", "", "/abs", "a/", "a//b", "..", "../out", "a/../../out", "a/..", "a..b", ".a", "a/.b", "a.", "a.lock",
            "a.lock/b", "@", "@{-1}", "a@{1}",
        )
        self.assert_each_refused([("CORE-0002", "--branch", name) for name in names], NO_NAME)

    def test_given_a_name_that_git_could_take_for_something_else_when_called_then_it_is_refused(self):
        names = (
            "origin", "origin/main", "Origin/x", "refs/heads/x", "refs", "heads/x", "tags/x", "remotes/origin/x",
            "HEAD", "head", "FETCH_HEAD", "ORIG_HEAD", "a" * 40, "0123456789ABCDEFabcd" * 2, "b" * 64,
        )
        self.assert_each_refused([("CORE-0002", "--branch", name) for name in names], NO_NAME)
        self.git(self.clone, "tag", "v1")
        self.assert_refused("CORE-0002", "--branch", "v1", why="v1 is the name of a tag")

    def test_given_a_name_that_only_looks_like_one_of_those_when_called_then_the_folder_is_made(self):
        for name in ("claude/origin", "originals", "fix/head", "overhead", "a" * 39, "Claude/a_b.c-1"):
            with self.subTest(name):
                self.assert_made(self.call("CORE-0002", "--branch", name), branch=name)

    def test_given_a_story_with_an_odd_branch_when_called_then_nothing_is_run_or_made(self):
        for branch in ("$(touch pwned)", "../../out", "a;b", "origin/main"):
            self.push_story("CORE-0004-odd", f'---\nid: CORE-0004\nbranch: "{branch}"\n---\n')
            with self.subTest(branch):
                self.assert_refused("CORE-0004", why=NO_NAME)

    def test_given_a_link_on_the_way_to_the_folder_when_called_then_nothing_is_made_where_it_leads(self):
        elsewhere = self.top / "elsewhere"
        elsewhere.mkdir()
        for link in (self.clone / ".worktrees", self.worktree.parent):
            link.parent.mkdir(exist_ok=True)
            link.symlink_to(elsewhere)
            with self.subTest(link):
                self.assert_refused("CORE-0002", why=f"{link} is in the way")
            link.unlink()

    def test_given_a_link_at_the_folder_when_called_then_it_is_refused(self):
        self.worktree.parent.mkdir(parents=True)
        self.worktree.symlink_to(self.top / "nowhere")
        self.assert_refused("CORE-0002", why=f"{self.worktree} already exists")


class Made(WorktreeCase):
    def test_given_a_story_when_called_then_its_folder_is_made_on_its_branch(self):
        self.assert_made(self.call("CORE-0002"))

    def test_given_main_moved_on_origin_when_called_then_the_branch_starts_there(self):
        known = self.git(self.clone, "rev-parse", "origin/main")
        newest = self.move_main()
        self.assert_made(self.call("CORE-0003"), branch="story/CORE-0003-later", at=newest)
        self.assertEqual(self.git(self.clone, "rev-parse", "origin/main"), known)
        self.assertFalse((self.clone / ".git/FETCH_HEAD").exists())

    def test_given_a_branch_name_when_called_then_it_is_used_and_the_storys_is_not(self):
        self.assert_made(self.call("CORE-0002", "--branch", "claude/one"), branch="claude/one")
        self.assert_made(self.call("--branch", "claude/two", "CORE-0002"), branch="claude/two")
        self.assertEqual(self.git(self.clone, "branch", "--list", BRANCH), "")

    def test_given_a_new_folder_when_its_branch_is_looked_at_then_it_has_no_upstream(self):
        self.git(self.clone, "config", "branch.autoSetupMerge", "always")
        self.assert_made(self.call("CORE-0002"))
        self.assertEqual(self.git(self.clone, "for-each-ref", "--format=%(upstream)", f"refs/heads/{BRANCH}"), "")

    def test_given_another_branch_on_origin_ends_in_the_same_words_when_called_then_it_does_not_count(self):
        self.git(self.clone, "checkout", "-q", "-b", "side")
        self.git(self.clone, "commit", "-q", "--allow-empty", "-m", "side")
        self.git(self.clone, "push", "-q", "origin", "side:refs/heads/a/refs/heads/main", f"side:refs/heads/a/refs/heads/{BRANCH}")
        self.assert_made(self.call("CORE-0002"))

    def test_given_files_named_nearly_like_the_story_when_called_then_the_right_one_is_read(self):
        self.push_story("XCORE-0002-other")
        (self.clone / STORIES / "CORE-0002-layout.md.txt").write_text("Text.\n")
        (self.clone / STORIES / "CORE-0002").write_text("Text.\n")
        self.push_story("CORE-0003-later")
        self.assert_made(self.call("CORE-0002"))

    def test_given_a_worktree_whose_name_goes_on_when_called_then_it_is_not_in_the_way(self):
        self.call("CORE-0002", "--branch", "claude/one")
        self.assert_made(self.call("CORE-0002", "--branch", "claude/on"), branch="claude/on")

    def test_given_a_new_folder_when_the_main_checkout_is_looked_at_then_git_does_not_list_it(self):
        self.call("CORE-0002")
        self.assertEqual(self.git(self.clone, "status", "--porcelain"), "")

    def test_given_this_repository_when_git_is_asked_then_only_its_own_worktrees_folder_is_ignored(self):
        lines = (ROOT / ".gitignore").read_text().splitlines()
        self.assertIn("/.worktrees/", lines)


class Where(WorktreeCase):
    def test_given_a_call_from_another_repository_with_the_same_story_when_called_then_only_its_own_is_changed(self):
        _, other = self.repository("theirs")
        for name, env in {"claude/a": {}, "claude/b": {"GIT_DIR": str(other / ".git"), "GIT_WORK_TREE": str(other)}}.items():
            with self.subTest(env):
                before = self.state(other)[:4]
                self.assert_made(self.call("CORE-0002", "--branch", name, cwd=other, env=env), branch=name)
                self.assertEqual(self.state(other)[:4], before)

    def test_given_a_call_from_inside_a_worktree_when_called_then_the_folder_is_in_the_main_checkout(self):
        self.call("CORE-0002")
        result = self.call("CORE-0002", "--branch", "claude/next", cwd=self.worktree, clone=self.worktree)
        self.assert_made(result, branch="claude/next")

    def test_given_a_relative_path_and_cdpath_when_called_then_it_still_finds_its_repository(self):
        done = subprocess.run(
            [SCRIPT, "CORE-0002"], cwd=self.clone, env=self.env | {"CDPATH": f"{self.top}:."}, capture_output=True, text=True
        )
        self.assert_made((done.returncode, done.stdout, done.stderr))

    def test_given_settings_for_git_from_the_caller_when_called_then_git_has_them(self):
        """A container can pass git its proxy or its credentials in this way."""
        self.git(self.clone, "remote", "set-url", "origin", "nowhere:ours.git")
        key = f"url.{self.top}/.insteadOf"
        for name, settings in {
            "claude/a": {"GIT_CONFIG_COUNT": "1", "GIT_CONFIG_KEY_0": key, "GIT_CONFIG_VALUE_0": "nowhere:"},
            "claude/b": {"GIT_CONFIG_PARAMETERS": f"'{key}'='nowhere:'"},
        }.items():
            with self.subTest(settings):
                self.assert_made(self.call("CORE-0002", "--branch", name, env=settings), branch=name)


class Refused(WorktreeCase):
    def test_given_arguments_of_another_form_when_called_then_it_says_how_to_call_it(self):
        calls = [(), ("--branch", "a"), ("CORE-0002", "CORE-0002"), ("CORE-0002", "--branch"), ("CORE-0002", "--branch", "a", "--branch", "b")]
        self.assert_each_refused(calls, USAGE)

    def test_given_an_id_without_a_story_when_called_then_it_is_refused(self):
        self.assert_refused("CORE-0009", why="main has no story CORE-0009")

    def test_given_a_story_that_is_not_on_main_when_called_then_it_is_refused(self):
        self.git(self.clone, "checkout", "-q", "-b", "local")
        shutil.copy(self.clone / STORIES / "CORE-0002-layout.md", self.clone / STORIES / "CORE-0005-new.md")
        self.git(self.clone, "add", "-A")
        self.git(self.clone, "commit", "-q", "-m", "local")
        self.assert_refused("CORE-0005", why="main has no story CORE-0005")

    def test_given_two_stories_with_one_id_when_called_then_it_is_refused(self):
        self.push_story("CORE-0002-twice")
        self.assert_refused("CORE-0002", why="main has more than one story CORE-0002")

    def test_given_a_story_without_a_readable_branch_when_called_then_it_says_which(self):
        for text, why in {
            "---\nid: CORE-0006\n---\n": NO_NAME,
            "---\nid: CORE-0006\nbranch: [a, b]\n---\n": NO_NAME,
            "No front matter.\n": f"{STORIES}/CORE-0006-odd.md: line 1:",
        }.items():
            self.push_story("CORE-0006-odd", text)
            with self.subTest(text):
                self.assert_refused("CORE-0006", why=why)

    def test_given_the_branch_exists_when_called_then_it_is_refused(self):
        self.git(self.clone, "branch", BRANCH)
        self.assert_refused("CORE-0002", why=f"the branch {BRANCH} already exists")

    def test_given_the_branch_is_only_on_origin_when_called_then_it_is_refused(self):
        self.git(self.clone, "push", "-q", "origin", f"main:refs/heads/{BRANCH}")
        self.git(self.clone, "update-ref", "-d", f"refs/remotes/origin/{BRANCH}")
        self.assert_refused("CORE-0002", why=f"the branch {BRANCH} already exists on origin")

    def test_given_the_branch_is_only_on_origin_when_its_advice_is_followed_from_elsewhere_then_the_folder_is_in_the_main_checkout(self):
        self.git(self.clone, "push", "-q", "origin", f"main:refs/heads/{BRANCH}")
        advice = self.call("CORE-0002")[2].split("To carry on with it: ")[1]
        subprocess.run(["bash", "-c", advice], cwd=self.top, env=self.env, check=True, capture_output=True)
        self.assert_made((0, f"{self.worktree}\n", ""))

    def test_given_something_at_the_folder_when_called_then_it_is_refused(self):
        self.worktree.mkdir(parents=True)
        self.assert_refused("CORE-0002", why=f"{self.worktree} already exists")
        self.worktree.rmdir()
        self.worktree.write_text("mine")
        self.assert_refused("CORE-0002", why=f"{self.worktree} already exists")

    def test_given_a_file_where_a_folder_must_be_when_called_then_it_is_refused(self):
        (self.clone / ".worktrees").write_text("mine")
        self.assert_refused("CORE-0002", why=f"{self.clone}/.worktrees is in the way")

    def test_given_a_name_inside_another_worktree_when_called_then_it_is_refused(self):
        self.call("CORE-0002")
        self.git(self.worktree, "checkout", "-q", "-b", "renamed")
        self.git(self.clone, "branch", "-q", "-D", BRANCH)
        self.assert_refused("CORE-0002", "--branch", f"{BRANCH}/more", why=f"{self.worktree} is in the way")

    def test_given_a_branch_named_like_a_folder_of_the_new_one_when_called_then_it_is_refused(self):
        self.assert_refused("CORE-0002", "--branch", "main/more", why="the branch main/more can't be made")

    def test_given_a_folder_that_is_gone_but_on_record_when_called_then_no_record_is_touched(self):
        self.call("CORE-0002")
        self.call("CORE-0002", "--branch", "claude/other")
        self.git(self.worktree, "checkout", "-q", "-b", "renamed")
        self.git(self.clone, "branch", "-q", "-D", BRANCH)
        shutil.rmtree(self.clone / ".worktrees")
        self.assert_refused("CORE-0002", why=f"git worktree remove '{self.worktree}'")


class TakenBack(WorktreeCase):
    def test_given_origin_does_not_answer_when_called_then_nothing_is_made(self):
        self.origin.rename(self.top / "gone")
        self.assert_refused("CORE-0002", why="main can't be fetched")

    def test_given_origin_has_no_main_when_called_then_nothing_is_made(self):
        self.git(self.origin, "branch", "-m", "main", "trunk")
        self.assert_refused("CORE-0002", why="main can't be fetched")

    def test_given_the_fetch_fails_when_called_then_nothing_is_made(self):
        self.assert_refused("CORE-0002", why="main can't be fetched", env=self.fake_git('*fetch*', before="exit 1"))

    def test_given_main_did_not_come_with_the_fetch_when_called_then_nothing_is_made(self):
        self.move_main()
        self.assert_refused("CORE-0002", why="main can't be fetched", env=self.fake_git('*fetch*', before="exit 0"))

    def test_given_origin_stops_answering_after_the_fetch_when_called_then_nothing_is_made(self):
        env = self.fake_git(f'*ls-remote*{BRANCH}', before="exit 1")
        self.assert_refused("CORE-0002", why="origin can't be asked for its branches", env=env)

    def test_given_git_fails_when_the_files_are_written_then_all_is_taken_back(self):
        self.hook("exit 3")
        self.assert_refused("CORE-0002", why="the worktree can't be made")

    def test_given_folders_that_were_there_when_git_fails_then_they_stay(self):
        self.hook("exit 3")
        (self.clone / ".worktrees").mkdir()
        self.assert_refused("CORE-0002", why="the worktree can't be made")
        self.assertTrue((self.clone / ".worktrees").is_dir())
        (self.clone / ".worktrees/story").mkdir()
        self.assert_refused("CORE-0002", why="the worktree can't be made")

    def test_given_the_folder_cannot_be_printed_when_called_then_all_is_taken_back(self):
        before = self.state()
        closed = ["bash", "-c", '"$@" >&-', "bash", *self.command("CORE-0002")]
        done = subprocess.run(closed, env=self.env, capture_output=True)
        self.assertEqual(done.returncode, 1)
        self.assertEqual(self.state(), before)

    def test_given_git_removes_the_folder_itself_when_it_fails_then_nothing_is_said_to_be_left(self):
        (self.clone / ".gitattributes").write_text("*.md filter=broken\n")
        self.push_story("CORE-0003-later")
        self.git(self.clone, "config", "filter.broken.smudge", "exit 3")
        self.git(self.clone, "config", "filter.broken.required", "true")
        before = self.state()
        code, out, err = self.call("CORE-0002")
        self.assertEqual((code, out), (1, ""))
        self.assertIn("the worktree can't be made", err)
        self.assertNotIn("is left", err)
        self.assertEqual(self.state(), before)

    def test_given_someone_commits_on_the_new_branch_when_git_fails_then_the_commit_is_kept(self):
        self.hook("git -c user.name=Test -c user.email=test@example.invalid commit -q --allow-empty -m kept; exit 3")
        code, out, err = self.call("CORE-0002")
        self.assertEqual((code, out), (1, ""))
        self.assertIn(f"the branch {BRANCH} is left", err)
        self.assertEqual(self.git(self.clone, "log", "-1", "--format=%s", BRANCH), "kept")
        self.assertFalse((self.clone / ".worktrees").exists())

    def test_given_someone_puts_a_file_in_the_new_folder_when_git_fails_then_the_file_is_kept(self):
        mine = self.worktree / "mine"
        code, out, err = self.call("CORE-0002", env=self.fake_git("*'worktree add'*", before=f"touch '{mine}'"))
        self.assertEqual((code, out), (1, ""))
        self.assertIn(f"{self.worktree} is left", err)
        self.assertTrue(mine.exists())
        self.assertEqual(self.git(self.clone, "branch", "--list", BRANCH), "")

    def test_given_git_is_killed_when_the_files_are_written_then_all_is_taken_back(self):
        env = self.fake_git("*'worktree add'*", after=f"git worktree lock '{self.worktree}'; kill -9 $$")
        self.assert_refused("CORE-0002", why="the worktree can't be made", env=env)

    def test_given_an_interruption_when_the_files_are_written_then_all_is_taken_back(self):
        """From the keyboard it reaches the script and git, and from another program only the script."""
        started = self.top / "bin/started"
        started.parent.mkdir()
        self.hook(f"touch '{started}'; sleep 1")
        for name, stop in {
            "keyboard": lambda p: os.killpg(p.pid, signal.SIGINT),
            "program": lambda p: p.terminate(),
            "closed terminal": lambda p: p.send_signal(signal.SIGHUP),
        }.items():
            with self.subTest(name):
                before = self.state()
                call = subprocess.Popen(
                    self.command("CORE-0002"), env=self.env, start_new_session=True,
                    stdout=subprocess.PIPE, stderr=subprocess.PIPE, text=True,
                )
                while not started.exists() and call.poll() is None:
                    time.sleep(0.01)
                stop(call)
                out, err = call.communicate(timeout=60)
                self.assertEqual((call.returncode, out), (1, ""), err)
                self.assertNotIn("is left", err)
                self.assertEqual(self.state(), before)
                started.unlink()


class AtOnce(WorktreeCase):
    def together(self, *calls):
        """The results of these calls, all started before the first is waited for."""
        started = [
            subprocess.Popen(self.command(*args), env=self.env, stdout=subprocess.PIPE, stderr=subprocess.PIPE, text=True)
            for args in calls
        ]
        return [(call.returncode, out, err) for call in started for out, err in [call.communicate(timeout=60)]]

    def test_given_two_stories_and_a_newer_main_when_called_at_once_then_both_are_made(self):
        newest = self.move_main()
        first, second = self.together(("CORE-0002",), ("CORE-0003",))
        self.assert_made(first, at=newest)
        self.assert_made(second, branch="story/CORE-0003-later", at=newest)

    def test_given_one_story_twice_when_called_at_once_then_one_is_made_and_stays_whole(self):
        results = sorted(self.together(("CORE-0002",), ("CORE-0002",)))
        self.assert_made(results[0])
        self.assertEqual(results[1][:2], (1, ""))

    def test_given_the_folder_appears_after_the_checks_when_called_then_it_is_left_alone(self):
        mine = self.worktree / "mine"
        env = self.fake_git(f"*ls-remote*{BRANCH}", after=f"mkdir -p '{self.worktree}'; touch '{mine}'")
        code, out, err = self.call("CORE-0002", env=env)
        self.assertEqual((code, out), (1, ""))
        self.assertIn(f"{self.worktree} can't be made", err)
        self.assertTrue(mine.exists())
        self.assertEqual(self.git(self.clone, "branch", "--list", BRANCH), "")

    def test_given_the_branch_appears_after_the_checks_when_called_then_it_is_left_alone(self):
        env = self.fake_git(f"*ls-remote*{BRANCH}", after=f"cd '{self.clone}' && git branch {BRANCH} main")
        code, out, err = self.call("CORE-0002", env=env)
        self.assertEqual((code, out), (1, ""))
        self.assertIn(f"the branch {BRANCH} can't be made", err)
        self.assertNotEqual(self.git(self.clone, "branch", "--list", BRANCH), "")
        self.assertFalse((self.clone / ".worktrees").exists())


if __name__ == "__main__":
    unittest.main()
