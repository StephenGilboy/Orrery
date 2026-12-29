//! Opening a Function that is asked for.

use super::*;
use crate::ask::{Asked, asked};
use crate::inside::one;
use crate::missing::ADVICE;

const LOANS: &str = "loans.rs";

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
