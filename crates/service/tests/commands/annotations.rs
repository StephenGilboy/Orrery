//! An Annotation is taken only if its lines are in its Step (D-154, D-159).

use core_rules::walk::{AnnotationDraft, AnnotationError};

use service::api::queries::ReadError;

use super::*;

const LOANS: &str = "crates/lending/src/loans.rs";

/// Ten lines, of which the fifth is this. The last has no newline.
fn ten(fifth: &str) -> String {
    let line = |n: u32| match n {
        5 => fifth.to_owned(),
        _ => format!("// line {n} of ten"),
    };
    (1..=10).map(line).collect::<Vec<_>>().join("\n")
}

/// A Pull request whose first Step has a File of each sort: `loans.rs` as in the fixture, and in
/// the same folder one that is deleted, one that is renamed and changed, one that is only moved
/// and a binary one.
fn of_every_sort() -> World {
    let mut fixture = PullRequestFixture::new().unwrap();
    let at =
        |name: &str, bytes: &[u8]| FixtureFile::file(&format!("crates/lending/src/{name}"), bytes);
    let moved: String = (1..30).map(|n| format!("// moved {n}\n")).collect();
    let base = [
        files_of_base(),
        vec![
            at("gone.rs", b"fn gone() {}\n"),
            at("old.rs", ten("fn old() {}").as_bytes()),
            at("moved.rs", moved.as_bytes()),
            at("picture.rs", b"\0one\n"),
        ],
    ];
    let head = [
        files_of_head(),
        vec![
            at("new.rs", ten("fn new() {}").as_bytes()),
            at("elsewhere.rs", moved.as_bytes()),
            at("picture.rs", b"\0two\n"),
        ],
    ];
    let commits = &mut fixture.repository;
    fixture.base = commits.commit(&[], "base", &base.concat()).unwrap();
    let parents = [&fixture.base];
    fixture.head = commits.commit(&parents, "head", &head.concat()).unwrap();
    let world = World::of(fixture, vec![]).ready();
    world.open();
    world
}

/// Lines of a File in the folder of `loans.rs`, or anywhere if the path has a slash.
fn on(side: Side, file: &str, first: u32, last: u32) -> AnnotationDraft {
    let path = match file {
        file if file.contains('/') => file.to_owned(),
        file => format!("crates/lending/src/{file}"),
    };
    AnnotationDraft {
        side,
        path,
        first,
        last,
        part: None,
        words: "Why.".to_owned(),
    }
}

fn part(part: &str, of: AnnotationDraft) -> AnnotationDraft {
    let part = Some(part.to_owned());
    AnnotationDraft { part, ..of }
}

fn explain(step: u32, annotations: Vec<AnnotationDraft>) -> Command {
    Command::SetNarration {
        step: number(step),
        text: "What for.".to_owned(),
        annotations,
        by: "n".to_owned(),
    }
}

/// What the first Step has.
fn kept(state: &PullRequestState) -> Vec<AnnotationDraft> {
    let narration = state.walkthrough.steps()[0].narration().unwrap();
    let all = narration.annotations().iter().cloned();
    all.map(Into::into).collect()
}

fn wrong(number: usize, why: AnnotationError) -> CommandError {
    WalkError::Annotation { number, why }.into()
}

/// With this in the middle of three, nothing of the Narration is taken.
fn refused(world: &World, draft: AnnotationDraft, why: AnnotationError) {
    let everything = || {
        let events = world.events(&world.fixture.head);
        (world.service.pull_request(), events, world.told())
    };
    let before = everything();
    let good = || on(Side::Head, LOANS, 1, 1);
    let command = explain(1, vec![good(), draft.clone(), good()]);
    let error = world.walk(command).unwrap_err();
    assert_eq!(error, wrong(2, why), "{draft:?}");
    assert_eq!(everything(), before);
}

