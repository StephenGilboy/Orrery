//! What a Commit says of the pull request it was merged from.
#![cfg(test)]
#![cfg(feature = "fixtures")]

use core_rules::model::{CommitId, PullRequestId};
use git::commits::{CommitError, Heading, Message, PullRequest, PullRequestNumber};
use git::fixtures::{Fixture, ObjectId, ObjectKind};
use git::repo::{RepoError, Repository};
use proptest::prelude::*;

/// The id of no object at all.
const NOWHERE: &str = "1111111111111111111111111111111111111111";
/// The message of Polyphony's Commit bafd109, without its trailer.
const PULL_565: &str = include_str!("data/pull-565.txt");

/// What `ask` gives, after which no file of the Repository may be another than before.
fn reading<T>(fixture: &Fixture, ask: impl FnOnce(&Repository) -> T) -> T {
    let before = fixture.contents().unwrap();
    let given = ask(&Repository::open(fixture.folder()).unwrap());
    assert!(fixture.contents().unwrap() == before, "a file has changed");
    given
}

fn pull_request(fixture: &Fixture, head: &CommitId) -> Result<PullRequest, CommitError> {
    reading(fixture, |repository| repository.pull_request(head))
}

/// What a Commit with a parent and this message says.
fn message(text: impl AsRef<[u8]>) -> Message {
    let mut fixture = Fixture::new().unwrap();
    let base = fixture.commit(&[], "base", &[]).unwrap();
    let head = fixture.commit(&[&base], text, &[]).unwrap();
    pull_request(&fixture, &head).unwrap().message
}

/// The title and the number of a message.
fn subject(text: impl AsRef<[u8]>) -> (String, Option<u64>) {
    let message = message(text);
    let number = message.number.map(PullRequestNumber::get);
    (message.title.as_str().to_owned(), number)
}

fn titled(title: &str, number: impl Into<Option<u64>>) -> (String, Option<u64>) {
    (title.to_owned(), number.into())
}

/// The sections of a body, each with its heading or `-`.
fn sections(body: impl AsRef<[u8]>) -> Vec<(&'static str, String)> {
    let message = message([b"feat: x\n\n", body.as_ref()].concat());
    let sections = message.sections.iter();
    let sections = sections.map(|section| {
        let heading = section.heading().map_or("-", Heading::as_str);
        (heading, section.text().to_owned())
    });
    sections.collect()
}

fn section(heading: &'static str, text: &str) -> (&'static str, String) {
    (heading, text.to_owned())
}

/// Writes a Commit of any bytes.
fn raw_commit(fixture: &Fixture, bytes: &[u8]) -> CommitId {
    let id = fixture.object(ObjectKind::Commit, bytes).unwrap();
    CommitId::new(id.as_str()).unwrap()
}

mod security {
    use super::*;

    #[test]
    fn given_a_commit_that_makes_no_sense_when_it_is_read_then_it_is_damaged() {
        let fixture = Fixture::new().unwrap();
        let tree = format!("tree {NOWHERE}\n");
        let bad = [
            String::new(),
            "\n\n".to_owned(),
            format!("parent {NOWHERE}\n\nx"),
            format!("Tree {NOWHERE}\nparent {NOWHERE}\n\nx"),
            format!("tree {}\nparent {NOWHERE}\n\nx", &NOWHERE[1..]),
            format!("{tree}parent \n\nx"),
            format!("{tree}parent {}\n\nx", &NOWHERE[1..]),
            format!("{tree}parent {NOWHERE}1\n\nx"),
            format!("{tree}parent {NOWHERE} \n\nx"),
            format!("{tree}parent {NOWHERE}\nparent {}\n\nx", &NOWHERE[1..]),
            format!("{tree}parent {NOWHERE}\nparent {NOWHERE}\nparent \n\nx"),
        ];
        for bytes in bad {
            let id = raw_commit(&fixture, bytes.as_bytes());
            let damaged = RepoError::Damaged(id.to_string());
            let given = pull_request(&fixture, &id);
            assert_eq!(given, Err(CommitError::Repo(damaged)), "{bytes:?}");
        }
    }

