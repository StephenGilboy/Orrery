//! Opening the Functions that a Pull request changed, and one that is asked for.

use core_rules::inside::{Inside, NotOpened, Opener};
use core_rules::model::{QualifiedName, RepoPath};
use index::inside::rust::RustOpener;

use super::*;
use crate::ask::{Asked, asked};
use crate::inside::{Opened, every, one, open, report, unlike};
use crate::missing::ADVICE;
use crate::written::{Shown, WrittenInside};

const LOANS: &str = "loans.rs";

/// What a test needs of `report`: how many opened whole, in part and not, and what is wrong.
fn counts(opened: &[Opened]) -> ([usize; 3], Vec<String>) {
    let report = report(opened);
    (report.counts, report.wrong)
}

mod every_function_that_changed {
    use super::*;

    #[test]
    fn those_that_changed_or_came_are_opened_and_counted_and_the_others_are_not() {
        let world = World::of(
            &[(LOANS, "fn a() {\n    x();\n}\nfn gone() {}\nfn same() {}\n")],
            &[(LOANS, "fn a() {\n    y();\n}\nfn same() {}\nfn came() {}\n")],
        );
        let opened = every(&world.service).unwrap();
        let ids: Vec<&str> = opened.iter().map(|one| one.id.as_str()).collect();
        assert_eq!(ids, ["loans.rs//a", "loans.rs//came"]);
        assert_eq!(counts(&opened), ([2, 0, 0], vec![]));
    }

    #[test]
    fn one_without_a_body_is_counted_and_told_and_is_not_wrong() {
        let world = World::of(
            &[(LOANS, "trait T {\n    fn a();\n}\n")],
            &[(
                LOANS,
                "trait T {\n    fn a() {\n        x();\n    }\n    fn b();\n    fn c();\n}\n",
            )],
        );
        let report = report(&every(&world.service).unwrap());
        assert_eq!((report.counts, report.wrong), ([0, 1, 2], vec![]));
        assert_eq!(
            report.told,
            [
                "loans.rs//T::a: opened in part. In the base the Function has no body",
                "loans.rs//T::b: not opened. In the head the Function has no body",
                "loans.rs//T::c: not opened. In the head the Function has no body",
            ]
        );
    }