/// Takes away the bytes that the Repository has of this File, so that reading it fails.
fn lose(world: &World, side: Side, file: &str) {
    let opened = world.service.pull_request().unwrap().opened;
    let snapshot = match side {
        Side::Base => &opened.base,
        Side::Head => &opened.head,
    };
    let entry = snapshot.file(&RepoPath::new(file).unwrap()).unwrap();
    let (folder, name) = entry.blob().as_str().split_at(2);
    let objects = world.checkout().join(".git/objects");
    fs::remove_file(objects.join(folder).join(name)).unwrap();
}

#[test]
fn any_line_of_a_file_with_changed_lines_is_taken_on_its_own_side() {
    use Side::{Base, Head};
    let world = of_every_sort();
    let given = vec![
        // Far from every changed line.
        on(Head, LOANS, 1, 2),
        part("Vec<String>", on(Head, LOANS, 5, 5)),
        // A changed one on either side.
        part("days_late", on(Head, LOANS, 24, 24)),
        part("weeks * 50", on(Base, LOANS, 27, 27)),
        on(Base, "gone.rs", 1, 1),
        part("new", on(Head, "new.rs", 5, 5)),
        // The last line, by the old path and without a newline.
        part("10 of ten", on(Base, "old.rs", 10, 10)),
        on(Head, LOANS, 6, 25),
    ];
    let state = world.walk(explain(1, given.clone())).unwrap();
    assert_eq!(kept(&state), given);
    assert_eq!(kept(&world.after_restart()), given);
}

#[test]
fn one_that_isnt_in_its_step_is_refused_and_the_old_narration_stays_with_its_own() {
    use Side::{Base, Head};
    let world = of_every_sort();
    let old = vec![on(Head, LOANS, 3, 4)];
    world.walk(explain(1, old.clone())).unwrap();
    for draft in [
        // One line after the last of each side.
        on(Head, LOANS, 26, 26),
        on(Head, LOANS, 25, 26),
        on(Base, LOANS, 29, 29),
        on(Base, "old.rs", 11, 11),
        // Not on this side.
        on(Head, "gone.rs", 1, 1),
        on(Head, "old.rs", 1, 1),
        on(Base, "new.rs", 1, 1),
        // No changed lines.
        on(Base, "moved.rs", 1, 1),
        on(Head, "elsewhere.rs", 1, 1),
        on(Head, "picture.rs", 1, 1),
    ] {
        refused(&world, draft, AnnotationError::NotInStep);
    }
    for text in ["nowhere", "o", "books: Vec<String>,\n"] {
        let draft = part(text, on(Head, LOANS, 5, 5));
        refused(&world, draft, AnnotationError::PartNotOnce);
    }
    assert_eq!(kept(&world.service.pull_request().unwrap()), old);
    assert_eq!(kept(&world.after_restart()), old);
}

#[test]
fn the_pull_request_and_the_step_come_first_and_then_the_text_and_each_in_its_turn() {
    let world = of_every_sort();
    let nowhere = || on(Side::Head, "nowhere.rs", 1, 1);
    let wrong_all = |step, text: &str| Command::SetNarration {
        step: number(step),
        text: text.to_owned(),
        annotations: vec![nowhere(), on(Side::Head, LOANS, 0, 0)],
        by: String::new(),
    };
    let other = world.id(&world.fixture.base);
    let error = world.service.walk(&other, wrong_all(4, "")).unwrap_err();
    assert_eq!(error, CommandError::NotOpen);
    let error = |command| world.walk(command).unwrap_err();
    let no_step = WalkError::UnknownStep(number(4)).into();
    assert_eq!(error(wrong_all(4, "")), no_step);
    assert_eq!(error(wrong_all(1, "")), WalkError::EmptyNarration.into());
    let first = wrong(1, AnnotationError::NotInStep);
    assert_eq!(error(wrong_all(1, "What for.")), first);
    let nine = WalkError::TooManyAnnotations { annotations: 9 };
    assert_eq!(error(explain(1, vec![nowhere(); 9])), nine.into());
}

