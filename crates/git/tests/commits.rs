//! What a Commit says of the pull request it was merged from.
#![cfg(test)]
#![cfg(feature = "fixtures")]

use std::fs;
use std::num::NonZeroU64;
use std::path::Path;

use core_rules::model::{CommitId, PullRequestId};
use git::commits::{CommitError, Heading, HistoryEntry, Message, PullRequest, PullRequestNumber};
use git::fixtures::{Fixture, ObjectId, ObjectKind};
use git::repo::{ByteCount, RepoError, Repository};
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

/// Bytes as a loose object is kept, stored and not made smaller.
fn stored(bytes: &[u8]) -> Vec<u8> {
    let length = u16::try_from(bytes.len()).unwrap();
    let start = [0x78, 0x01, 0x01];
    [
        &start[..],
        &length.to_le_bytes(),
        &(!length).to_le_bytes(),
        bytes,
    ]
    .concat()
}

/// Writes a Commit of any bytes.
fn raw_commit(fixture: &Fixture, bytes: &[u8]) -> CommitId {
    let id = fixture.object(ObjectKind::Commit, bytes).unwrap();
    CommitId::new(id.as_str()).unwrap()
}

/// A page of history, from HEAD or after a Commit.
fn page(fixture: &Fixture, after: Option<&CommitId>) -> Result<Vec<HistoryEntry>, CommitError> {
    reading(fixture, |repository| repository.history(after))
}

/// The titles of the newest page.
fn titles(folder: &Path) -> Result<Vec<String>, CommitError> {
    let page = Repository::open(folder).unwrap().history(None)?;
    let titles = page.iter().map(|entry| entry.title.as_str().to_owned());
    Ok(titles.collect())
}

fn number(number: u64) -> PullRequestNumber {
    PullRequestNumber::new(NonZeroU64::new(number).unwrap())
}

fn find(fixture: &Fixture, wanted: u64) -> Result<CommitId, CommitError> {
    reading(fixture, |repository| {
        repository.find_pull_request(number(wanted))
    })
}

/// A history of this many Commits, `c1 (#1)` and on, and their ids, the oldest first.
fn line_of(count: u64) -> (Fixture, Vec<CommitId>) {
    let mut fixture = Fixture::new().unwrap();
    let mut ids: Vec<CommitId> = Vec::new();
    for at in 1..=count {
        let parents: Vec<_> = ids.last().into_iter().collect();
        let id = fixture.commit(&parents, format!("c{at} (#{at})"), &[]);
        ids.push(id.unwrap());
    }
    (fixture, ids)
}

mod security {
    use super::*;

    #[test]
    fn given_a_head_in_another_format_when_the_history_is_listed_then_it_says_so() {
        let (fixture, ids) = line_of(1);
        let config = |storage: &str| {
            let text = format!(
                "[core]\n\trepositoryformatversion = 1\n[extensions]\n\trefStorage = {storage}\n"
            );
            fixture.raw("config", text.as_bytes()).unwrap();
        };
        let reason = "it keeps its branches in a format that can't be read here";
        let refused = CommitError::CannotReadHead(reason);
        for storage in ["reftable", "reftable://elsewhere", "Files", "odd"] {
            config(storage);
            assert_eq!(page(&fixture, None), Err(refused.clone()));
            assert_eq!(find(&fixture, 1), Err(refused.clone()));
        }
        assert_eq!(
            refused.to_string(),
            format!("the history can't be listed: {reason}")
        );
        // A Commit that is named can still be read.
        assert_eq!(page(&fixture, Some(&ids[0])), Ok(vec![]));
        config("files");
        assert_eq!(page(&fixture, None).unwrap().len(), 1);
    }

