"""What the lint refuses in the fields of a story, and in what a story refers to."""
import re
import unittest

from support import BEGIN, END, LAYOUT, LINT, MODEL, OURS, READINESS, ROOT, STEPHENS, STORIES, WINDOW, BacklogCase, story

EPICS = "APP, CORE, GIT, IDX, MCP, PLAT, STO, SVC"


class Fields(BacklogCase):
    def test_given_a_backlog_without_a_fault_then_it_is_clean(self):
        self.assert_clean()

    def test_given_the_backlog_as_it_is_then_it_is_clean(self):
        self.assertEqual(self.lint(root=ROOT), (0, [], ""))

    def test_the_template_and_the_lint_name_the_same_fields_and_values(self):
        template = (ROOT / "development/backlog/STORY-TEMPLATE.md").read_text().split("---\n")[1]
        script = LINT.read_text()

        def listed(name):
            return set(re.findall(r'"([^"]+)"', re.search(rf"^{name} = \((.*?)\)$", script, re.M | re.S).group(1)))

        def offered(field):
            return set(re.search(rf"^{field}: <(.*)>$", template, re.M).group(1).split(" | "))

        self.assertEqual(listed("REQUIRED") | {"security"}, set(re.findall(r"^([a-z_]+):", template, re.M)))
        self.assertEqual(listed("OPTIONAL"), {"security", "status"})
        self.assertEqual(listed("EPICS"), offered("epic"))
        self.assertEqual(listed("TYPES"), offered("type"))
        self.assertEqual(listed("TIERS"), offered("model_tier"))
        crates = {path.name for path in (ROOT / "crates").iterdir() if path.is_dir()}
        self.assertEqual(listed("CONTEXTS"), crates | {"Platform"})

    def test_given_a_story_without_a_field_then_the_file_and_the_field_are_named(self):
        for field in (
            "id", "context", "epic", "title", "type", "wave", "branch", "model_tier",
            "paths", "depends_on", "decisions", "blocked_by_oq", "acceptance", "tasks",
        ):
            with self.subTest(field):
                self.story(WINDOW, **{field: None})
                self.assert_found(f"{WINDOW}: {field} is missing")

    def test_given_an_unknown_field_then_it_is_named(self):
        self.story(WINDOW, secuirty="[a]")
        self.assert_found(f"{WINDOW}: secuirty is not a field of a story")

    def test_given_a_value_outside_its_list_then_the_field_and_the_list_are_named(self):
        contexts = "Platform, app, core, git, index, mcp, service, store"
        for field, value, allowed in (
            ("context", "ui", contexts),
            ("context", "platform", contexts),
            ("type", "edge", "domain, platform, security, shell, spike"),
            ("model_tier", "low", "mid, top"),
            ("model_tier", "[mid]", "mid, top"),
        ):
            with self.subTest(field, value=value):
                self.story(WINDOW, **{field: value})
                self.assert_found(f"{WINDOW}: {field} is one of {allowed}")

    def test_given_an_epic_that_is_not_one_of_the_eight_then_the_eight_are_named(self):
        self.story(WINDOW, epic="UI")
        self.assert_found(f"{WINDOW}: epic is one of {EPICS}", f"{WINDOW}: id is the epic and four digits, like CORE-0001")

    def test_given_a_value_of_the_wrong_form_then_the_form_is_told(self):
        filled = "is a list with something in it"
        for field, value, words in (
            ("title", '""', "title is empty or a list"),
            ("title", "[a]", "title is empty or a list"),
            ("wave", "two", "wave is a whole number"),
            ("wave", "2 or 3", "wave is a whole number"),
            ("wave", "[1]", "wave is a whole number"),
            ("wave", "²", "wave is a whole number"),
            ("wave", '""', "wave is a whole number"),
            ("branch", "story/APP-0001-other", "branch is story/APP-0001-window, as the file is named"),
            ("paths", "[]", f"paths {filled}"),
            ("paths", "a.rs", f"paths {filled}"),
            ("acceptance", "[]", f"acceptance {filled}"),
            ("acceptance", '\n  - It works\n  - ""', f"acceptance {filled}"),
            ("tasks", "[]", f"tasks {filled}"),
            ("security", "[]", f"security {filled}"),
            ("depends_on", "CORE-0001", "depends_on is a list of ids like CORE-0001, or []"),
            ("depends_on", "[CORE-00012]", "depends_on is a list of ids like CORE-0001, or []"),
            ("depends_on", "[CORE-1]", "depends_on is a list of ids like CORE-0001, or []"),
            ("decisions", "D-01", "decisions is a list of numbers like D-07, or []"),
            ("decisions", "[D-01, 10]", "decisions is a list of numbers like D-07, or []"),
            ("blocked_by_oq", "[6]", "blocked_by_oq is []: a chunk that waits for an open question gets no stories yet"),
            ("blocked_by_oq", "none", "blocked_by_oq is []: a chunk that waits for an open question gets no stories yet"),
        ):
            with self.subTest(field, value=value):
                self.story(WINDOW, **{field: value})
                self.assert_found(f"{WINDOW}: {words}")

    def test_given_security_lines_then_they_are_allowed(self):
        self.story(WINDOW, title="The window", wave="10", depends_on="[CORE-0001, CORE-0002]", security='\n  - "Given a, then b"')
        self.assert_clean()

    def test_given_a_status_other_than_the_one_spelling_then_it_is_refused(self):
        for value in ("started", '"done"', "Done", "[done]"):
            with self.subTest(value):
                self.story(WINDOW, status=value)
                self.assert_found(f"{WINDOW}: status is left out, or the line is exactly status: done")

    def test_given_an_id_that_is_not_the_files_then_it_is_named(self):
        self.story(WINDOW, id="APP-0002")
        self.assert_found(f"{WINDOW}: the file of APP-0002 is named APP-0002-<slug>.md")

    def test_given_an_id_of_another_form_then_the_form_is_told(self):
        for value in ("APP-1", "CORE-0009", "APP-00001", "[APP-0001]"):
            with self.subTest(value):
                self.story(WINDOW, id=value)
                self.assert_found(f"{WINDOW}: id is the epic and four digits, like CORE-0001")

    def test_given_a_file_with_no_slug_then_its_name_is_refused(self):
        for name in ("APP-0002", "APP-0002-", "APP-0002-Second", "APP-0002-a--b", "APP-0002-a.md"):
            with self.subTest(name):
                path = f"{STORIES}/{name}.md"
                self.write(path, story("APP-0002-x", branch=f"story/{name}"))
                self.assert_found(f"{path}: the file of APP-0002 is named APP-0002-<slug>.md")
                (self.root / path).unlink()

    def test_given_two_faults_in_a_story_then_both_are_named(self):
        self.story(WINDOW, type="edge", tasks=None)
        self.assert_found(f"{WINDOW}: tasks is missing", f"{WINDOW}: type is one of domain, platform, security, shell, spike")


    def test_given_a_title_that_holds_a_marker_of_the_table_then_it_is_refused(self):
        for marker in (BEGIN, END):
            with self.subTest(marker):
                self.story(WINDOW, title=f'"The {marker} window"')
                self.assert_found(f"{WINDOW}: title holds a marker of the readiness table")

    def test_given_an_entry_of_paths_that_is_no_file_or_folder_then_it_is_named(self):
        for entry in ("a/*.rs", "a/**/b.rs", "**", "/a.rs", "a/../b.rs"):
            with self.subTest(entry):
                self.story(WINDOW, paths=f'\n  - "crates/app/**"\n  - docs/\n  - "{entry}"')
                self.assert_found(f"{WINDOW}: paths names '{entry}', and an entry is a file or a folder, folder/**")