    #[test]
    fn given_an_author_that_makes_no_sense_when_the_commit_is_read_then_it_is_read_as_git_does() {
        let fixture = Fixture::new().unwrap();
        for author in [
            "",
            "author\n",
            "author nobody\ncommitter <<\n",
            "odd line\n",
        ] {
            let text = format!("tree {NOWHERE}\nparent {NOWHERE}\n{author}\nfeat: x (#3)\n");
            let id = raw_commit(&fixture, text.as_bytes());
            let given = pull_request(&fixture, &id).unwrap();
            assert_eq!(given.id.base.as_str(), NOWHERE);
            assert_eq!(given.message.title.as_str(), "feat: x");
        }
    }

    #[test]
    fn given_a_parent_line_that_stands_later_when_the_commit_is_read_then_it_is_none() {
        let fixture = Fixture::new().unwrap();
        for text in ["author a\nparent P\n\nx", "\nparent P\n", "parents P\n\nx"] {
            let text = format!("tree {NOWHERE}\n{}", text.replace('P', NOWHERE));
            let id = raw_commit(&fixture, text.as_bytes());
            assert_eq!(pull_request(&fixture, &id), Err(CommitError::NoParent(id)));
        }
    }

    #[test]
    fn given_a_commit_over_two_megabytes_when_it_is_opened_then_too_many_bytes_comes_back() {
        let fixture = Fixture::new().unwrap();
        let head = format!("tree {NOWHERE}\nparent {NOWHERE}\n\n");
        let mut bytes = head.into_bytes();
        bytes.resize(2_000_000, b'x');
        let id = raw_commit(&fixture, &bytes);
        assert!(pull_request(&fixture, &id).is_ok());
        bytes.push(b'x');
        let id = raw_commit(&fixture, &bytes);
        let given = pull_request(&fixture, &id).unwrap_err();
        assert_eq!(given, CommitError::TooManyBytes);
        let told = "the Commits to read are too many or too large";
        assert_eq!(given.to_string(), told);
        // Any other object is no Commit, however large it is.
        let id = fixture.object(ObjectKind::Blob, &bytes).unwrap();
        let unknown = RepoError::UnknownCommit(id.to_string());
        let given = pull_request(&fixture, &CommitId::new(id.as_str()).unwrap());
        assert_eq!(given, Err(CommitError::Repo(unknown)));
    }

    #[test]
    fn given_a_header_that_says_too_much_when_the_commit_is_opened_then_it_is_not_read() {
        let mut fixture = Fixture::new().unwrap();
        let id = fixture.commit(&[], "x", &[]).unwrap();
        let (folder, name) = id.as_str().split_at(2);
        // An object as it is kept, stored and not packed: only its header is sound.
        let header = b"commit 2000001\0";
        let length = u16::try_from(header.len()).unwrap();
        let mut bytes = vec![0x78, 0x01, 0x01];
        bytes.extend(length.to_le_bytes());
        bytes.extend((!length).to_le_bytes());
        bytes.extend(header);
        let path = format!("objects/{folder}/{name}");
        fixture.remove(&ObjectId::from(&id)).unwrap();
        fixture.raw(&path, &bytes).unwrap();
        assert_eq!(pull_request(&fixture, &id), Err(CommitError::TooManyBytes));
    }

    #[test]
    fn given_a_huge_subject_when_it_is_read_then_the_title_has_a_thousand_characters() {
        let whole = "é".repeat(1_000);
        assert_eq!(subject(format!("{whole} (#5)")), titled(&whole, 5));
        let cut = format!("{}…", "é".repeat(999));
        assert_eq!(subject(format!("{whole}é (#5)")), titled(&cut, 5));
    }