    #[test]
    fn given_a_head_that_makes_no_sense_when_the_history_is_listed_then_it_is_never_empty() {
        let main = "refs/heads/main";
        for (path, text) in [
            ("HEAD", "secret\n"),
            ("HEAD", "ref: refs/heads/.invalid\n"),
            ("HEAD", "ref: ../../secret\n"),
            ("HEAD", "ref: secret/main\n"),
            ("HEAD", "ref: refs-secret/main\n"),
            (main, "secret\n"),
            (main, ""),
            (main, "ref: refs/heads/main\n"),
            ("packed-refs", "secret secret\n"),
        ] {
            let (fixture, _) = line_of(1);
            if path == "packed-refs" {
                fs::remove_file(fixture.folder().join(".git").join(main)).unwrap();
            }
            fixture.raw(path, text.as_bytes()).unwrap();
            let given = page(&fixture, None).unwrap_err();
            let expected = CommitError::CannotReadHead("its HEAD or its branch makes no sense");
            assert_eq!(given, expected, "{path} {text}");
            assert_eq!(find(&fixture, 1), Err(expected), "{path} {text}");
        }
    }

    #[test]
    fn given_a_long_history_when_it_is_listed_or_searched_then_too_many_bytes_comes_back() {
        let (fixture, ids) = line_of(3);
        // The first Commit has 129 bytes, and a parent is 48 more.
        let all = 3 * (2_000 + 129) + 2 * 48;
        let within = |limit| {
            reading(&fixture, |repository| {
                let limit = ByteCount::new(limit);
                let list = repository.history_within(None, limit);
                (list, repository.find_pull_request_within(number(9), limit))
            })
        };
        let (list, found) = within(all);
        assert_eq!(list.unwrap().len(), 3);
        assert_eq!(found, Err(CommitError::UnknownPullRequest(number(9))));
        let (list, found) = within(all - 1);
        assert_eq!(list, Err(CommitError::TooManyBytes));
        assert_eq!(found, Err(CommitError::TooManyBytes));
        // What is found before the limit is reached is found.
        let newest = reading(&fixture, |repository| {
            repository.find_pull_request_within(number(3), ByteCount::new(2_300))
        });
        assert_eq!(newest.as_ref(), Ok(&ids[2]));
    }