    /// Gives this for each File with the word, and for any other what is in it.
    struct Says(&'static str, Option<NotOpened>);

    impl Opener for Says {
        fn open(
            &self,
            path: &RepoPath,
            bytes: &[u8],
            name: &QualifiedName,
        ) -> Option<Result<Inside, NotOpened>> {
            if String::from_utf8_lossy(bytes).contains(self.0) {
                return self.1.map(Err);
            }
            RustOpener.open(path, bytes, name)
        }
    }

    const NOT_UNDERSTOOD: Says = Says("word", Some(NotOpened::NotUnderstood));

    #[test]
    fn any_other_reason_is_wrong_on_either_side_and_beside_one_without_a_body() {
        let declared = "trait T {\n    fn a();\n}\n";
        let of = |body: &str| format!("trait T {{\n    fn a() {{\n        {body}();\n    }}\n}}\n");
        let (plain, word) = (of("plain"), of("word"));
        let why = "the Function's body can't be understood";
        for (base, head, counts, reason) in [
            (
                &*word,
                &*plain,
                [0, 1, 0],
                format!("opened in part. In the base {why}"),
            ),
            (
                &plain,
                &word,
                [0, 1, 0],
                format!("opened in part. In the head {why}"),
            ),
            (
                "",
                &word,
                [0, 0, 1],
                format!("not opened. In the head {why}"),
            ),
            (
                declared,
                &word,
                [0, 0, 1],
                format!("not opened. In the base the Function has no body. In the head {why}"),
            ),
            (
                &word,
                declared,
                [0, 0, 1],
                format!("not opened. In the base {why}. In the head the Function has no body"),
            ),
        ] {
            let world = World::with(&[(LOANS, base)], &[(LOANS, head)], NOT_UNDERSTOOD);
            let report = report(&every(&world.service).unwrap());
            let line = vec![format!("loans.rs//T::a: {reason}")];
            assert_eq!((report.counts, report.wrong), (counts, line.clone()));
            assert_eq!(report.told, line);
        }
    }

    #[test]
    fn an_error_is_wrong_too_and_the_check_hands_it_on() {
        let head = [(LOANS, "fn a() {\n    word();\n}\n")];
        let world = World::with(&[], &head, Says("word", None));
        let line = "loans.rs//a: not opened. there is no thread to parse the File on".to_owned();
        assert_eq!(
            counts(&every(&world.service).unwrap()),
            ([0, 0, 1], vec![line.clone()])
        );
        let written = Written {
            number: 1,
            commit: "",
            lines: &[],
            insides: &[],
        };
        assert_eq!(
            crate::check_functions(&written, &world.service),
            Ok(vec![line])
        );
    }

    /// Two are written down: one that opened whole, and one that opened in part.
    #[test]
    fn the_check_tells_the_reasons_and_the_times_and_one_that_opened_in_part_is_not_as_written() {
        const INSIDES: &[WrittenInside] = &[
            WrittenInside {
                path: LOANS,
                name: "a",
                shown: Shown::All,
                rows: &["new: cube plain [plain]"],
            },
            WrittenInside {
                path: "other.rs",
                name: "b",
                shown: Shown::All,
                rows: &["new: cube plain [plain]"],
            },
        ];
        let world = World::with(
            &[("other.rs", "fn b() {\n    word();\n}\n")],
            &[
                (LOANS, "fn a() {\n    plain();\n}\n"),
                ("other.rs", "fn b() {\n    plain();\n}\n"),
            ],
            NOT_UNDERSTOOD,
        );
        let mut opened = every(&world.service).unwrap();
        for (one, ms) in opened.iter_mut().zip([3, 9]) {
            one.took = std::time::Duration::from_millis(ms);
        }
        let written = Written {
            number: 1,
            commit: "",
            lines: &[],
            insides: INSIDES,
        };
        let (lines, found) = crate::told_of_functions(&written, &opened);
        let why =
            "other.rs//b: opened in part. In the base the Function's body can't be understood";
        let expected = [
            "Functions changed or added: 1 open whole, 1 in part, 0 don't",
            &format!("  {why}"),
            "the slowest to open: 9 ms other.rs//b",
            "3 ms loans.rs//a",
            "9 ms other.rs//b",
        ];
        assert_eq!(lines, expected);
        let isnt_there = "other.rs//b: it isn't among the Functions that opened";
        assert_eq!(found, [why, isnt_there]);
    }

    #[test]
    fn the_slowest_is_named() {
        let world = World::of(&[], &[(LOANS, "fn a() {}\nfn b() {}\nfn c() {}\n")]);
        let mut opened = every(&world.service).unwrap();
        for (one, ms) in opened.iter_mut().zip([3, 9, 5]) {
            one.took = std::time::Duration::from_millis(ms);
        }
        let report = report(&opened);
        assert_eq!(report.slowest.as_deref(), Some("9 ms loans.rs//b"));
        assert_eq!(super::report(&[]).slowest, None);
    }
}

mod what_is_written_of_a_function {
    use super::*;

    const ROWS: &[&str] = &[
        "same: takes a: A",
        "same: diamond a.ok() [ok]",
        "same:   way yes",
        "changed:     cube h [h]",
        "same:   way no",
        "new: cube k [k]",
    ];

    fn world() -> World {
        let base = "fn f(a: A) {\n    if a.ok() {\n        h(1);\n    }\n}\nfn g() {}\n";
        let head = base.replace("h(1);\n    }", "h(2);\n    }\n    k();");
        World::of(&[(LOANS, base)], &[(LOANS, &head)])
    }