    proptest! {
        #[test]
        fn given_any_bytes_as_a_commit_when_it_is_read_then_nothing_panics(
            start in prop::sample::select(vec![
                String::new(),
                format!("tree {NOWHERE}\n"),
                format!("tree {NOWHERE}\nparent {NOWHERE}\n"),
                format!("tree {NOWHERE}\nparent {NOWHERE}\n\n"),
            ]),
            rest in prop::collection::vec(any::<u8>(), 0..200),
        ) {
            let fixture = Fixture::new().unwrap();
            let id = raw_commit(&fixture, &[start.as_bytes(), &rest].concat());
            match pull_request(&fixture, &id) {
                Ok(given) => {
                    prop_assert_eq!(given.id.head, id);
                    prop_assert!(!given.message.title.as_str().contains('\n'));
                }
                Err(CommitError::Repo(RepoError::Damaged(_)) | CommitError::NoParent(_)) => {}
                Err(other) => prop_assert!(false, "{other:?}"),
            }
        }
    }
}

mod base {
    use super::*;

    #[test]
    fn a_commit_with_one_parent_has_it_as_its_base_and_one_with_two_has_the_first() {
        let mut fixture = Fixture::new().unwrap();
        let one = fixture.commit(&[], "one", &[]).unwrap();
        let two = fixture.commit(&[], "two", &[]).unwrap();
        for parents in [&[&two][..], &[&two, &one]] {
            let head = fixture.commit(parents, "head", &[]).unwrap();
            let id = pull_request(&fixture, &head).unwrap().id;
            let base = two.clone();
            assert_eq!(id, PullRequestId { base, head });
        }
    }

    #[test]
    fn a_commit_with_no_parent_returns_no_parent() {
        let mut fixture = Fixture::new().unwrap();
        let head = fixture.commit(&[], "one (#1)", &[]).unwrap();
        let given = pull_request(&fixture, &head).unwrap_err();
        assert_eq!(given, CommitError::NoParent(head.clone()));
        let told = format!("the Commit {head} has no parent to compare it with");
        assert_eq!(given.to_string(), told);
    }

    #[test]
    fn a_base_that_a_shallow_clone_lacks_is_named_all_the_same() {
        let mut fixture = Fixture::new().unwrap();
        let base = fixture.commit(&[], "base", &[]).unwrap();
        let head = fixture.commit(&[&base], "head", &[]).unwrap();
        fixture.remove(&ObjectId::from(&base)).unwrap();
        fixture
            .raw("shallow", format!("{head}\n").as_bytes())
            .unwrap();
        assert_eq!(pull_request(&fixture, &head).unwrap().id.base, base);
    }

    #[test]
    fn a_commit_that_is_not_there_is_unknown() {
        let fixture = Fixture::new().unwrap();
        for id in [NOWHERE.to_owned(), "1".repeat(64)] {
            let unknown = RepoError::UnknownCommit(id.clone());
            let given = pull_request(&fixture, &CommitId::new(&id).unwrap());
            assert_eq!(given, Err(CommitError::Repo(unknown)));
        }
    }
}

mod subject {
    use super::*;

    #[test]
    fn a_number_at_the_end_is_taken_off_the_title() {
        let given = subject("feat(X): Sharper claims (#12)");
        assert_eq!(given, titled("feat(X): Sharper claims", 12));
        assert_eq!(subject("  x \t (#12) "), titled("x", 12));
        let given = subject("Revert \"feat: x (#12)\" (#13)\n");
        assert_eq!(given, titled("Revert \"feat: x (#12)\"", 13));
        let largest = format!("x (#{})", u64::MAX);
        assert_eq!(subject(largest), titled("x", u64::MAX));
    }

    #[test]
    fn a_subject_with_no_number_at_its_end_is_the_title_as_it_is() {
        for whole in [
            "feat(X): Sharper claims",
            "Revert \"feat: x (#12)\"",
            "Merge pull request #2 from a/b",
            "x (#12) y",
            "x (#12).",
            "x(#12)",
            "x (12)",
            "x (#12",
            "x (#)",
            "x (#0)",
            "x (#012)",
            "x (#+12)",
            "x (#1 2)",
            "x (#١٢)",
            "x (#18446744073709551616)",
            "(#12)",
        ] {
            assert_eq!(subject(whole), titled(whole, None));
        }
        assert_eq!(subject(" (#12)"), titled("(#12)", None));
    }

