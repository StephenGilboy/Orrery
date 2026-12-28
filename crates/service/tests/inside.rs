//! Opening a Function of the open Pull request: what is inside it in both Commits.
#![cfg(test)]
#![cfg(feature = "fixtures")]

#[path = "../../core/tests/insides/after_565.rs"]
mod after_565;
#[path = "../../core/tests/insides/mod.rs"]
mod insides;

use std::fs;
use std::path::PathBuf;
use std::sync::atomic::{AtomicU64, Ordering};
use std::sync::{Arc, Mutex};

use core_rules::inside::compare;
use core_rules::model::GroupId;
use git::fixtures::{Fixture, FixtureFile, ObjectId, ObjectKind};
use proptest::prelude::*;
use service::api::inside::{
    Change, ComparedInside, Inside, InsideAnswer, NotOpened, OpenFunctionError, OpenedFunction,
    Opener, Sides, Symbol,
};
use service::api::queries::Side;
use service::api::{CommitId, PullRequestId, QualifiedName, RepoError, RepoPath, Service};
use service::folder::DataFolder;
use service::map::BlockId;

use after_565::{CLAIMS_AFTER_565, FIRST_AFTER, claims_after_565};
use insides::{CLAIMS_FOR_ROUTED, FIRST, any_inside, claims_for_routed, generated_lines, lines};

/// A folder of the test's own, removed with it.
struct Folder(PathBuf);

impl Folder {
    fn new() -> Self {
        static NEXT: AtomicU64 = AtomicU64::new(0);
        loop {
            let name = format!("orrery-inside{}", NEXT.fetch_add(1, Ordering::Relaxed));
            let path = std::env::temp_dir().join(name);
            match fs::create_dir(&path) {
                // An earlier run that was stopped may have left this one.
                Err(error) if error.kind() == std::io::ErrorKind::AlreadyExists => {}
                made => {
                    made.unwrap();
                    return Self(path.canonicalize().unwrap());
                }
            }
        }
    }
}

impl Drop for Folder {
    fn drop(&mut self) {
        let _ = fs::remove_dir_all(&self.0);
    }
}

type Files<'a> = &'a [(&'a str, &'a str)];

/// A Pull request that turns the one list of Files into the other.
fn change(base: Files<'_>, head: Files<'_>) -> (Fixture, PullRequestId) {
    let files = |files: Files<'_>| {
        let files = files.iter().map(|(at, text)| FixtureFile::file(at, *text));
        files.collect::<Vec<_>>()
    };
    let mut fixture = Fixture::new().unwrap();
    let base = fixture.commit(&[], "base", &files(base)).unwrap();
    let head = fixture.commit(&[&base], "head", &files(head)).unwrap();
    (fixture, PullRequestId { base, head })
}

/// A service with a data folder of its own.
struct World {
    service: Service,
    _folder: Folder,
}

impl World {
    /// With this Pull request open.
    fn at(repository: &Fixture, head: &CommitId) -> Self {
        Self::made(repository, head, |data| Service::new(data, || ()))
    }

    /// The same, with this Opener in the place of those of the languages.
    fn with(
        repository: &Fixture,
        head: &CommitId,
        opener: impl Opener + Send + Sync + 'static,
    ) -> Self {
        Self::made(repository, head, |data| {
            Service::with_opener(data, || (), opener)
        })
    }

    fn made(
        repository: &Fixture,
        head: &CommitId,
        make: impl FnOnce(DataFolder) -> Service,
    ) -> Self {
        let folder = Folder::new();
        let service = make(DataFolder::at(&folder.0).unwrap());
        service.open_repository(repository.folder()).unwrap();
        service.open_pull_request(head).unwrap();
        Self {
            service,
            _folder: folder,
        }
    }

    fn open(&self, path: &str, name: &str) -> Result<OpenedFunction, OpenFunctionError> {
        let answer = self.service.inside(&id(path, name))?;
        Ok(OpenedFunction::clone(&answer.function))
    }

    /// What is inside a Function that opens as a whole.
    fn whole(&self, path: &str, name: &str) -> ComparedInside {
        match self.open(path, name) {
            Ok(OpenedFunction::Whole(inside)) => inside,
            other => panic!("{path} {name}: {other:?}"),
        }
    }