#[test]
fn one_whose_file_cant_be_read_any_more_is_refused_and_a_narration_without_any_is_taken() {
    let world = of_every_sort();
    let gone = explain(1, vec![on(Side::Base, "gone.rs", 1, 1)]);
    world.walk(gone.clone()).unwrap();
    lose(&world, Side::Base, "crates/lending/src/gone.rs");
    // Not told as one that has no place.
    let explained = world.service.explained(number(1)).unwrap_err();
    assert!(matches!(explained, ReadError::Repo(_)), "{explained}");
    let error = world.walk(gone);
    let error = error.unwrap_err();
    assert!(matches!(error, CommandError::Unread(_)), "{error}");
    let state = world.walk(explain(1, vec![])).unwrap();
    assert_eq!(kept(&state), []);
    // Another File can still be read.
    let given = vec![on(Side::Head, LOANS, 1, 1)];
    assert_eq!(kept(&world.walk(explain(1, given.clone())).unwrap()), given);
}

mod security {
    use super::*;

    /// The first line of the File at this very path.
    fn at(side: Side, path: &str) -> AnnotationDraft {
        let path = path.to_owned();
        AnnotationDraft {
            path,
            ..on(side, LOANS, 1, 1)
        }
    }

    /// What could be read there is gone, so a read would say something else.
    #[test]
    fn given_a_path_outside_the_step_then_it_is_refused_without_a_read() {
        let world = of_every_sort();
        let beside = "crates/lending/src/beside.rs";
        fs::create_dir_all(world.checkout().join("crates/lending/src")).unwrap();
        fs::write(world.checkout().join(beside), "fn beside() {}\n").unwrap();
        let (unchanged, elsewhere) = ("crates/lending/src/lib.rs", "GLOSSARY.md");
        lose(&world, Side::Head, unchanged);
        lose(&world, Side::Head, elsewhere);
        lose(&world, Side::Base, elsewhere);
        for path in [
            beside,
            unchanged,
            elsewhere,
            ".git/config",
            "crates/lending/src/LOANS.rs",
        ] {
            for side in [Side::Base, Side::Head] {
                refused(&world, at(side, path), AnnotationError::NotInStep);
            }
        }
        for path in [
            "crates/lending/src/../src/loans.rs",
            "../crates/lending/src/loans.rs",
            "./crates/lending/src/loans.rs",
            "/etc/passwd",
        ] {
            refused(&world, at(Side::Head, path), AnnotationError::NotAPath);
        }
        // In the Step that has it, it would be read.
        let command = explain(3, vec![at(Side::Head, elsewhere)]);
        let error = world.walk(command).unwrap_err();
        assert!(matches!(error, CommandError::Unread(_)), "{error}");
    }

    #[test]
    fn given_a_refused_one_then_the_log_has_its_number_and_no_part_words_path_or_line() {
        listen();
        let mut fixture = PullRequestFixture::new().unwrap();
        let head = one_more(&mut fixture, "secretsource");
        let world = World::of(fixture, vec![]).ready();
        world.service.open_pull_request(&head).unwrap();
        let start = lines().len();
        let more = "crates/lending/src/more.rs";
        let secret = |path: &str, line, part: &str| AnnotationDraft {
            side: Side::Head,
            path: path.to_owned(),
            first: line,
            last: line,
            part: Some(part.to_owned()),
            words: "secretwords".to_owned(),
        };
        let cases = [
            (secret(more, 1, "secretpart"), "its part of a line"),
            (secret(more, 7777, "secretsource"), "its lines"),
            (secret("secret/file.rs", 1, "secretpart"), "its lines"),
            (secret("../secret.rs", 1, "secretpart"), "no File"),
            (secret(more, 1, &"secret".repeat(50)), "its part of a line"),
        ];
        let good = secret(more, 1, "secretsource");
        for (draft, _) in &cases {
            let command = explain(1, vec![good.clone(), draft.clone()]);
            world.service.walk(&world.id(&head), command).unwrap_err();
        }
        let lines = lines().split_off(start);
        assert_eq!(lines.len(), cases.len());
        for (line, (_, why)) in lines.iter().zip(&cases) {
            assert!(line.contains(&format!("Annotation 2: {why}")), "{line}");
            assert!(!line.contains("secret"), "{line}");
            assert!(
                !line.contains("more.rs") && !line.contains("7777"),
                "{line}"
            );
        }
    }
}