    #[test]
    fn a_subject_is_the_first_paragraph_on_one_line() {
        assert_eq!(subject("one\ntwo (#4)\n\nthree (#5)"), titled("one two", 4));
        assert_eq!(
            subject("\n \t\n  one \r\n two  \r\n\r\nx"),
            titled("one  two", None)
        );
        assert_eq!(subject("one\n(#4)"), titled("one", 4));
        assert_eq!(subject("one \u{a0}\n\u{3000}\ntwo"), titled("one", None));
    }

    #[test]
    fn a_commit_with_no_message_has_an_empty_title_and_no_sections() {
        let nothing = message("");
        assert_eq!(nothing.title.as_str(), "");
        assert_eq!((nothing.number, &*nothing.sections), (None, &[][..]));
        assert_eq!(message("\n \n"), nothing);
        let fixture = Fixture::new().unwrap();
        let bytes = format!("tree {NOWHERE}\nparent {NOWHERE}\nauthor a");
        let id = raw_commit(&fixture, bytes.as_bytes());
        assert_eq!(pull_request(&fixture, &id).unwrap().message, nothing);
    }

    #[test]
    fn a_message_that_is_not_utf_8_is_read_with_replacement_characters() {
        let given = message(b"caf\xe9 (#8)\n\nWhy\n\xff\0x\n");
        assert_eq!(given.title.as_str(), "caf\u{fffd}");
        assert_eq!(given.number.map(PullRequestNumber::get), Some(8));
        assert_eq!(given.sections[0].text(), "\u{fffd}\0x\n");
    }

    #[test]
    fn an_encoding_that_the_commit_names_is_not_looked_at() {
        let fixture = Fixture::new().unwrap();
        let text = format!("tree {NOWHERE}\nparent {NOWHERE}\nencoding ISO-8859-1\n\ncaf");
        let id = raw_commit(&fixture, &[text.as_bytes(), b"\xe9"].concat());
        let given = pull_request(&fixture, &id).unwrap();
        assert_eq!(given.message.title.as_str(), "caf\u{fffd}");
    }
}

mod body {
    use super::*;

    #[test]
    fn the_message_of_565_gives_its_six_sections_with_their_labelled_lines() {
        let given = message(PULL_565);
        let title = "feat(CTR-0011): Signed claims are for one call - its Tool, its...";
        assert_eq!(given.title.as_str(), title);
        assert_eq!(given.number.map(PullRequestNumber::get), Some(565));
        let ends = given.sections.iter().map(|section| {
            let mut lines = section.text().lines().filter(|line| !line.is_empty());
            let first = lines.next().unwrap();
            (
                section.heading().unwrap(),
                first,
                lines.next_back().unwrap(),
            )
        });
        let expected = [
            (
                Heading::Intent,
                "The claims Cadence signs should be good for the one call they were made",
                "fail because two Workers are on different sides of the change.",
            ),
            (
                Heading::WhatChanged,
                "PR 1, claims carry only the Tool's Scope (FU-878; the first acceptance",
                "  the Contract version: a claim with one Scope was always valid.",
            ),
            (
                Heading::Why,
                "Claims signed for a read also allowed that Motif's writes for their 30",
                "Deviations from the story: None.",
            ),
            (
                Heading::Security,
                "- Given claims captured from a call to one Tool, when they are sent with",
                PULL_565
                    .lines()
                    .find(|line| line.starts_with("Research: "))
                    .unwrap(),
            ),
            (
                Heading::Tests,
                "- **Counterpoint, acceptance:** a token with several Scopes of the Motif",
                "  clone was shallow.",
            ),
            (
                Heading::Reviews,
                "Plan review: APPROVE in round 2, top tier",
                "PR: #565",
            ),
        ];
        assert_eq!(ends.collect::<Vec<_>>(), expected);
        let why = given.sections[2].text();
        assert!(why.contains("\nDecisions: D-04, D-24, D-25, D-60,"));
        let not_checked = "\nNot checked: The edge suites and the full gate were not run here; CI's
  runs on da6aaf00 are the evidence for them.; The edge suites on the
  tree merged with `main` d27be83a, which is nine commits past the
  `main` this head holds.; Staging and production: no deployed Worker
  was called.\n";
        assert!(given.sections[5].text().contains(not_checked));
    }