    /// The first level of a Function, a step each: what became of it and its name, in the head if
    /// that has it.
    fn steps(&self, path: &str, name: &str) -> Vec<(Change, String)> {
        steps(&self.whole(path, name))
    }
}

fn steps(inside: &ComparedInside) -> Vec<(Change, String)> {
    let steps = inside.steps.iter().map(|step| {
        let sides = step.step.sides();
        let one = sides.head().or(sides.base()).unwrap();
        (step.step.change(), one.name.to_string())
    });
    steps.collect()
}

fn one(change: Change, name: &str) -> (Change, String) {
    (change, name.to_owned())
}

/// The id of a Function on the map.
fn id(path: &str, name: &str) -> BlockId {
    BlockId::function(
        &RepoPath::new(path).unwrap(),
        &QualifiedName::new(name).unwrap(),
    )
}

/// What an Opener was given: the path, the bytes and the name.
type Given = Arc<Mutex<Vec<(String, String, String)>>>;

/// Says this of a File with these words in it, and has an inside with one step for any other. It notes
/// all it is given.
#[derive(Clone, Default)]
struct Says {
    given: Given,
    words: Vec<(&'static str, Option<NotOpened>)>,
}

impl Says {
    fn new(words: &[(&'static str, Option<NotOpened>)]) -> Self {
        Self {
            given: Given::default(),
            words: words.to_vec(),
        }
    }
}

impl Opener for Says {
    fn open(
        &self,
        path: &RepoPath,
        bytes: &[u8],
        name: &QualifiedName,
    ) -> Option<Result<Inside, NotOpened>> {
        let text = String::from_utf8(bytes.to_vec()).unwrap();
        let said = self.words.iter().find(|(word, _)| text.contains(word));
        let said = said.map(|(_, reason)| *reason);
        let given = (path.to_string(), text, name.to_string());
        self.given.lock().unwrap().push(given);
        match said {
            None => Some(Ok(called(name.as_str()))),
            Some(reason) => Some(Err(reason?)),
        }
    }
}

/// An inside with one step that is called this.
fn called(text: &str) -> Inside {
    let mut parts = claims_for_routed();
    (parts.takes, parts.left_out) = (vec![], vec![]);
    parts.steps = vec![insides::step(1, Symbol::Cube, text, 1)];
    (parts.gives, parts.text) = (None, insides::text(text));
    Inside::new(lines(1, 1), parts).unwrap()
}

mod claims_for_routed_of_565 {
    use super::*;

    const CALLS: &str = "crates/server/src/calls.rs";

    /// So that it starts on this line.
    fn file(first: u32, function: &str) -> String {
        "\n".repeat(first as usize - 1) + function
    }

    /// The written one, without the lines of what is used: no Indexer gives them yet (FU-0151).
    fn written() -> ComparedInside {
        let inside = |first: u32, source: &str, parts| {
            let last = first + source.lines().count() as u32 - 1;
            Inside::new(lines(first, last), parts).unwrap()
        };
        let mut both = compare(Sides::Both {
            base: inside(FIRST, CLAIMS_FOR_ROUTED, claims_for_routed()),
            head: inside(FIRST_AFTER, CLAIMS_AFTER_565, claims_after_565()),
        });
        assert_eq!(both.uses.len(), 15);
        both.uses.clear();
        both
    }

    #[test]
    fn it_opens_as_the_written_one_with_the_id_of_the_pull_request() {
        let base = file(FIRST, CLAIMS_FOR_ROUTED);
        let head = file(FIRST_AFTER, CLAIMS_AFTER_565);
        let (fixture, ends) = change(&[(CALLS, &base)], &[(CALLS, &head)]);
        let world = World::at(&fixture, &ends.head);
        let function = id(CALLS, "claims_for_routed");
        // It is the id by which the map has it.
        let answer = world.service.world().unwrap();
        assert!(answer.function(&function).is_some());

        let InsideAnswer {
            pull_request,
            function,
        } = world.service.inside(&function).unwrap();
        assert_eq!(pull_request, ends);
        let OpenedFunction::Whole(mut inside) = OpenedFunction::clone(&function) else {
            panic!("{function:?}");
        };
        inside.uses.clear();
        assert_eq!(inside, written());
    }
}

mod which_function {
    use super::*;
    use Change::{Changed, OnlyBase, OnlyHead, Same};

    #[test]
    fn one_that_did_not_change_has_every_step_the_same_whether_its_file_changed_or_not() {
        let same = "fn same() { step(); }\n#[test]\nfn proof() { check(); }\n";
        let base = format!("{same}fn other() {{ one(); }}\n");
        let head = format!("fn new() {{}}\n{same}fn other() {{ two(); }}\n");
        let (fixture, ends) = change(
            &[("src/a.rs", &base), ("src/b.rs", same)],
            &[("src/a.rs", &head), ("src/b.rs", same)],
        );
        let world = World::at(&fixture, &ends.head);
        for path in ["src/a.rs", "src/b.rs"] {
            assert_eq!(world.steps(path, "same"), [one(Same, "step")]);
            // The map doesn't draw this one.
            let answer = world.service.world().unwrap();
            assert!(answer.function(&id(path, "proof")).is_none());
            assert_eq!(world.steps(path, "proof"), [one(Same, "check")]);
        }
        let step = &world.whole("src/a.rs", "same").steps[0];
        let first = |side: Option<&service::api::inside::StepInCommit>| {
            side.map(|step| step.lines.first().get())
        };
        let sides = step.step.sides();
        assert_eq!(
            (first(sides.base()), first(sides.head())),
            (Some(1), Some(2))
        );
        assert_eq!(
            world.steps("src/a.rs", "other"),
            [one(OnlyBase, "one"), one(OnlyHead, "two")]
        );
    }

    #[test]
    fn one_that_came_or_went_has_its_steps_on_that_side() {
        let (fixture, ends) = change(
            &[
                ("a.rs", "fn old() { gone(); }\n"),
                ("old.rs", "fn f() { gone(); }\n"),
            ],
            &[
                ("a.rs", "fn new() { came(); }\n"),
                ("new.ts", "function f() { came(); }\n"),
            ],
        );
        let world = World::at(&fixture, &ends.head);
        assert_eq!(world.steps("a.rs", "old"), [one(OnlyBase, "gone")]);
        assert_eq!(world.steps("a.rs", "new"), [one(OnlyHead, "came")]);
        assert_eq!(world.steps("old.rs", "f"), [one(OnlyBase, "gone")]);
        assert_eq!(world.steps("new.ts", "f"), [one(OnlyHead, "came")]);
    }

    #[test]
    fn one_in_a_renamed_file_is_compared_with_itself_at_the_old_path() {
        let rest = "// A line that stays, so that git sees the File again.\n".repeat(20);
        let base = format!("fn f() {{ a(); b(1); }}\nfn goes() {{ gone(); }}\n{rest}");
        let head = format!("fn f() {{ a(); b(2); }}\nfn comes() {{ came(); }}\n{rest}");
        let (fixture, ends) = change(&[("old.rs", &base)], &[("new.rs", &head)]);
        let world = World::at(&fixture, &ends.head);
        assert_eq!(
            world.steps("new.rs", "f"),
            [one(Same, "a"), one(Changed, "b")]
        );
        assert_eq!(world.steps("new.rs", "goes"), [one(OnlyBase, "gone")]);
        assert_eq!(world.steps("new.rs", "comes"), [one(OnlyHead, "came")]);
        for name in ["f", "goes"] {
            let unknown = OpenFunctionError::UnknownFunction(id("old.rs", name));
            assert_eq!(world.open("old.rs", name), Err(unknown));
        }
    }

    #[test]
    fn one_that_is_named_twice_goes_by_that_name() {
        let twice = |second: &str| {
            format!(
                "struct T;\n#[cfg(unix)]\nimpl T {{ fn f() {{ first(); }} }}\n\
                 #[cfg(windows)]\nimpl T {{ fn f() {{ {second}(); }} }}\n"
            )
        };
        let (fixture, ends) = change(&[("a.rs", &twice("old"))], &[("a.rs", &twice("new"))]);
        let world = World::at(&fixture, &ends.head);
        assert_eq!(world.steps("a.rs", "T::f"), [one(Same, "first")]);
        assert_eq!(
            world.steps("a.rs", "T::f#2"),
            [one(OnlyBase, "old"), one(OnlyHead, "new")]
        );
    }

    #[test]
    fn each_file_goes_to_the_opener_of_its_language() {
        let files = [
            ("a.rs", "fn f() { a::b(); }\n"),
            ("a.ts", "function f(x: A) { x!.b(); }\n"),
            ("a.tsx", "function f() { b(); return <p/>; }\n"),
            ("a.mts", "function f() { b(); }\n"),
        ];
        let (fixture, ends) = change(&[], &files);
        let world = World::at(&fixture, &ends.head);
        for ((path, _), name) in files.iter().zip(["a::b", "b", "b", "b"]) {
            assert_eq!(world.steps(path, "f"), [one(OnlyHead, name)], "{path}");
        }
    }

    #[test]
    fn each_side_is_read_from_its_own_commit_and_the_same_bytes_only_once() {
        let (fixture, ends) = change(
            &[("a.rs", "fn f() { 1 }\n"), ("same.rs", "fn f() {}\n")],
            &[("a.rs", "fn f() { 2 }\n"), ("same.rs", "fn f() {}\n")],
        );
        let says = Says::default();
        let world = World::with(&fixture, &ends.head, says.clone());
        world.whole("a.rs", "f");
        world.whole("same.rs", "f");
        let given = |path: &str, text: &str| (path.to_owned(), text.to_owned(), "f".to_owned());
        assert_eq!(
            *says.given.lock().unwrap(),
            [
                given("a.rs", "fn f() { 1 }\n"),
                given("a.rs", "fn f() { 2 }\n"),
                given("same.rs", "fn f() {}\n"),
            ]
        );
    }

    /// Its ending decides how it is read, so the same bytes aren't enough.
    #[test]
    fn a_file_that_was_only_renamed_is_read_at_both_paths() {
        let text = "function f() { step(); }\n";
        let (fixture, ends) = change(&[("a.ts", text)], &[("a.tsx", text)]);
        let says = Says::default();
        let world = World::with(&fixture, &ends.head, says.clone());
        world.whole("a.tsx", "f");
        let given = says.given.lock().unwrap();
        let paths: Vec<_> = given.iter().map(|(path, ..)| path.as_str()).collect();
        assert_eq!(paths, ["a.ts", "a.tsx"]);
    }
}

mod what_cannot_be_taken_apart {
    use super::*;

    const REASONS: [NotOpened; 5] = [
        NotOpened::NoBody,
        NotOpened::NotUnderstood,
        NotOpened::TooManySteps,
        NotOpened::TooDeep,
        NotOpened::NoSuchFunction,
    ];

    /// A Function in both Commits, one that goes and one that comes, each in a File of its own.
    fn three() -> (Fixture, PullRequestId) {
        change(
            &[("a.rs", "fn f() { 1 }\n"), ("old.rs", "fn f() { 1 }\n")],
            &[("a.rs", "fn f() { 2 }\n"), ("new.rs", "fn f() { 2 }\n")],
        )
    }

    #[test]
    fn if_only_one_side_cannot_the_other_is_given_and_the_answer_says_which_is_missing() {
        let (fixture, ends) = three();
        for reason in REASONS {
            for (word, missing) in [("1", Side::Base), ("2", Side::Head)] {
                let opener = Says::new(&[(word, Some(reason))]);
                let world = World::with(&fixture, &ends.head, opener);
                let inside = compare(match missing {
                    Side::Base => Sides::Head(called("f")),
                    Side::Head => Sides::Base(called("f")),
                });
                let expected = OpenedFunction::InPart {
                    inside,
                    missing,
                    reason,
                };
                assert_eq!(world.open("a.rs", "f"), Ok(expected));
            }
        }
    }

    /// The two reasons differ, so that neither can stand in for the other.
    #[test]
    fn if_no_side_can_there_is_a_reason_for_each_that_has_it() {
        let (fixture, ends) = three();
        for (at, base) in REASONS.into_iter().enumerate() {
            let head = REASONS[(at + 1) % REASONS.len()];
            let opener = Says::new(&[("1", Some(base)), ("2", Some(head))]);
            let world = World::with(&fixture, &ends.head, opener);
            for (path, sides) in [
                ("a.rs", Sides::Both { base, head }),
                ("old.rs", Sides::Base(base)),
                ("new.rs", Sides::Head(head)),
            ] {
                assert_eq!(world.open(path, "f"), Ok(OpenedFunction::Refused(sides)));
            }
        }
    }

    #[test]
    fn a_method_that_got_a_body_says_that_the_base_has_none() {
        let (fixture, ends) = change(
            &[("a.rs", "trait T { fn f(); }\n")],
            &[("a.rs", "trait T { fn f() { step(); } }\n")],
        );
        let world = World::at(&fixture, &ends.head);
        let OpenedFunction::InPart {
            inside,
            missing,
            reason,
        } = world.open("a.rs", "T::f").unwrap()
        else {
            panic!("it is whole");
        };
        assert_eq!((missing, reason), (Side::Base, NotOpened::NoBody));
        assert_eq!(steps(&inside), [one(Change::OnlyHead, "step")]);
    }

    #[test]
    fn a_function_with_too_many_steps_or_too_deep_ones_says_so() {
        let many = format!("fn f() {{ {} }}\n", "a();".repeat(2_001));
        let deep = format!(
            "fn f() {{ {}a();{} }}\n",
            "if a {".repeat(32),
            "}".repeat(32)
        );
        let (fixture, ends) = change(&[], &[("many.rs", &many), ("deep.rs", &deep)]);
        let world = World::at(&fixture, &ends.head);
        for (path, reason) in [
            ("many.rs", NotOpened::TooManySteps),
            ("deep.rs", NotOpened::TooDeep),
        ] {
            let refused = OpenedFunction::Refused(Sides::Head(reason));
            assert_eq!(world.open(path, "f"), Ok(refused));
        }
    }
}

mod errors {
    use super::*;

    #[test]
    fn with_no_pull_request_open_there_is_nothing_to_open_it_in() {
        let (fixture, ends) = change(&[], &[("a.rs", "fn f() {}\n")]);
        let folder = Folder::new();
        let service = Service::new(DataFolder::at(&folder.0).unwrap(), || ());
        let function = id("a.rs", "f");
        let ask = || service.inside(&function).map(|answer| answer.pull_request);
        assert_eq!(ask(), Err(OpenFunctionError::NotOpen));
        service.open_repository(fixture.folder()).unwrap();
        assert_eq!(ask(), Err(OpenFunctionError::NotOpen));
        service.open_pull_request(&ends.head).unwrap();
        assert_eq!(ask(), Ok(ends));
        // Opening a Repository closes the Pull request.
        service.open_repository(fixture.folder()).unwrap();
        assert_eq!(ask(), Err(OpenFunctionError::NotOpen));
    }

    #[test]
    fn a_blob_that_is_gone_is_an_error_and_the_next_call_tries_again() {
        let (fixture, ends) = change(&[("a.rs", "fn f() { 1 }\n")], &[("a.rs", "fn f() { 2 }\n")]);
        let world = World::at(&fixture, &ends.head);
        let state = world.service.pull_request().unwrap();
        let path = RepoPath::new("a.rs").unwrap();
        for (snapshot, text) in [
            (&state.opened.base, &b"fn f() { 1 }\n"[..]),
            (&state.opened.head, b"fn f() { 2 }\n"),
        ] {
            let blob = snapshot.file(&path).unwrap().blob().as_str().to_owned();
            fixture.remove(&ObjectId::new(&blob)).unwrap();
            let gone = OpenFunctionError::Repo(RepoError::MissingObject(blob));
            assert_eq!(world.open("a.rs", "f"), Err(gone.clone()));
            assert_eq!(world.open("a.rs", "f"), Err(gone));
            fixture.object(ObjectKind::Blob, text).unwrap();
            assert!(world.whole("a.rs", "f").something_else);
        }
    }

    /// Whichever side has none, and though the other could be read.
    #[test]
    fn with_no_thread_to_parse_on_there_is_an_error_and_the_next_call_tries_again() {
        /// Has no thread for a File with this word, the first time.
        struct Busy(&'static str, AtomicU64);

        impl Opener for Busy {
            fn open(
                &self,
                _: &RepoPath,
                bytes: &[u8],
                name: &QualifiedName,
            ) -> Option<Result<Inside, NotOpened>> {
                let is_one = String::from_utf8_lossy(bytes).contains(self.0);
                if is_one && self.1.fetch_add(1, Ordering::Relaxed) == 0 {
                    return None;
                }
                Some(Ok(called(name.as_str())))
            }
        }

        let (fixture, ends) = change(&[("a.rs", "fn f() { 1 }\n")], &[("a.rs", "fn f() { 2 }\n")]);
        for word in ["1", "2"] {
            let opener = Busy(word, AtomicU64::new(0));
            let world = World::with(&fixture, &ends.head, opener);
            let busy = Err(OpenFunctionError::NoThread);
            assert_eq!(world.open("a.rs", "f"), busy);
            world.whole("a.rs", "f");
        }
    }
}

mod security {
    use super::*;

    #[test]
    fn given_a_name_or_a_path_in_neither_snapshot_then_it_is_refused_though_the_checkout_has_it() {
        let text = "fn one() {}\n";
        let (mut fixture, ends) = change(&[], &[("one.rs", text)]);
        // These are in the checkout, and in another Commit. The Pull request has neither.
        for path in ["checkout.rs", ".git/hook.rs"] {
            fs::write(fixture.folder().join(path), text).unwrap();
        }
        let later = FixtureFile::file("later.rs", text);
        fixture.commit(&[&ends.head], "later", &[later]).unwrap();
        // This one the Pull request has, and it was edited since.
        fs::write(
            fixture.folder().join("one.rs"),
            "fn one() { two(); }\nfn two() {}\n",
        )
        .unwrap();
        let world = World::at(&fixture, &ends.head);
        assert_eq!(world.steps("one.rs", "one"), []);

        let unknown = [
            id("checkout.rs", "one"),
            id(".git/hook.rs", "one"),
            id("later.rs", "one"),
            id("one.rs", "two"),
            id("one.rs", "on"),
            id("one.rs", "ne"),
            id("one", "one"),
            BlockId::file(&RepoPath::new("one.rs").unwrap()),
            BlockId::group(&GroupId::Root),
            BlockId::system(),
        ];
        for function in unknown {
            let refused = world.service.inside(&function);
            assert_eq!(refused, Err(OpenFunctionError::UnknownFunction(function)));
        }
    }

    #[test]
    fn given_functions_opened_and_refused_then_nothing_in_the_repository_has_changed() {
        let (fixture, ends) = change(
            &[("a.rs", "fn f() { 1 }\nfn g();\n")],
            &[
                ("a.rs", "fn f() { 2 }\nfn g() {}\n"),
                ("a.ts", "function f() {}\n"),
            ],
        );
        let before = fixture.contents().unwrap();
        let world = World::at(&fixture, &ends.head);
        world.whole("a.rs", "f");
        world.whole("a.ts", "f");
        let in_part = world.open("a.rs", "g").unwrap();
        assert!(matches!(in_part, OpenedFunction::InPart { .. }));
        world.open("a.rs", "h").unwrap_err();
        assert!(fixture.contents().unwrap() == before);
    }
}

/// Has this for a File with a 1 in it, and that for any other.
struct Two(Inside, Inside);

impl Opener for Two {
    fn open(
        &self,
        _: &RepoPath,
        bytes: &[u8],
        _: &QualifiedName,
    ) -> Option<Result<Inside, NotOpened>> {
        let is_base = bytes.contains(&b'1');
        Some(Ok(if is_base { &self.0 } else { &self.1 }.clone()))
    }
}

proptest! {
    #![proptest_config(ProptestConfig { cases: 24, failure_persistence: None, ..Default::default() })]

    /// With what is used, which no Indexer gives yet.
    #[test]
    fn whatever_the_opener_gives_the_answer_is_the_two_compared(
        base in any_inside(),
        head in any_inside(),
    ) {
        let inside = |parts| Inside::new(generated_lines(), parts).unwrap();
        let (base, head) = (inside(base), inside(head));
        let (fixture, ends) = change(
            &[("a.rs", "fn f() { 1 }\n")],
            &[("a.rs", "fn f() { 2 }\n")],
        );
        let world = World::with(&fixture, &ends.head, Two(base.clone(), head.clone()));
        prop_assert_eq!(world.whole("a.rs", "f"), compare(Sides::Both { base, head }));
    }
}