class References(BacklogCase):
    def test_given_an_id_twice_in_depends_on_then_it_is_named_once(self):
        for depends_on in ("[CORE-0001, CORE-0001]", "[CORE-0001, CORE-0002, CORE-0001, CORE-0001]"):
            with self.subTest(depends_on):
                self.story(WINDOW, depends_on=depends_on)
                self.assert_found(f"{WINDOW}: depends_on names CORE-0001 twice")

    def test_given_a_dependency_on_no_story_then_it_is_named(self):
        self.story(WINDOW, depends_on="[CORE-0001, GIT-0009]")
        self.assert_found(f"{WINDOW}: depends_on names GIT-0009, and there is no such story")

    def test_given_two_stories_with_one_id_then_both_are_named(self):
        other = f"{STORIES}/APP-0001-another.md"
        self.story(other)
        self.assert_found(f"{other}: APP-0001 is the id of another story too", f"{WINDOW}: APP-0001 is the id of another story too")

    def test_given_a_decision_without_a_file_then_it_is_named(self):
        self.story(WINDOW, decisions="[D-01, D-100, D-10]")
        self.assert_found(f"{WINDOW}: decisions names D-100, and no file has that number")

    def test_given_a_number_used_by_two_files_then_both_are_named(self):
        for folder in (OURS, STEPHENS):
            with self.subTest(folder):
                path = f"{folder}/D-0010-another.md"
                self.write(path, "### D-10 Another [ENGINEERING 2026-12-24]\n")
                words = "D-10 is the number of another file too"
                self.assert_found(*sorted((f"{path}: {words}", f"{OURS}/D-0010-one-crate.md: {words}")))
                (self.root / path).unlink()

    def test_given_a_heading_that_is_not_the_names_number_then_the_file_is_named(self):
        path = f"{OURS}/D-0011-new.md"
        for text in ("### D-10 New [E]\n", "No heading\n", "### D-11 New [E]\n\n### D-12 Newer [E]\n", "Text\n### D-110 New\n", "See ### D-11 New\n"):
            with self.subTest(text):
                self.write(path, text)
                self.assert_found(f"{path}: its one heading of the form ### D-nn is D-11, as the file is named")

    def test_given_a_decision_file_with_another_name_then_the_form_is_told(self):
        for name in ("D-11-new.md", "D-0011.md", "notes.md", "D-0011-New.md", "D-0011-new.md.md"):
            with self.subTest(name):
                self.write(f"{OURS}/{name}", "### D-11 New [E]\n")
                self.assert_found(f"{OURS}/{name}: a decision's file is named D-<four digits>-<slug>.md")
                (self.root / OURS / name).unlink()

    def test_given_other_files_beside_them_then_they_are_passed_over(self):
        for folder in (OURS, STEPHENS, STORIES):
            self.write(f"{folder}/.DS_Store", b"\xff\x00")
        self.assert_clean()

    def test_given_two_ways_to_one_story_then_it_is_no_loop(self):
        self.assert_clean()

    def test_given_a_loop_then_its_stories_are_named_in_order(self):
        self.story(MODEL, depends_on="[APP-0001]")
        self.story(WINDOW, depends_on="[CORE-0002]")
        self.assert_found(f"{WINDOW}: a loop, each depends on the next: APP-0001, CORE-0002, CORE-0001, APP-0001")

    def test_given_a_story_that_depends_on_itself_then_it_is_a_loop(self):
        self.story(WINDOW, depends_on="[CORE-0001, APP-0001]")
        self.assert_found(f"{WINDOW}: a loop, each depends on the next: APP-0001, APP-0001")

    def test_given_a_loop_that_is_entered_from_outside_then_it_is_named_from_its_smallest_id(self):
        self.story(MODEL, depends_on="[CORE-0002]")
        self.story(WINDOW, depends_on="[CORE-0002]")
        self.assert_found(f"{MODEL}: a loop, each depends on the next: CORE-0001, CORE-0002, CORE-0001")

    def test_given_two_loops_apart_then_both_are_named(self):
        self.story(MODEL, depends_on="[CORE-0002]")
        self.story(WINDOW, depends_on="[APP-0001]")
        self.assert_found(
            f"{WINDOW}: a loop, each depends on the next: APP-0001, APP-0001",
            f"{MODEL}: a loop, each depends on the next: CORE-0001, CORE-0002, CORE-0001",
        )

    def test_given_two_loops_through_one_story_by_other_links_then_both_are_named(self):
        self.story(MODEL, depends_on="[APP-0001]")
        self.story(LAYOUT, depends_on="[APP-0001]")
        self.assert_found(*(f"{WINDOW}: a loop, each depends on the next: APP-0001, {other}, APP-0001" for other in ("CORE-0001", "CORE-0002")))

    def test_given_two_loops_with_a_common_link_then_the_second_shows_when_the_first_is_mended(self):
        self.story(WINDOW, depends_on="[CORE-0001]")
        self.story(MODEL, depends_on="[APP-0001, CORE-0002]")
        self.story(LAYOUT, depends_on="[APP-0001]")
        code, first, _ = self.lint()
        self.assertEqual((code, len(first)), (1, 1), first)
        long = "CORE-0002" in first[0]
        self.story(MODEL, depends_on="[APP-0001]" if long else "[CORE-0002]")
        code, second, _ = self.lint()
        self.assertEqual((code, len(second)), (1, 1), second)
        both = [f"{WINDOW}: a loop, each depends on the next: APP-0001, CORE-0001, {rest}APP-0001" for rest in ("", "CORE-0002, ")]
        self.assertEqual(sorted([*first, *second]), sorted(both))