    #[test]
    fn a_body_in_no_known_shape_is_one_section_with_all_of_it() {
        for body in [
            "one\n\ntwo\n",
            "## Why\nx",
            "**Intent**\n",
            "why\nTESTS\n",
            "\tx\n\n",
        ] {
            assert_eq!(sections(body), [section("-", body)]);
        }
    }

    #[test]
    fn an_empty_body_and_one_of_blank_lines_have_no_section() {
        for body in ["", "\n", " \n\t\r\n\u{3000}"] {
            assert_eq!(sections(body), []);
        }
    }

    #[test]
    fn a_section_holds_every_byte_from_its_heading_to_the_next() {
        let given = sections("\n \n  before\n\nIntent\n\n a \n\nWhy\nTests\nb");
        let expected = [
            section("-", "  before\n\n"),
            section("Intent", "\n a \n\n"),
            section("Why", ""),
            section("Tests", "b"),
        ];
        assert_eq!(given, expected);
        assert_eq!(sections("\n\nReviews"), [section("Reviews", "")]);
    }

    #[test]
    fn white_space_after_a_heading_does_not_count() {
        let given = sections("Intent\r\na\r\n\r\nWhat changed \t\r\nb\r\n");
        let expected = [
            section("Intent", "a\r\n\r\n"),
            section("What changed", "b\r\n"),
        ];
        assert_eq!(given, expected);
    }

    #[test]
    fn a_line_that_is_more_than_a_heading_is_text() {
        let text = " Why\nWhy: x\nWhy not\nTests.\nIntents\n";
        let given = sections(format!("Intent\n{text}"));
        assert_eq!(given, [section("Intent", text)]);
    }

    #[test]
    fn a_heading_out_of_order_or_again_is_text() {
        let given = sections("Why\na\nIntent\nb\nWhy\nc\nTests\nSecurity\n");
        let expected = [
            section("Why", "a\nIntent\nb\nWhy\nc\n"),
            section("Tests", "Security\n"),
        ];
        assert_eq!(given, expected);
    }

    proptest! {
        #[test]
        fn the_sections_of_any_body_joined_again_hold_every_line_of_it(
            lines in prop::collection::vec(
                prop_oneof![
                    prop::sample::select(vec![
                        "Intent", "What changed", "Why", "Security", "Tests", "Reviews",
                        "Why ", "Tests\r", "", " ", "Decisions: D-1", "  and more",
                    ]).prop_map(str::to_owned),
                    "[^\\n]{0,8}",
                ],
                0..20,
            ),
        ) {
            let body = lines.join("\n");
            let joined = sections(&body).into_iter().map(|(heading, text)| match heading {
                "-" => text,
                _ => format!("{heading}\n{text}"),
            });
            let joined: String = joined.collect();
            // A heading may have lost the white space after it, and nothing else may differ.
            let headings = ["Intent", "What changed", "Why", "Security", "Tests", "Reviews"];
            let plain = |line: &str| match line.trim_end() {
                heading if headings.contains(&heading) => heading.to_owned(),
                _ => line.to_owned(),
            };
            let given: Vec<_> = joined.split('\n').map(plain).collect();
            let blank = lines.iter().take_while(|line| line.trim().is_empty()).count();
            let mut expected: Vec<_> = lines[blank..].iter().map(|line| plain(line)).collect();
            // One that ends in a heading gets the end of that line.
            if given.len() > expected.len() {
                expected.push(String::new());
            }
            prop_assert_eq!(given, expected);
        }
    }
}