    #[test]
    fn given_the_usual_limit_when_a_history_is_read_then_it_is_512_million_bytes() {
        let (fixture, ids) = line_of(1);
        let (folder, name) = ids[0].as_str().split_at(2);
        let path = format!("objects/{folder}/{name}");
        // Only the header is there, so what the limit lets through is damaged.
        for (size, refused) in [(511_998_000, false), (511_998_001, true)] {
            fixture.remove(&ObjectId::from(&ids[0])).unwrap();
            let header = format!("commit {size}\0");
            fixture.raw(&path, &stored(header.as_bytes())).unwrap();
            let expected = match refused {
                true => CommitError::TooManyBytes,
                false => CommitError::Repo(RepoError::Damaged(ids[0].to_string())),
            };
            assert_eq!(page(&fixture, None), Err(expected));
        }
        assert_eq!(find(&fixture, 1), Err(CommitError::TooManyBytes));
    }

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
        let path = format!("objects/{folder}/{name}");
        fixture.remove(&ObjectId::from(&id)).unwrap();
        // Only its header is sound.
        fixture.raw(&path, &stored(b"commit 2000001\0")).unwrap();
        assert_eq!(pull_request(&fixture, &id), Err(CommitError::TooManyBytes));
    }

    #[test]
    fn given_a_huge_subject_when_it_is_read_then_the_title_has_a_thousand_characters() {
        let whole = "é".repeat(1_000);
        assert_eq!(subject(format!("{whole} (#5)")), titled(&whole, 5));
        let cut = format!("{}…", "é".repeat(999));
        assert_eq!(subject(format!("{whole}é (#5)")), titled(&cut, 5));
    }

    /// FU-0032. What is looked at is 2,000,000 bytes from the start of the message.
    #[test]
    fn given_a_commit_too_large_to_open_when_it_is_listed_then_its_start_gives_title_and_number() {
        const LOOKED_AT: usize = 2_000_000;
        let listed = |message: &[u8]| {
            let head = format!("tree {NOWHERE}\n\n");
            let fixture = Fixture::new().unwrap();
            let id = raw_commit(&fixture, &[head.as_bytes(), message].concat());
            fixture.raw("HEAD", format!("{id}\n").as_bytes()).unwrap();
            let list = page(&fixture, None).unwrap();
            let [entry] = &*list else {
                unreachable!("{list:?}");
            };
            let number = entry.number.map(PullRequestNumber::get);
            if let Some(number) = number {
                assert_eq!(find(&fixture, number), Ok(id));
            }
            (entry.title.as_str().to_owned(), number)
        };
        let body = [b"one (#5)\n\n", &*vec![0xff; 3_000_000]].concat();
        assert_eq!(listed(&body), titled("one", 5));

        let long = "x".repeat(LOOKED_AT + 1);
        let cut = format!("{}…", "x".repeat(999));
        assert_eq!(listed(long.as_bytes()), titled(&cut, None));

        // Blank lines count, so the subject can be put anywhere in what is looked at.
        let at_the_cut = |before: usize, message: &str| {
            let blank = "\n".repeat(LOOKED_AT - before);
            listed(format!("{blank}{message}").as_bytes())
        };
        // The subject has ended if the blank line after it is there as a whole.
        assert_eq!(at_the_cut(10, "one (#12)\n\nx"), titled("one (#12)", None));
        assert_eq!(at_the_cut(11, "one (#12)\n\nx"), titled("one", 12));
        assert_eq!(at_the_cut(11, "one (#12)\n  x"), titled("one (#12)", None));
        assert_eq!(
            at_the_cut(9, "one (#12) two (#3)"),
            titled("one (#12)", None)
        );
        assert_eq!(at_the_cut(0, "one (#12)\n\n"), titled("", None));
        // With nothing after what is looked at, the subject is at its end.
        assert_eq!(at_the_cut(9, "one (#12)"), titled("one", 12));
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

mod history {
    use super::*;

    #[test]
    fn the_history_is_listed_newest_first_and_thirty_at_a_time() {
        let (fixture, ids) = line_of(61);
        let mut after = None;
        let mut given = Vec::new();
        for length in [30, 30, 1, 0] {
            let page = page(&fixture, after.as_ref()).unwrap();
            assert_eq!(page.len(), length);
            after = page.last().map(|entry| entry.id.clone()).or(after);
            given.extend(page);
        }
        let given = given.into_iter().map(|entry| {
            let number = entry.number.map(PullRequestNumber::get);
            (entry.id, entry.title.as_str().to_owned(), number)
        });
        let expected = (1..=61).rev().zip(ids.into_iter().rev());
        let expected = expected.map(|(at, id)| (id, format!("c{at}"), Some(at)));
        let expected: Vec<_> = expected.collect();
        assert_eq!(given.collect::<Vec<_>>(), expected);
    }

    #[test]
    fn a_repository_with_no_commit_lists_none_and_a_search_finds_none() {
        let fixture = Fixture::new().unwrap();
        assert_eq!(page(&fixture, None), Ok(vec![]));
        let unknown = CommitError::UnknownPullRequest(number(12));
        assert_eq!(find(&fixture, 12), Err(unknown.clone()));
        let told = "no Commit in the history that is here carries the number #12";
        assert_eq!(unknown.to_string(), told);
    }

    #[test]
    fn only_first_parents_are_listed_and_searched() {
        let mut fixture = Fixture::new().unwrap();
        let one = fixture.commit(&[], "one", &[]).unwrap();
        let side = fixture.commit(&[&one], "side (#12)", &[]).unwrap();
        let two = fixture.commit(&[&one], "two (#2)", &[]).unwrap();
        fixture.commit(&[&two, &side], "merge", &[]).unwrap();
        assert_eq!(titles(fixture.folder()).unwrap(), ["merge", "two", "one"]);
        let unknown = CommitError::UnknownPullRequest(number(12));
        assert_eq!(find(&fixture, 12), Err(unknown));
        // After any Commit, on the first-parent history or not.
        let after = page(&fixture, Some(&side)).unwrap();
        assert_eq!(after.len(), 1);
        assert_eq!(after[0].id, one);
    }

    #[test]
    fn a_number_gives_its_commit_and_the_newest_if_two_carry_it() {
        let mut fixture = Fixture::new().unwrap();
        let old = fixture.commit(&[], "old (#12)", &[]).unwrap();
        let only = fixture.commit(&[&old], "only (#120)", &[]).unwrap();
        let new = fixture.commit(&[&only], "new (#12)", &[]).unwrap();
        let mut last = fixture
            .commit(&[&new], "Revert \"new (#12)\"", &[])
            .unwrap();
        // It is more than a page away.
        for _ in 0..40 {
            last = fixture.commit(&[&last], "x", &[]).unwrap();
        }
        assert_eq!(find(&fixture, 12), Ok(new));
        assert_eq!(find(&fixture, 120), Ok(only));
        let unknown = CommitError::UnknownPullRequest(number(1));
        assert_eq!(find(&fixture, 1), Err(unknown));
    }

    #[test]
    fn a_shallow_clone_s_history_ends_where_its_commits_do() {
        let (fixture, ids) = line_of(4);
        fixture.remove(&ObjectId::from(&ids[1])).unwrap();
        fixture
            .raw("shallow", format!("{}\n", ids[2]).as_bytes())
            .unwrap();
        assert_eq!(titles(fixture.folder()).unwrap(), ["c4", "c3"]);
        assert_eq!(page(&fixture, Some(&ids[2])), Ok(vec![]));
        let unknown = CommitError::UnknownPullRequest(number(2));
        assert_eq!(find(&fixture, 2), Err(unknown));
        // What HEAD or the caller names has to be there.
        let missing = RepoError::MissingObject(ids[1].to_string());
        let missing = CommitError::Repo(missing);
        assert_eq!(page(&fixture, Some(&ids[1])), Err(missing.clone()));
        let head = format!("{}\n", ids[1]);
        fixture.raw("HEAD", head.as_bytes()).unwrap();
        assert_eq!(page(&fixture, None), Err(missing));
    }

    #[test]
    fn a_parent_that_is_missing_anywhere_else_is_an_error() {
        let (fixture, ids) = line_of(3);
        fixture.remove(&ObjectId::from(&ids[0])).unwrap();
        let missing = RepoError::MissingObject(ids[0].to_string());
        let missing = CommitError::Repo(missing);
        assert_eq!(page(&fixture, None), Err(missing.clone()));
        assert_eq!(find(&fixture, 1), Err(missing));
        assert_eq!(find(&fixture, 2).as_ref(), Ok(&ids[1]));
        let unknown = RepoError::UnknownCommit(ids[0].to_string());
        let given = page(&fixture, Some(&ids[0]));
        assert_eq!(given, Err(CommitError::Repo(unknown)));
    }

    #[test]
    fn a_parent_that_is_no_commit_is_an_error_in_a_shallow_clone_too() {
        let mut fixture = Fixture::new().unwrap();
        let blob = fixture.object(ObjectKind::Blob, b"x").unwrap();
        let blob = CommitId::new(blob.as_str()).unwrap();
        fixture.commit(&[&blob], "x", &[]).unwrap();
        for _ in 0..2 {
            let missing = RepoError::MissingObject(blob.to_string());
            assert_eq!(page(&fixture, None), Err(CommitError::Repo(missing)));
            fixture.raw("shallow", b"").unwrap();
        }
    }

    #[test]
    fn a_parent_that_is_damaged_is_an_error_and_not_the_end() {
        let (fixture, ids) = line_of(3);
        let (folder, name) = ids[1].as_str().split_at(2);
        let path = format!("objects/{folder}/{name}");
        fixture.remove(&ObjectId::from(&ids[1])).unwrap();
        let damaged = CommitError::Repo(RepoError::Damaged(ids[1].to_string()));
        let shallow = format!("{}\n", ids[2]);
        for shallow in [None, Some(""), Some(&*shallow)] {
            if let Some(shallow) = shallow {
                fixture.raw("shallow", shallow.as_bytes()).unwrap();
            }
            // The size of the first can still be read, and that of an empty file can't.
            for bytes in [&*stored(b"commit 9\0"), b""] {
                fixture.raw(&path, bytes).unwrap();
                assert_eq!(page(&fixture, None), Err(damaged.clone()), "{shallow:?}");
                assert_eq!(find(&fixture, 1), Err(damaged.clone()), "{shallow:?}");
            }
        }
    }

    #[test]
    fn a_subject_is_read_in_the_list_as_it_is_in_a_pull_request() {
        let mut fixture = Fixture::new().unwrap();
        let mut last = fixture.commit(&[], "", &[]).unwrap();
        let long = format!("{} (#4)", "x".repeat(1_001));
        let messages: [&[u8]; 4] = [
            b"\none\ntwo (#2)\n\nthree (#3)\n",
            b"caf\xe9 (#8)\n\n\xff",
            b"one\r\n\r\ntwo",
            long.as_bytes(),
        ];
        for message in messages {
            last = fixture.commit(&[&last], message, &[]).unwrap();
        }
        let list = page(&fixture, None).unwrap();
        let told = list.iter().map(|entry| {
            let number = entry.number.map(PullRequestNumber::get);
            titled(entry.title.as_str(), number)
        });
        let cut = format!("{}…", "x".repeat(999));
        let expected = [
            titled(&cut, 4),
            titled("one", None),
            titled("caf\u{fffd}", 8),
            titled("one two", 2),
            titled("", None),
        ];
        assert_eq!(told.collect::<Vec<_>>(), expected);
        for entry in &list[..4] {
            let message = pull_request(&fixture, &entry.id).unwrap().message;
            let same = (&message.title, message.number);
            assert_eq!(same, (&entry.title, entry.number));
        }
        assert_eq!(find(&fixture, 8).as_ref(), Ok(&list[2].id));
        assert_eq!(find(&fixture, 2).as_ref(), Ok(&list[3].id));
    }

    #[test]
    fn head_may_be_a_commit_or_a_branch_that_is_packed() {
        let (fixture, ids) = line_of(2);
        fixture
            .raw("HEAD", format!("{}\n", ids[0]).as_bytes())
            .unwrap();
        assert_eq!(titles(fixture.folder()).unwrap(), ["c1"]);
        fixture.raw("HEAD", b"ref: refs/heads/new\n").unwrap();
        assert_eq!(titles(fixture.folder()).unwrap(), [""; 0]);
        // Git takes any name in `refs/`.
        let one = format!("{}\n", ids[0]);
        fixture.raw("refs/remotes/o/x", one.as_bytes()).unwrap();
        fixture.raw("HEAD", b"ref: refs/remotes/o/x\n").unwrap();
        assert_eq!(titles(fixture.folder()).unwrap(), ["c1"]);
        fixture.raw("HEAD", b"ref: refs/heads/main\n").unwrap();
        fs::remove_file(fixture.folder().join(".git/refs/heads/main")).unwrap();
        assert_eq!(titles(fixture.folder()).unwrap(), [""; 0]);
        // The line below a ref says what a tag stands for, and nothing has checked it.
        let packed = format!("{} refs/heads/main\n^{}\n", ids[1], ids[0]);
        fixture.raw("packed-refs", packed.as_bytes()).unwrap();
        assert_eq!(titles(fixture.folder()).unwrap(), ["c2", "c1"]);
    }

    #[test]
    fn a_linked_worktree_has_a_head_of_its_own() {
        let (fixture, ids) = line_of(2);
        let linked = fixture.folder().join("linked");
        let own = fixture.folder().join(".git/worktrees/linked");
        fs::create_dir(&linked).unwrap();
        fs::write(linked.join(".git"), format!("gitdir: {}\n", own.display())).unwrap();
        let back = format!("{}\n", linked.join(".git").display());
        let head = format!("{}\n", ids[0]);
        for (name, text) in [
            ("HEAD", &*head),
            ("commondir", "../..\n"),
            ("gitdir", &back),
        ] {
            let path = format!("worktrees/linked/{name}");
            fixture.raw(&path, text.as_bytes()).unwrap();
        }
        assert_eq!(titles(&linked).unwrap(), ["c1"]);
        assert_eq!(titles(fixture.folder()).unwrap(), ["c2", "c1"]);
    }

    #[test]
    fn a_head_that_names_no_commit_is_unknown() {
        let (fixture, _) = line_of(1);
        let tag = fixture.object(ObjectKind::Tag, b"x").unwrap();
        for id in [NOWHERE, tag.as_str()] {
            fixture.raw("HEAD", format!("{id}\n").as_bytes()).unwrap();
            let unknown = RepoError::UnknownCommit(id.to_owned());
            assert_eq!(page(&fixture, None), Err(CommitError::Repo(unknown)));
        }
    }
}