class Unreadable(BacklogCase):
    def test_given_files_that_cant_be_read_then_each_is_named_and_the_others_are_still_checked(self):
        self.write(MODEL, story("CORE-0001-model").encode().replace(b"A title", b"caf\xe9"))
        self.write(LAYOUT, story("CORE-0002-layout").replace("wave: 1", "wave 1"))
        self.story(WINDOW, wave="two", depends_on="[CORE-0001, CORE-0002]")
        self.assert_found(
            f"{WINDOW}: wave is a whole number",
            f"{MODEL}: line 5: not UTF-8",
            f"{LAYOUT}: line 7: expected key: value, or key: with lines of the form '  - item' below",
        )

    def test_given_a_story_that_also_has_a_wrong_name_then_the_ones_that_need_it_are_not_at_fault(self):
        path = f"{STORIES}/CORE-0001-The-Model.md"
        (self.root / MODEL).rename(self.root / path)
        self.assert_found(
            f"{path}: branch is story/CORE-0001-The-Model, as the file is named",
            f"{path}: the file of CORE-0001 is named CORE-0001-<slug>.md",
        )
        self.write(path, "no front matter")
        self.assert_found(f"{path}: line 1: front matter stands between a first line --- and another line ---")

    def test_given_a_decision_that_is_not_utf8_then_it_is_named_and_still_counts_as_there(self):
        path = f"{OURS}/D-0010-one-crate.md"
        self.write(path, b"### D-10 One crate\n\ncaf\xe9\n")
        self.assert_found(f"{path}: line 3: not UTF-8")

    def test_given_a_folder_with_a_storys_name_then_it_is_named(self):
        (self.root / STORIES / "APP-0002-second.md").mkdir()
        self.assert_found(f"{STORIES}/APP-0002-second.md: not a file")

    def test_given_no_story_at_all_then_that_is_a_finding(self):
        for path in (MODEL, LAYOUT, WINDOW):
            (self.root / path).unlink()
        self.assert_found(f"{STORIES}: no story here")

    def test_given_bad_usage_then_it_exits_with_2(self):
        for args, root, words in (
            (["--fix"], None, "--fix"),
            (["extra"], None, "extra"),
            ([], self.root / "nowhere", f"no {STORIES} in "),
        ):
            with self.subTest(args):
                code, out, err = self.lint(*args, root=root)
                self.assertEqual((code, out), (2, []))
                self.assertIn(words, err)


if __name__ == "__main__":
    unittest.main()