    fn found(shown: Shown, rows: &'static [&'static str]) -> Vec<String> {
        let opened = every(&world().service).unwrap();
        let written = WrittenInside {
            path: LOANS,
            name: "f",
            shown,
            rows,
        };
        unlike(&written, &opened)
    }

    fn changed_inside(rows: &[&'static str]) -> Vec<&'static str> {
        let mut rows = rows.to_vec();
        rows[1] = "same, changed inside: diamond a.ok() [ok]";
        rows
    }

    #[test]
    fn the_right_rows_are_no_difference_whole_or_of_the_first_level_alone() {
        let none: [&str; 0] = [];
        assert_eq!(found(Shown::All, changed_inside(ROWS).leak()), none);
        const FLOOR: &[&str] = &[
            "same, changed inside: diamond a.ok() [ok]",
            "new: cube k [k]",
        ];
        assert_eq!(found(Shown::Floor, FLOOR), none);
    }

    #[test]
    fn a_change_that_is_not_drawn_has_to_be_written_too() {
        let base = "fn f() -> u32 {\n    1\n}\n";
        let world = World::of(&[(LOANS, base)], &[(LOANS, &base.replace('1', "2"))]);
        let written = WrittenInside {
            path: LOANS,
            name: "f",
            shown: Shown::All,
            rows: &[
                "same: gives u32",
                "changed: something that isn't drawn here",
            ],
        };
        let none: [&str; 0] = [];
        assert_eq!(unlike(&written, &every(&world.service).unwrap()), none);
    }

    #[test]
    fn a_row_that_is_missing_or_too_many_is_told_and_so_is_another_order() {
        let mut rows = changed_inside(ROWS);
        rows[3] = "same:     cube h [h]";
        assert_eq!(
            found(Shown::All, rows.clone().leak()),
            [
                r#"loans.rs//f: "same:     cube h [h]" is written, and was not found"#,
                r#"loans.rs//f: "changed:     cube h [h]" was found, and is not written"#,
            ]
        );
        let mut rows = changed_inside(ROWS);
        rows.swap(2, 4);
        assert_eq!(
            found(Shown::All, rows.leak()),
            ["loans.rs//f: the rows have another order than is written"]
        );
    }

    #[test]
    fn a_function_that_did_not_change_or_has_no_steps_is_a_difference() {
        let opened = every(&world().service).unwrap();
        let written = WrittenInside {
            path: LOANS,
            name: "g",
            shown: Shown::All,
            rows: &[],
        };
        assert_eq!(
            unlike(&written, &opened),
            ["loans.rs//g: it isn't among the Functions that opened"]
        );
        let world = World::of(&[], &[(LOANS, "trait T {\n    fn f();\n}\n")]);
        let written = WrittenInside {
            name: "T::f",
            ..written
        };
        assert_eq!(
            unlike(&written, &every(&world.service).unwrap()),
            ["loans.rs//T::f: it isn't among the Functions that opened"]
        );
    }
}

mod one_that_is_asked_for {
    use super::*;

    /// Three Commits. The second changes `f`, the third `g`, and removes `gone`. It also changes
    /// another Function `h`, in another File. Both change `both`.
    fn three() -> (Fixture, [CommitId; 3]) {
        let mut repository = Fixture::new().unwrap();
        let mut commit = |parents: &[&CommitId], f: u32, g: u32| {
            let gone = if g == 1 { "fn gone() {}\n" } else { "" };
            let text = format!(
                "fn f() {{\n    a({f});\n}}\nfn g() {{\n    b({g});\n}}\nfn h() {{}}\nfn both() {{\n    c({f}, {g});\n}}\n{gone}"
            );
            let other = format!("fn h() {{\n    c({g});\n}}\n");
            let files = [
                FixtureFile::file(LOANS, text),
                FixtureFile::file("other.rs", other),
            ];
            let made = repository.commit(parents, "Change it (#7)", &files);
            made.unwrap()
        };
        let first = commit(&[], 1, 1);
        let second = commit(&[&first], 2, 1);
        let third = commit(&[&second], 2, 2);
        (repository, [first, second, third])
    }

    fn asked_for(name: &str, path: &str, commit: Option<&str>) -> Asked {
        Asked {
            path: path.to_owned(),
            name: name.to_owned(),
            commit: commit.map(str::to_owned),
        }
    }

    fn ask(name: &str, path: &str, commit: Option<&str>) -> Result<Vec<String>, String> {
        let (repository, [_, second, third]) = three();
        let all = [(1, second), (2, third)];
        let (data, asked) = (Folder::new(), asked_for(name, path, commit));
        one(repository.folder(), &data.0, &all, &asked).map(|answer| answer.lines)
    }

    /// As a shallow clone has them: the Commit is there, and what it changed isn't.
    #[test]
    fn a_base_that_the_clone_lacks_is_missing_with_what_to_do_whether_a_commit_is_given_or_not() {
        for (given, label) in [(None, "#1"), (Some("#7"), "#7")] {
            let (repository, [_, second, third]) = three();
            let gone = ObjectId::new(&second.to_string());
            repository.remove(&gone).unwrap();
            let (data, asked) = (Folder::new(), asked_for("f", LOANS, given));
            let error = one(repository.folder(), &data.0, &[(1, third)], &asked);
            let expected = format!(
                "{label}: there is no Commit {:?}. {ADVICE}",
                second.to_string()
            );
            assert_eq!(error.err(), Some(expected));
        }
    }

    #[test]
    fn with_a_commit_the_others_need_not_be_there() {
        let (repository, _) = three();
        let all = [(1, CommitId::new(&"a".repeat(40)).unwrap())];
        let (data, asked) = (Folder::new(), asked_for("g", LOANS, Some("#7")));
        assert!(one(repository.folder(), &data.0, &all, &asked).is_ok());
    }

    #[test]
    fn without_a_commit_it_is_the_first_that_changed_it_or_else_the_first_that_has_it() {
        let (_, [_, second, third]) = three();
        for (name, number, commit) in [
            ("f", 1, &second),
            ("g", 2, &third),
            ("both", 1, &second),
            ("h", 1, &second),
            ("gone", 1, &second),
        ] {
            let lines = ask(name, LOANS, None).unwrap();
            assert_eq!(lines[0], format!("loans.rs//{name} in #{number}, {commit}"));
        }
    }

    #[test]
    fn it_can_be_one_that_the_first_lacks_and_none_of_them_changed() {
        let (mut repository, [_, second, third]) = three();
        let files = [FixtureFile::file(LOANS, "fn f() {}\n")];
        let later = repository.commit(&[&third], "Change it", &files).unwrap();
        let all = [(1, later), (2, second.clone())];
        let (data, asked) = (Folder::new(), asked_for("gone", LOANS, None));
        let answer = one(repository.folder(), &data.0, &all, &asked).unwrap();
        let expected = format!("loans.rs//gone in #2, {second}");
        assert_eq!(answer.lines[0], expected);
    }

    #[test]
    fn with_a_commit_it_is_that_one_by_its_id_the_start_of_it_or_the_number_on_github() {
        let (_, [_, second, third]) = three();
        for (given, commit) in [
            (second.to_string(), &second),
            (second.to_string()[..8].to_owned(), &second),
            ("#7".to_owned(), &third),
            ("#7\n".to_owned(), &third),
        ] {
            let lines = ask("f", LOANS, Some(&given)).unwrap();
            let given = given.replace('\n', "\\n");
            assert_eq!(lines[0], format!("loans.rs//f in {given}, {commit}"));
        }
    }

    #[test]
    fn above_the_rows_stand_the_steps_on_the_floor_and_what_the_columns_are() {
        let lines = ask("f", LOANS, None).unwrap();
        assert_eq!(
            lines[1..],
            [
                "Steps on its floor: 1 before, 1 after",
                "The lines before and after, then what it is, with its calls in brackets. Marks that",
                "can't be seen are escaped, and a backslash is two.",
                "        2         2  changed: cube a [a]",
                "                       before: cube a [a] = a ( 1 )",
                "                       after:  cube a [a] = a ( 2 )",
                "No calls were left out",
            ]
        );
    }

    /// One that says by itself if it hides something, and by its edit if the base has it too.
    #[test]
    fn a_new_one_that_came_from_another_is_printed_beside_it_and_says_what_is_hidden() {
        let of = |name: &str, gives: u32| {
            format!(
                "fn {name}() -> u32 {{\n    a();\n    b();\n    c();\n    d();\n    {gives}\n}}\n"
            )
        };
        let hidden = "changed: something that isn't drawn here";
        for (gives, is_hidden) in [(1, false), (2, true)] {
            let world = World::of(&[(LOANS, &of("old", 1))], &[(LOANS, &of("new", gives))]);
            let (path, name) = (RepoPath::new(LOANS), QualifiedName::new("new"));
            let answer = open(&world.service, &path.unwrap(), &name.unwrap(), "#1");
            let lines = answer.unwrap().unwrap().lines;
            let compared = "New, and compared with loans.rs//old, which it came from";
            assert_eq!(lines[1], compared);
            assert_eq!(lines[2], "Steps on its floor: 4 before, 4 after");
            assert_eq!(lines.iter().any(|line| line.contains(hidden)), is_hidden);

            let mut rows = vec!["same: cube a [a]", "same: cube b [b]"];
            rows.extend(["same: cube c [c]", "same: cube d [d]", "same: gives u32"]);
            rows.extend(is_hidden.then_some(hidden));
            let written = WrittenInside {
                path: LOANS,
                name: "new",
                shown: Shown::All,
                rows: rows.leak(),
            };
            let none: [String; 0] = [];
            assert_eq!(unlike(&written, &every(&world.service).unwrap()), none);
        }
    }

    /// It hides nothing then, so the row is there for what is used alone.
    #[test]
    fn of_a_new_one_that_came_from_another_it_says_that_another_value_is_used() {
        let of = |name: &str, end: &str| {
            format!("fn {name}() {{\n    let x = a(1);\n    {{\n        let x = b(2);\n{end}}}\n")
        };
        let base = of("old", "        c(x);\n    }\n");
        let head = of("new", "    }\n    c(x);\n");
        let world = World::of(&[(LOANS, &base)], &[(LOANS, &head)]);
        let lines = world.printed(LOANS, "new").unwrap();
        assert!(lines[1].starts_with("New, and compared with loans.rs//old"));
        let said = lines.iter().filter(|line| line.contains(" changed: "));
        let said: Vec<_> = said.map(|line| line.trim()).collect();
        assert_eq!(said, ["changed: what a step uses"]);
    }

    #[test]
    fn a_function_or_a_commit_that_is_not_there_stops_it_and_is_named() {
        let fails = |name: &str, path: &str, commit| ask(name, path, commit).unwrap_err();
        assert_eq!(
            fails("none", LOANS, None),
            r#"there is no Function "none" in "loans.rs", in #1 or #2"#
        );
        assert_eq!(
            fails("f", "none.rs", Some("#7")),
            r##"there is no Function "f" in "none.rs", in #7"##
        );
        let gone = fails("f", LOANS, Some("aaaaaaaa"));
        assert!(gone.contains("aaaaaaaa"), "{gone}");
        assert!(gone.contains("A full clone has it: git fetch"), "{gone}");
        assert!(fails("f", "/etc", None).contains("/etc"));
        assert!(fails("", LOANS, None).contains("name"));
    }

    /// Whoever is asked for something that isn't there reads it back.
    #[test]
    fn marks_that_hide_text_are_escaped_in_what_was_asked_for() {
        assert_eq!(
            ask("a\u{200D}b", "a\u{202E}.rs", None).unwrap_err(),
            r#"there is no Function "a\u{200d}b" in "a\u{202e}.rs", in #1 or #2"#
        );
        let gone = ask("f", LOANS, Some("a\u{202E}b")).unwrap_err();
        assert!(gone.contains(r#""a\u{202e}b""#), "{gone}");
    }

    #[test]
    fn a_folder_that_is_no_clone_is_told_before_anything_else() {
        let (folder, data) = (Folder::new(), Folder::new());
        let asked = Asked {
            path: LOANS.to_owned(),
            name: "f".to_owned(),
            commit: Some("#7".to_owned()),
        };
        let error = one(&folder.0, &data.0, &[], &asked).err().unwrap();
        assert!(error.contains("is not a git checkout"), "{error}");
        assert_eq!(fs::read_dir(&data.0).unwrap().count(), 0);
    }

    #[test]
    fn one_that_opens_in_part_or_not_at_all_says_so_and_why() {
        let world = World::of(
            &[(LOANS, "trait T {\n    fn a();\n}\n")],
            &[(
                LOANS,
                "trait T {\n    fn a() {\n        x();\n    }\n    fn b();\n}\n",
            )],
        );
        assert_eq!(
            world.printed(LOANS, "T::a").unwrap()[1..],
            [
                "Opened in part. In the base the Function has no body",
                "The rows are those of the head alone, which doesn't mean that they are new.",
                "Steps on its floor: 0 before, 1 after",
                "The lines before and after, then what it is, with its calls in brackets. Marks that",
                "can't be seen are escaped, and a backslash is two.",
                "                  3  new: cube x [x]",
                "No calls were left out",
            ]
        );
        assert_eq!(
            world.printed(LOANS, "T::b").unwrap()[1..],
            ["Not opened. In the head the Function has no body"]
        );
        let world = World::of(
            &[(LOANS, "trait T {\n    fn a();\n}\n")],
            &[(LOANS, "trait T {\n    fn a(x: X);\n}\n")],
        );
        assert_eq!(
            world.printed(LOANS, "T::a").unwrap()[1..],
            [
                "Not opened. In the base the Function has no body. In the head the Function has no body"
            ]
        );
    }

    #[test]
    fn one_that_opens_in_part_never_says_that_something_changed() {
        let world = World::of(
            &[(LOANS, "trait T {\n    fn a();\n}\n")],
            &[(LOANS, "trait T {\n    fn a() {}\n}\n")],
        );
        let lines = world.printed(LOANS, "T::a").unwrap();
        assert_eq!(lines.last().unwrap(), "No steps to show here");
    }
}

mod the_words_of_the_command {
    use super::*;

    fn words(words: &[&str]) -> Result<Option<Asked>, String> {
        let words: Vec<_> = words.iter().map(|word| (*word).into()).collect();
        asked(&words)
    }

    #[test]
    fn none_is_the_check_and_two_or_three_behind_inside_are_a_function() {
        assert_eq!(words(&[]), Ok(None));
        let of = |commit: Option<&str>| {
            Ok(Some(Asked {
                path: "a b.rs".to_owned(),
                name: "f".to_owned(),
                commit: commit.map(str::to_owned),
            }))
        };
        assert_eq!(words(&["--inside", "a b.rs", "f"]), of(None));
        assert_eq!(words(&["--inside", "a b.rs", "f", "#7"]), of(Some("#7")));
    }

    #[test]
    fn anything_else_is_refused() {
        for other in [
            &["--inside"][..],
            &["--inside", "a.rs"],
            &["--inside", "a.rs", "f", "#7", "more"],
            &["--outside", "a.rs", "f"],
            &["--outside", "a.rs", "f", "#7"],
            &["a.rs", "f"],
        ] {
            assert!(words(other).is_err(), "{other:?}");
        }
    }
}
