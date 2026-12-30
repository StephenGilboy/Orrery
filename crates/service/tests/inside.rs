//! Opening a Function of the open Pull request: what is inside it in both Commits.
#![cfg(test)]
#![cfg(feature = "fixtures")]

#[path = "../../core/tests/insides/after_565.rs"]
mod after_565;
#[path = "../../core/tests/insides/mod.rs"]
mod insides;
#[path = "inside/moved.rs"]
mod moved;
#[path = "inside/said.rs"]
mod said;

use std::collections::BTreeSet;
use std::fs;
use std::path::PathBuf;
use std::sync::atomic::{AtomicU64, Ordering};
use std::sync::mpsc::{Receiver, Sender, channel};
use std::sync::{Arc, Mutex, Once};
use std::thread::{self, ThreadId};
use std::time::Duration;

use core_rules::inside::{compare, place_inside};
use core_rules::model::GroupId;
use git::fixtures::{Fixture, FixtureFile, ObjectId, ObjectKind};
use proptest::prelude::*;
use service::api::inside::{
    Change, ComparedInside, Inside, InsideAnswer, InsideInPlace, NotOpened, OpenFunctionError,
    OpenedFunction, Opener, Sides, Symbol,
};
use service::api::queries::Side;
use service::api::{
    Command, CommitId, Extent, PullRequestId, QualifiedName, RepoError, RepoPath, Service,
    StepNumber,
};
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
    fn whole(&self, path: &str, name: &str) -> InsideInPlace {
        match self.open(path, name) {
            Ok(OpenedFunction::Whole(inside)) => inside,
            other => panic!("{path} {name}: {other:?}"),
        }
    }

    /// The first level of a Function, a step each: what became of it and its name, in the head if
    /// that has it.
    fn steps(&self, path: &str, name: &str) -> Vec<(Change, String)> {
        steps(&self.whole(path, name).list)
    }
}

/// What the Core makes of these: the list, and where everything in it stands.
fn in_place(function: Sides<Inside>) -> InsideInPlace {
    let list = compare(function);
    let placed = place_inside(&list);
    InsideInPlace { list, placed }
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

    /// So that it starts on this line, with what its calls lead to before it.
    fn file(first: u32, function: &str) -> String {
        let before = "use a::ScopeClaims; fn missing_scope() {}";
        format!("{before}{}{function}", "\n".repeat(first as usize - 1))
    }

    /// The written one.
    fn written() -> InsideInPlace {
        let inside = |first: u32, source: &str, parts| {
            let last = first + source.lines().count() as u32 - 1;
            Inside::new(lines(first, last), parts).unwrap()
        };
        let both = in_place(Sides::Both {
            base: inside(FIRST, CLAIMS_FOR_ROUTED, claims_for_routed()),
            head: inside(FIRST_AFTER, CLAIMS_AFTER_565, claims_after_565()),
        });
        let lines = (both.list.uses.len(), both.placed.lines.len());
        assert_eq!(lines, (15, 15));
        both
    }

    #[test]
    fn it_opens_as_the_written_one_in_its_place_with_the_id_of_the_pull_request() {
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
            compared_with,
            ..
        } = world.service.inside(&function).unwrap();
        assert_eq!((pull_request, compared_with), (ends, None));
        assert_eq!(*function, OpenedFunction::Whole(written()));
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
        let step = &world.whole("src/a.rs", "same").list.steps[0];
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

mod what_nothing_on_the_floor_shows {
    use super::*;

    #[test]
    fn a_function_with_nothing_in_it_opens_with_an_empty_floor() {
        let (fixture, ends) = change(&[], &[("a.rs", "fn f() {}\n")]);
        let world = World::at(&fixture, &ends.head);
        let InsideInPlace { list, placed } = world.whole("a.rs", "f");
        assert_eq!((list.steps, list.takes, list.gives), (vec![], vec![], None));
        assert_eq!((placed.steps, placed.takes), (vec![], vec![]));
        assert_eq!((placed.gives, placed.something_else), (None, false));
    }

    #[test]
    fn a_function_that_gives_another_constant_says_that_something_else_changed() {
        let (fixture, ends) = change(
            &[("a.rs", "fn f() { a(); 1 }\nfn g() { 1 }\n")],
            &[("a.rs", "fn f() { a(); 2 }\nfn g() { 1 }\n")],
        );
        let world = World::at(&fixture, &ends.head);
        for (name, expected) in [("f", true), ("g", false)] {
            let InsideInPlace { list, placed } = world.whole("a.rs", name);
            assert_eq!(
                (list.something_else, placed.something_else),
                (expected, expected)
            );
        }
    }
}

mod what_cannot_be_taken_apart {
    use super::*;

    const REASONS: [NotOpened; 6] = [
        NotOpened::NoBody,
        NotOpened::NotUnderstood,
        NotOpened::TooManySteps,
        NotOpened::TooDeep,
        NotOpened::TooMuchUsed,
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
    fn if_only_one_side_cannot_the_other_is_given_in_place_and_the_answer_says_which_is_missing() {
        let (fixture, ends) = three();
        for reason in REASONS {
            for (word, missing) in [("1", Side::Base), ("2", Side::Head)] {
                let opener = Says::new(&[(word, Some(reason))]);
                let world = World::with(&fixture, &ends.head, opener);
                let inside = in_place(match missing {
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
        assert_eq!(steps(&inside.list), [one(Change::OnlyHead, "step")]);
    }

    #[test]
    fn a_function_with_too_many_steps_too_deep_ones_or_too_much_that_they_use_says_so() {
        let many = format!("fn f() {{ {} }}\n", "a();".repeat(2_001));
        let deep = format!(
            "fn f() {{ {}a();{} }}\n",
            "if a {".repeat(32),
            "}".repeat(32)
        );
        let inputs: String = (0..1_001).map(|input| format!("a{input}, ")).collect();
        let much = format!(
            "fn f({}) {{ let all = ({inputs}); {} }}\n",
            inputs.replace(',', ": u8,"),
            "g(all);".repeat(100)
        );
        let (fixture, ends) = change(
            &[],
            &[("many.rs", &many), ("deep.rs", &deep), ("much.rs", &much)],
        );
        let world = World::at(&fixture, &ends.head);
        for (path, reason) in [
            ("many.rs", NotOpened::TooManySteps),
            ("deep.rs", NotOpened::TooDeep),
            ("much.rs", NotOpened::TooMuchUsed),
        ] {
            let refused = OpenedFunction::Refused(Sides::Head(reason));
            assert_eq!(world.open(path, "f"), Ok(refused));
        }
    }
}

/// The code beside the map, and the names in it (SVC-0017).
mod the_code {
    use service::api::inside::{Followed, ListedInput, places_of};
    use service::api::queries::FunctionSource;
    use service::api::{FunctionId, LineMark};

    use super::*;

    /// Its path, its text and its changed lines.
    type Told = (String, String, Vec<(u32, u32)>);

    fn told(source: &FunctionSource) -> Told {
        let changed = source.changed.iter();
        (
            source.function.id.path.as_str().to_owned(),
            source.text.clone(),
            changed
                .map(|range| (range.first().get(), range.last().get()))
                .collect(),
        )
    }

    fn side(path: &str, text: &str, changed: &[(u32, u32)]) -> Told {
        (path.to_owned(), text.to_owned(), changed.to_vec())
    }

    /// What there is of `f` in the File with this path, before and after.
    fn code(base: Files<'_>, head: Files<'_>, path: &str) -> Sides<Told> {
        let (fixture, ends) = change(base, head);
        let world = World::at(&fixture, &ends.head);
        let sources = world.service.function_sources(&id(path, "f")).unwrap();
        for (side, source) in [(Side::Base, sources.base()), (Side::Head, sources.head())] {
            if let Some(source) = source {
                assert_eq!((source.side, &source.pull_request), (side, &ends));
            }
        }
        sources.map(|source| told(&source))
    }

    const OLD: &str = "/// One.\nfn f() {\n    a();\n    b();\n}\n";
    const NEW: &str = "/// One.\nfn f() {\n    a();\n    c();\n    d();\n}\n";

    #[test]
    fn a_changed_function_has_its_text_and_its_changed_lines_in_both() {
        let (base, head) = (format!("use x;\n{OLD}"), format!("use x;\nuse y;\n{NEW}"));
        let code = code(&[("a.rs", &base)], &[("a.rs", &head)], "a.rs");
        let expected = Sides::Both {
            base: side("a.rs", OLD, &[(5, 5)]),
            head: side("a.rs", NEW, &[(6, 7)]),
        };
        assert_eq!(code, expected);
    }

    #[test]
    fn in_a_renamed_file_the_base_has_its_old_path() {
        let rest = "fn g() {\n    g();\n    g();\n    g();\n}\n".repeat(4);
        let (base, head) = (format!("{OLD}{rest}"), format!("{NEW}{rest}"));
        let code = code(&[("old.rs", &base)], &[("new.rs", &head)], "new.rs");
        let expected = Sides::Both {
            base: side("old.rs", OLD, &[(4, 4)]),
            head: side("new.rs", NEW, &[(4, 5)]),
        };
        assert_eq!(code, expected);
    }

    #[test]
    fn one_that_only_one_commit_has_comes_with_that_one() {
        let new = "fn f() {\n    a();\n}\n";
        assert_eq!(
            code(
                &[("a.rs", "use x;\n")],
                &[("a.rs", &format!("use x;\n{new}"))],
                "a.rs"
            ),
            Sides::Head(side("a.rs", new, &[(2, 4)]))
        );
        assert_eq!(
            code(&[], &[("a.rs", new)], "a.rs"),
            Sides::Head(side("a.rs", new, &[(1, 3)]))
        );
        let other = ("b.rs", "fn b() {}\n");
        assert_eq!(
            code(&[("a.rs", new), other], &[other], "a.rs"),
            Sides::Base(side("a.rs", new, &[(1, 3)]))
        );
    }

    #[test]
    fn one_that_did_not_change_has_no_changed_lines() {
        let both = Sides::Both {
            base: side("a.rs", OLD, &[]),
            head: side("a.rs", OLD, &[]),
        };
        // In a File that didn't change, and in one that did.
        let (old, new) = (("b.rs", "fn b() {}\n"), ("b.rs", "fn b() { b(); }\n"));
        assert_eq!(
            code(&[("a.rs", OLD), old], &[("a.rs", OLD), new], "a.rs"),
            both
        );
        let longer = format!("{OLD}fn g() {{}}\n");
        assert_eq!(code(&[("a.rs", OLD)], &[("a.rs", &longer)], "a.rs"), both);
    }

    /// Every Function of the fixture, asked for by its id and by its side, against the whole diff.
    #[test]
    fn the_changed_lines_are_those_that_the_diff_marks() {
        let fixture = service::fixtures::PullRequestFixture::new().unwrap();
        let world = World::at(&fixture.repository, &fixture.head);
        let state = world.service.pull_request().unwrap();
        let mut marked = BTreeSet::new();
        for step in state.opened.steps.as_slice() {
            let nothing = BTreeSet::new();
            let diff = world
                .service
                .diff(step.number(), &nothing, Extent::WholeFile);
            for file in diff.unwrap().files {
                let service::api::queries::FileLines::Runs(runs) = file.lines else {
                    continue;
                };
                for line in runs.iter().flat_map(|run| &run.lines) {
                    let (is_head, number) = match line.mark {
                        LineMark::Added { .. } => (true, line.mark.new_line()),
                        LineMark::Removed { .. } => (false, line.mark.old_line()),
                        LineMark::Context { .. } => continue,
                    };
                    marked.insert((file.path.clone(), is_head, number.unwrap().get()));
                }
            }
        }
        assert!(marked.len() > 10);
        let mut seen = 0;
        for (is_head, side, snapshot) in [
            (false, Side::Base, &state.opened.base),
            (true, Side::Head, &state.opened.head),
        ] {
            for file in snapshot.files() {
                for function in snapshot.functions_in(file.path()) {
                    let source = world.service.function_source(side, &function.id).unwrap();
                    let lines = function.lines.first().get()..=function.lines.last().get();
                    let expected = lines.filter(|line| {
                        // The fixture renames nothing.
                        marked.contains(&(file.path().clone(), is_head, *line))
                    });
                    let changed = source.changed.iter();
                    let changed = changed.flat_map(|it| it.first().get()..=it.last().get());
                    let changed: Vec<_> = changed.collect();
                    assert_eq!(changed, expected.collect::<Vec<_>>(), "{:?}", function.id);
                    seen += changed.len();
                    let block = BlockId::function(&function.id.path, &function.id.name);
                    let both = world.service.function_sources(&block).unwrap();
                    assert_eq!(both.on(side), Some(&source));
                }
            }
        }
        assert!(seen > 10);
    }

    #[test]
    fn what_is_no_function_and_a_service_without_a_pull_request_are_refused() {
        let (fixture, ends) = change(&[("a.rs", OLD)], &[("a.rs", NEW)]);
        let world = World::at(&fixture, &ends.head);
        let path = RepoPath::new("a.rs").unwrap();
        for block in [
            id("a.rs", "g"),
            id("b.rs", "f"),
            BlockId::file(&path),
            BlockId::system(),
        ] {
            let refused = world.service.function_sources(&block);
            assert_eq!(refused, Err(OpenFunctionError::UnknownFunction(block)));
        }
        world.service.open_repository(fixture.folder()).unwrap();
        let refused = world.service.function_sources(&id("a.rs", "f"));
        assert_eq!(refused, Err(OpenFunctionError::NotOpen));
    }

    #[test]
    fn one_that_cannot_be_taken_apart_has_its_code_all_the_same() {
        let text = "trait T {\n    fn f();\n}\n";
        let (fixture, ends) = change(&[], &[("a.rs", text)]);
        let world = World::at(&fixture, &ends.head);
        let refused = OpenedFunction::Refused(Sides::Head(NotOpened::NoBody));
        assert_eq!(world.open("a.rs", "T::f"), Ok(refused));
        let code = world.service.function_sources(&id("a.rs", "T::f")).unwrap();
        let expected = side("a.rs", "    fn f();\n", &[(2, 2)]);
        assert_eq!(code.map(|source| told(&source)), Sides::Head(expected));
    }

    /// From an id on the map to the lit names of each stop, as the window goes.
    #[test]
    fn the_names_of_a_stop_are_found_with_the_service_alone() {
        let body = "fn f(slug: &str, n: u32) -> u32 {\n    let page = load(slug, n);\n    \
                    let kept = page.map(|it| keep(it.slug));\n    store(kept)\n}\n";
        let (fixture, ends) = change(&[("a.rs", "\n")], &[("a.rs", body)]);
        let world = World::at(&fixture, &ends.head);
        let block = id("a.rs", "f");
        let inside = world.whole("a.rs", "f");
        let code = world.service.function_sources(&block).unwrap();
        let code = code.head().unwrap();
        let first = code.function.lines.first().get();
        let lines: Vec<_> = code.text.lines().collect();
        let value: Option<ListedInput> = inside.list.first_value(Side::Head);
        let stops: Vec<Followed> = inside.list.follow(value, Side::Head, None);
        let lit = stops.iter().map(|stop| {
            let step = inside.list.step_at(&stop.id).unwrap();
            let step = step.step.sides().head().unwrap();
            let names = inside.list.names_at(stop, Side::Head);
            let line = lines[(step.lines.first().get() - first) as usize];
            let places = places_of(&names, line).into_iter();
            places.map(|place| line[place].to_owned()).collect()
        });
        let lit: Vec<Vec<String>> = lit.collect();
        assert_eq!(
            lit,
            [vec!["page", "slug"], vec!["kept", "page"], vec!["kept"]]
        );
        let id = FunctionId {
            path: RepoPath::new("a.rs").unwrap(),
            name: QualifiedName::new("f").unwrap(),
        };
        assert_eq!(code.function.id, id);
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
            assert!(world.whole("a.rs", "f").list.something_else);
            // Opened again, or the answer that is kept would do for the other blob too.
            world.service.open_pull_request(&ends.head).unwrap();
        }
    }

    #[test]
    fn a_checkout_that_is_gone_is_an_error_and_not_a_closed_pull_request() {
        let (fixture, ends) = change(&[], &[("a.rs", "fn f() {}\n")]);
        let world = World::at(&fixture, &ends.head);
        let (git, away) = (fixture.folder().join(".git"), fixture.folder().join("away"));
        fs::rename(&git, &away).unwrap();
        let checkout = fixture.folder().canonicalize().unwrap();
        let gone = OpenFunctionError::Repo(RepoError::NotARepository(checkout));
        assert_eq!(world.open("a.rs", "f"), Err(gone));
        fs::rename(&away, &git).unwrap();
        world.whole("a.rs", "f");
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

mod what_is_kept {
    use super::*;

    const NONE: [usize; 0] = [];

    impl Says {
        /// How often it was given something since the last time this was asked.
        fn count(&self) -> usize {
            std::mem::take(&mut *self.given.lock().unwrap()).len()
        }
    }

    /// A Pull request with so many Functions that came, each with this in its body and this behind
    /// it in its File.
    fn many(count: usize, body: &str, behind: &str) -> (Fixture, PullRequestId) {
        let text = format!("fn f() {{ {body} }}\n{behind}\n");
        let paths: Vec<_> = (0..count).map(|at| format!("f{at}.rs")).collect();
        let files: Vec<_> = paths.iter().map(|at| (at.as_str(), &*text)).collect();
        change(&[], &files)
    }

    /// Opens these again, one by one, and says which had to be read.
    fn read_again(world: &World, says: &Says, numbers: &[usize]) -> Vec<usize> {
        let read = |number: &usize| {
            world.open(&format!("f{number}.rs"), "f").unwrap();
            says.count() > 0
        };
        numbers.iter().copied().filter(read).collect()
    }

    #[test]
    fn asked_for_again_it_is_the_same_answer_and_nothing_is_read_or_parsed() {
        let (fixture, ends) = change(
            &[("a.rs", "fn f() { 1 }\nfn g() { 1 }\n")],
            &[("a.rs", "fn f() { 2 }\nfn g() { 2 }\n")],
        );
        let says = Says::default();
        let world = World::with(&fixture, &ends.head, says.clone());
        let first = world.service.inside(&id("a.rs", "f")).unwrap();
        assert_eq!(says.count(), 2);
        fs::remove_dir_all(fixture.folder().join(".git/objects")).unwrap();
        let again = world.service.inside(&id("a.rs", "f")).unwrap();
        assert_eq!((&again, says.count()), (&first, 0));
        assert!(Arc::ptr_eq(&first.function, &again.function));
        world.open("a.rs", "g").unwrap_err();
    }

    #[test]
    fn what_cannot_be_taken_apart_is_kept_too() {
        let (fixture, ends) = change(&[], &[("a.rs", "fn f() {}\n")]);
        let says = Says::new(&[("f", Some(NotOpened::TooDeep))]);
        let world = World::with(&fixture, &ends.head, says.clone());
        let refused = Ok(OpenedFunction::Refused(Sides::Head(NotOpened::TooDeep)));
        assert_eq!(
            (world.open("a.rs", "f"), says.count()),
            (refused.clone(), 1)
        );
        assert_eq!((world.open("a.rs", "f"), says.count()), (refused, 0));
    }

    #[test]
    fn one_with_a_side_that_is_missing_is_kept_too() {
        let (fixture, ends) = change(&[("a.rs", "fn f() { 1 }\n")], &[("a.rs", "fn f() { 2 }\n")]);
        let says = Says::new(&[("1", Some(NotOpened::TooDeep))]);
        let world = World::with(&fixture, &ends.head, says.clone());
        let in_part = Ok(OpenedFunction::InPart {
            inside: in_place(Sides::Head(called("f"))),
            missing: Side::Base,
            reason: NotOpened::TooDeep,
        });
        assert_eq!(
            (world.open("a.rs", "f"), says.count()),
            (in_part.clone(), 2)
        );
        assert_eq!((world.open("a.rs", "f"), says.count()), (in_part, 0));
    }

    #[test]
    fn a_walk_keeps_it_and_whatever_is_opened_next_forgets_it() {
        let (mut fixture, ends) = change(&[], &[("a.rs", "fn f() {}\n")]);
        let files = [
            FixtureFile::file("a.rs", "fn f() {}\n"),
            FixtureFile::file("b.rs", "fn g() {}\n"),
        ];
        let next = fixture.commit(&[&ends.head], "next", &files).unwrap();
        let says = Says::default();
        let world = World::with(&fixture, &ends.head, says.clone());
        let service = &world.service;
        let count = || {
            world.open("a.rs", "f").unwrap();
            says.count()
        };
        assert_eq!(count(), 1);
        let first = Command::SetUnderstood(StepNumber::FIRST);
        service.walk(&ends, first).unwrap();
        assert_eq!(count(), 0);

        service.open_pull_request(&next).unwrap();
        assert_eq!((count(), count()), (1, 0));
        service.open_pull_request(&next).unwrap();
        assert_eq!((count(), count()), (1, 0));
        service.open_repository(fixture.folder()).unwrap();
        world.open("a.rs", "f").unwrap_err();
        service.open_pull_request(&next).unwrap();
        assert_eq!((count(), count()), (1, 0));
    }

    #[test]
    fn of_65_the_one_asked_for_longest_ago_is_let_go() {
        let (fixture, ends) = many(65, "", "");
        let says = Says::default();
        let world = World::with(&fixture, &ends.head, says.clone());
        let all: Vec<_> = (0..64).collect();
        assert_eq!(read_again(&world, &says, &all), all);
        assert_eq!(read_again(&world, &says, &[0, 64]), [64]);
        assert_eq!(read_again(&world, &says, &[0, 2, 63, 64]), NONE);
        assert_eq!(read_again(&world, &says, &[1]), [1]);
    }

    /// Each counts 50 million for its half a million bytes, so there is room for two.
    #[test]
    fn of_long_functions_fewer_are_kept_and_the_length_of_the_file_does_not_count() {
        let long = format!("/* {} */", "-".repeat(500_000));
        for (body, behind, kept) in [(long.as_str(), "", 2), ("", long.as_str(), 7)] {
            let (fixture, ends) = many(7, body, behind);
            let says = Says::default();
            let world = World::with(&fixture, &ends.head, says.clone());
            assert_eq!(read_again(&world, &says, &[0, 1]).len(), 2);
            assert_eq!(read_again(&world, &says, &[0, 1]), NONE);
            read_again(&world, &says, &[2, 3, 4, 5, 6]);
            let first = 7 - kept;
            let newest: Vec<_> = (first..7).collect();
            assert_eq!(read_again(&world, &says, &newest), NONE);
            assert_eq!(
                read_again(&world, &says, &[0]).len(),
                usize::from(first > 0)
            );
        }
    }

    /// Each has 2,000 steps on each side, which count 12.4 million together. With its few bytes there is
    /// room for 10.
    #[test]
    fn of_functions_with_many_steps_fewer_are_kept() {
        struct Steps(Says, Inside);

        impl Opener for Steps {
            fn open(
                &self,
                path: &RepoPath,
                bytes: &[u8],
                name: &QualifiedName,
            ) -> Option<Result<Inside, NotOpened>> {
                self.0.open(path, bytes, name)?.unwrap();
                Some(Ok(self.1.clone()))
            }
        }

        let mut parts = claims_for_routed();
        (parts.takes, parts.left_out) = (vec![], vec![]);
        let step = |number| insides::step(number, Symbol::Cube, "a", 1);
        parts.steps = (1..=2_000).map(step).collect();
        let inside = Inside::new(lines(1, 1), parts).unwrap();

        let paths: Vec<_> = (0..17).map(|at| format!("f{at}.rs")).collect();
        let files = |text| paths.iter().map(move |at| (at.as_str(), text));
        let (fixture, ends) = change(
            &files("fn f() { 1 }\n").collect::<Vec<_>>(),
            &files("fn f() { 2 }\n").collect::<Vec<_>>(),
        );
        let says = Says::default();
        let world = World::with(&fixture, &ends.head, Steps(says.clone(), inside));
        let all: Vec<_> = (0..17).collect();
        assert_eq!(read_again(&world, &says, &all), all);
        assert_eq!(read_again(&world, &says, &all[7..]), NONE);
        assert_eq!(read_again(&world, &says, &[6]), [6]);
    }
}

/// Reads all of an answer as the window can, which knows the service and no other crate. So nothing
/// here may name one, and each struct is taken apart without `..`.
mod with_the_service_alone {
    use service::api::inside::{
        Band, BandKind, Call, Called, CodeText, Column, Compared, ComparedInside, ComparedStep,
        ComparedWay, Each, End, Giver, InnerNumber, InnerPath, Input, InsideAnswer, InsideInPlace,
        Leaves, Line, ListedInput, ListedStep, NotOpened, OpenedFunction, Place, PlacedInside,
        PlacedStep, Presence, Sheet, Sides, StepFloor, StepInCommit, Symbol, Use,
    };
    use service::api::{LineNumber, LineRange, PullRequestId};
    use service::world::{Place as OnFloor, Rectangle};

    fn sign(presence: Presence) -> char {
        match presence {
            Presence::InBoth => '=',
            Presence::OnlyBase => '-',
            Presence::OnlyHead => '+',
        }
    }

    fn change<T>(thing: &Compared<T>) -> String {
        format!("{:?}", thing.change())
    }

    /// As the head has it, or the base if that has none.
    fn newest<T>(sides: &Sides<T>) -> &T {
        match sides {
            Sides::Base(one) | Sides::Head(one) | Sides::Both { head: one, .. } => one,
        }
    }

    fn at(place: OnFloor) -> String {
        let OnFloor {
            x,
            y,
            width,
            depth,
            height,
        } = place;
        format!("{x:.1} {y:.1} {width:.1} {depth:.1} {height:.1}")
    }

    fn piece(rectangle: Rectangle) -> String {
        let Rectangle { x, y, width, depth } = rectangle;
        format!("{x:.0} {y:.0} {width:.0} {depth:.0}")
    }

    fn sheet(sheet: Sheet) -> String {
        let Sheet { place, change } = sheet;
        format!("{change:?} at {}", at(place))
    }

    fn input(input: &Input) -> String {
        let Input { name, written_type } = input;
        let written: Option<&CodeText> = written_type.as_ref();
        format!("{name}: {}", written.unwrap())
    }

    fn call(call: &Call) -> String {
        let Call {
            place,
            name,
            text,
            called,
        } = call;
        let Place { line, column } = *place;
        let (line, column): (LineNumber, Column) = (line, column);
        assert!(!text.as_str().is_empty() && column.get() > 0);
        assert!(!leads(called).is_empty());
        format!("{name} {}", line.get())
    }

    fn leads(called: &Called) -> String {
        match called {
            Called::InFunction => " in this Function".to_owned(),
            Called::InFile(name) => format!(" in this File, {name}"),
            Called::Imported => " imported".to_owned(),
            Called::NotKnown => " not known".to_owned(),
        }
    }

    fn in_commit(step: &StepInCommit) -> String {
        let StepInCommit {
            number,
            name,
            bound_to,
            text,
            lines,
            may_leave,
            calls,
            called,
            only_in_closures,
        } = step;
        let (number, lines): (InnerNumber, LineRange) = (*number, *lines);
        assert!(number.get() > 0 && !text.as_str().is_empty());
        let bound_to = bound_to.iter().map(|to| format!("{to} = "));
        let leaves = may_leave.map_or(String::new(), |it| format!("?{}", left(it)));
        let (first, last) = (lines.first().get(), lines.last().get());
        let calls: Vec<_> = calls.iter().map(call).collect();
        let in_closures: Vec<_> = only_in_closures.iter().map(gives).collect();
        let in_closures = match in_closures.is_empty() {
            true => String::new(),
            false => format!(" ({})", in_closures.join(", ")),
        };
        format!(
            "{}{name}{leaves} {first}-{last} [{}]{}{in_closures}",
            bound_to.collect::<String>(),
            calls.join(", "),
            called.as_ref().map_or(String::new(), leads)
        )
    }

    /// The call has no word.
    fn left(leaves: Leaves) -> &'static str {
        match leaves {
            Leaves::Call => "",
            Leaves::Callback => " callback",
            Leaves::Round => " round",
            Leaves::Loop => " loop",
            Leaves::Switch => " switch",
            Leaves::Block => " block",
            Leaves::Catch => " catch",
        }
    }

    fn symbol(symbol: Symbol) -> &'static str {
        match symbol {
            Symbol::Diamond => "diamond",
            Symbol::Funnel => "funnel",
            Symbol::Hexagon(Each::ListCall) => "hexagon",
            Symbol::Hexagon(Each::Loop) => "loop",
            Symbol::Wedge => "wedge",
            Symbol::Cube => "cube",
        }
    }

    /// The step in its place, with its name and all else from the list, and then what is in it.
    fn step(list: &ComparedInside, placed: &PlacedStep, rows: &mut Vec<String>) {
        let PlacedStep {
            id,
            number,
            symbol: shape,
            place,
            change: became,
            changed_inside,
            floor,
        } = placed;
        let (id, number): (&InnerPath, ListedStep) = (id, *number);
        let ComparedStep {
            number: listed,
            symbol: same_shape,
            step: both,
            changed_inside: same_inside,
            inside,
            ways,
        } = list.step_at(id).unwrap();
        assert_eq!((*listed, same_shape), (number, shape));
        assert_eq!((both.change(), same_inside), (*became, changed_inside));
        rows.push(format!(
            "{id} {} {became:?} {} at {}",
            symbol(*shape),
            in_commit(newest(both.sides())),
            at(*place)
        ));
        match floor {
            None => assert!(inside.is_empty() && ways.is_empty()),
            Some(StepFloor::Steps(steps)) => steps.iter().for_each(|one| step(list, one, rows)),
            Some(StepFloor::Bands(bands)) => {
                assert_eq!(bands.len(), ways.len());
                for (one, way) in bands.iter().zip(ways) {
                    band(list, one, way, rows);
                }
            }
        }
    }

    fn band(list: &ComparedInside, band: &Band, way: &ComparedWay, rows: &mut Vec<String>) {
        let Band {
            kind,
            rectangle,
            answer,
            steps,
        } = band;
        let ComparedWay {
            answer: said,
            leaves: it_leaves,
            steps: listed,
        } = way;
        let kind = match kind {
            BandKind::Asked => "asked".to_owned(),
            BandKind::Way { answer, leaves } => {
                assert_eq!((answer, leaves), (said, it_leaves));
                let leaves = newest(leaves.sides()).map(|it| format!(" leaves{}", left(it)));
                format!("{answer}{}", leaves.unwrap_or_default())
            }
            BandKind::More { ways, changed } => format!("{ways} more {changed}"),
        };
        let (all, left) = (piece(*rectangle), piece(*answer));
        rows.push(format!("{kind} on {all}, {left}"));
        assert_eq!(steps.len(), listed.len());
        steps.iter().for_each(|one| step(list, one, rows));
    }

    fn line(line: &Line) -> String {
        let Line { from, to, presence } = *line;
        let end = |end| match end {
            End::Input(input) => format!("i{}", ListedInput::get(input)),
            End::Step(step) => ListedStep::get(step).to_string(),
            End::More(diamond) => format!("more {}", ListedStep::get(diamond)),
        };
        format!("{} {} to {}", sign(presence), end(from), end(to))
    }

    fn gives(giver: &Giver) -> String {
        match giver {
            Giver::Input(input) => format!("i{}", input.get()),
            Giver::Step(step) => step.to_string(),
        }
    }

    fn used(used: &Use) -> String {
        let Use {
            user,
            giver,
            presence,
        } = *used;
        format!("{} {} to {user}", sign(presence), gives(&giver))
    }

    fn all(inside: &InsideInPlace) -> Vec<String> {
        let InsideInPlace { list, placed } = inside;
        let ComparedInside {
            takes,
            gives,
            steps: listed,
            uses,
            left_out,
            something_else,
        } = list;
        let PlacedInside {
            takes: sheets,
            gives: last,
            steps,
            lines,
            something_else: too,
        } = placed;
        assert_eq!((sheets.len(), steps.len()), (takes.len(), listed.len()));
        assert_eq!(something_else, too);
        let mut rows = vec![format!("something else {too}")];
        for (one, place) in takes.iter().zip(sheets) {
            let (name, place) = (input(newest(one.sides())), sheet(*place));
            assert!(place.starts_with(&change(one)));
            rows.push(format!("{name} {place}"));
        }
        steps.iter().for_each(|one| step(list, one, &mut rows));
        let (gives, last) = (gives.as_ref().unwrap(), sheet(last.unwrap()));
        rows.push(format!("{} {last}", newest(gives.sides())));
        let left_out = left_out.iter().map(|sides| call(newest(sides)));
        rows.push(left_out.collect::<Vec<_>>().join(", "));
        let lines: Vec<_> = lines.iter().map(line).collect();
        // No step is without a place here, so the two say the same.
        assert_eq!(lines, uses.iter().map(used).collect::<Vec<_>>());
        rows.push(lines.join(", "));
        rows
    }

    /// The Function it was asked for, and what came of it.
    pub fn read(answer: &InsideAnswer) -> (PullRequestId, Vec<String>) {
        let InsideAnswer {
            pull_request,
            function,
            compared_with,
            ..
        } = answer;
        assert!(compared_with.is_none());
        let rows = match &**function {
            OpenedFunction::Whole(inside) => all(inside),
            OpenedFunction::InPart {
                inside,
                missing,
                reason,
            } => {
                let mut rows = vec![format!("no {missing:?}: {reason}")];
                rows.extend(all(inside));
                rows
            }
            OpenedFunction::Refused(sides) => {
                let reason: NotOpened = *newest(sides);
                vec![reason.to_string()]
            }
        };
        (pull_request.clone(), rows)
    }
}

#[test]
fn the_window_can_read_all_of_an_answer_with_the_service_alone() {
    let (fixture, ends) = change(&[("a.rs", "fn f() { 1 }\n")], &[("a.rs", "fn f() { 2 }\n")]);
    let inside = |parts| Inside::new(lines(1, 1_000), parts).unwrap();
    let two = Two(inside(claims_for_routed()), inside(claims_after_565()));
    let world = World::with(&fixture, &ends.head, two);
    let answer = world.service.inside(&id("a.rs", "f")).unwrap();
    // The numbers are those that CORE-0012's tests have by hand.
    let (pull_request, rows) = with_the_service_alone::read(&answer);
    assert_eq!(pull_request, ends);
    let expected = [
        "something else false",
        "ctx: &CallContext Same at 0.0 5.5 12.0 9.0 2.0",
        "spec: &ToolSpec Same at 0.0 25.5 12.0 9.0 2.0",
        "now: UnixSeconds Same at 0.0 45.5 12.0 9.0 2.0",
        "1 diamond Same !ctx.token_scopes.allows(required) 469-469 [allows 469] \
         at 16.2 27.0 10.1 6.0 2.0",
        "yes leaves on 0 0 100 30, 0 0 12 30",
        "1.1 cube Same missing_scope 470-470 [missing_scope 470] in this File, missing_scope at 18.3 9.0 20.1 12.0 6.0",
        "no on 0 30 100 30, 0 30 12 30",
        "2 funnel OnlyBase scopes = filter 471-476 [iter 473, filter 474, cloned 475, collect 476] (i2) \
         at 30.6 27.0 10.1 6.0 3.0",
        "2.1 cube OnlyBase scope.motif() == audience 474-474 [motif 474] not known at 5.0 23.0 23.3 14.0 7.0",
        "3 cube Same expires_at = checked_add · and_then? 473-477 \
         [get 474, checked_add 475, ok_or 476, and_then 477] not known at 45.0 27.0 10.1 6.0 3.0",
        "4 cube OnlyHead std::iter::once 483-483 [std::iter::once 483, collect 483] not known \
         at 59.4 27.0 10.1 6.0 3.0",
        "5 cube Changed ScopeClaims::new 478-487 [ScopeClaims::new 478] imported at 73.8 27.0 10.1 6.0 3.0",
        "Result<ScopeClaims, CounterpointError> Same at 88.0 25.5 12.0 9.0 2.0",
        "required_scope 468, Err 470, name 472, motif 472, clone 479, clone 480, clone 481, clone 482, \
         clone 483, clone 486",
        "= i1 to 1, = i2 to 1, = i2 to 2, - i1 to 3, - i2 to 3, - i2 to 4, - 3 to 4, = i3 to 5, \
         + i2 to 6, = i1 to 7, = i2 to 7, = i3 to 7, - 3 to 7, = 5 to 7, + 6 to 7",
    ];
    assert_eq!(rows, expected);
}

mod while_a_function_is_taken_apart {
    use super::*;

    const LIMIT: Duration = Duration::from_secs(60);

    /// Waits with a File that has this word in it, once, until it is let go.
    struct Held {
        word: &'static str,
        reached: Sender<()>,
        let_go: Mutex<Option<Receiver<()>>>,
    }

    impl Opener for Held {
        fn open(
            &self,
            _: &RepoPath,
            bytes: &[u8],
            name: &QualifiedName,
        ) -> Option<Result<Inside, NotOpened>> {
            let is_word = String::from_utf8_lossy(bytes).contains(self.word);
            // The lock is not held while it waits, or the second one would wait for it too.
            let let_go = is_word.then(|| self.let_go.lock().unwrap().take());
            if let Some(let_go) = let_go.flatten() {
                self.reached.send(()).unwrap();
                let_go.recv_timeout(LIMIT).unwrap();
            }
            Some(Ok(called(name.as_str())))
        }
    }

    /// A File of 2 MB, and another. In the next Commit the large one is still there.
    #[test]
    fn everything_else_answers_and_the_answer_is_of_the_pull_request_that_it_was_asked_of() {
        let large = format!("fn f() {{ held(); }}\n// {}\n", "-".repeat(1_990_000));
        let files = |more: &str| {
            [("large.rs", large.as_str()), ("small.rs", more)]
                .map(|(at, text)| FixtureFile::file(at, text))
        };
        let (mut fixture, ends) = change(&[], &[("large.rs", &large), ("small.rs", "fn g() {}\n")]);
        let next = fixture.commit(&[&ends.head], "next", &files("fn g() { 2 }\n"));
        let next = next.unwrap();
        let ((reached, is_reached), (let_go, is_let_go)) = (channel(), channel());
        let opener = Held {
            word: "held",
            reached,
            let_go: Mutex::new(Some(is_let_go)),
        };
        let world = World::with(&fixture, &ends.head, opener);
        let service = &world.service;
        let answer = thread::scope(|scope| {
            // Dropped if this fails, so that the other thread ends.
            let let_go: Sender<()> = let_go;
            let opening = scope.spawn(|| service.inside(&id("large.rs", "f")));
            is_reached.recv_timeout(LIMIT).unwrap();

            assert_eq!(service.pull_request().unwrap().id(), &ends);
            let diff = service.diff(StepNumber::FIRST, &BTreeSet::new(), Extent::Context);
            assert_eq!(diff.unwrap().files.len(), 2);
            assert_eq!(service.world().unwrap().pull_request, ends);
            world.whole("small.rs", "g");
            // The same one, asked for a second time.
            world.whole("large.rs", "f");
            service.open_pull_request(&next).unwrap();
            assert!(!opening.is_finished());
            let_go.send(()).unwrap();
            opening.join().unwrap().unwrap()
        });
        assert_eq!(answer.pull_request, ends);
        // All of this one is new, and in the next Pull request it didn't change.
        let changes = |function: &OpenedFunction| match function {
            OpenedFunction::Whole(inside) => steps(&inside.list),
            other => panic!("{other:?}"),
        };
        assert_eq!(changes(&answer.function), [one(Change::OnlyHead, "f")]);
        assert_eq!(world.steps("large.rs", "f"), [one(Change::Same, "f")]);
    }
}

mod the_log {
    use super::*;

    /// The lines that this test has written since then, without the time each took.
    fn since(before: usize) -> Vec<String> {
        let lines = heard();
        let lines = lines[before..].iter().map(|line| {
            let (start, rest) = line.split_once(" ms=").unwrap();
            let rest = rest.trim_start_matches(|digit: char| digit.is_ascii_digit());
            assert!(rest.starts_with(' '), "{line}");
            format!("{start}{rest}")
        });
        lines.collect()
    }

    #[test]
    fn each_opening_has_one_line_with_the_steps_in_each_commit_and_how_it_went() {
        listen();
        let base = "fn f() { a(); b(); }\nfn went() { a(); }\ntrait T { fn g(); fn h(); }\n";
        let head = "fn f() { a(); b(); c(); }\ntrait T { fn g() { a(); } fn h(); }\n// more\n";
        let (fixture, ends) = change(&[("a.rs", base)], &[("a.rs", head)]);
        let world = World::at(&fixture, &ends.head);
        let before = heard().len();
        for name in ["f", "went", "T::g", "T::h"] {
            world.open("a.rs", name).unwrap();
        }
        let line = |name: &str, rest: &str| {
            format!("INFO a Function function=\"function:a.rs//{name}\" {rest}")
        };
        let expected = [
            line("f", "base_steps=2 head_steps=3 outcome=opened"),
            line("went", "base_steps=1 head_steps=0 outcome=opened"),
            line("T::g", "base_steps=0 head_steps=1 outcome=opened in part"),
            line("T::h", "base_steps=0 head_steps=0 outcome=refused"),
        ];
        assert_eq!(since(before), expected);

        // These are kept, so nothing is opened.
        let before = heard().len();
        world.open("a.rs", "f").unwrap();
        world.open("a.rs", "T::h").unwrap();
        assert_eq!(since(before), [] as [String; 0]);

        world.open("a.rs", "x").unwrap_err();
        let reason = r#"reason="neither Commit has a Function \"function:a.rs//x\"""#;
        let failed = line("x", &format!("outcome=failed {reason}"));
        assert_eq!(since(before), [failed]);

        world.service.open_repository(fixture.folder()).unwrap();
        let before = heard().len();
        world.open("a.rs", "f").unwrap_err();
        assert_eq!(since(before), [] as [String; 0]);
    }

    #[test]
    fn it_says_how_long_the_opening_took() {
        struct Slow;

        impl Opener for Slow {
            fn open(
                &self,
                _: &RepoPath,
                _: &[u8],
                name: &QualifiedName,
            ) -> Option<Result<Inside, NotOpened>> {
                thread::sleep(Duration::from_millis(50));
                Some(Ok(called(name.as_str())))
            }
        }

        listen();
        let (fixture, ends) = change(&[], &[("a.rs", "fn f() {}\n")]);
        let world = World::with(&fixture, &ends.head, Slow);
        world.whole("a.rs", "f");
        let line = heard().pop().unwrap();
        let ms = line.split_once(" ms=").unwrap().1.split_once(' ').unwrap();
        assert!(ms.0.parse::<u64>().unwrap() >= 50, "{line}");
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

    #[test]
    fn given_a_path_with_a_line_break_and_words_in_source_then_the_log_has_whole_lines_without_them()
     {
        listen();
        let path = "a \"b\"\nINFO c.rs";
        let text =
            "/// secret\nfn f(secret: u8) -> u8 { secret(secret); if secret { secret() } }\n";
        let (fixture, ends) = change(&[], &[(path, text)]);
        let world = World::at(&fixture, &ends.head);
        let before = heard().len();
        assert_eq!(world.whole(path, "f").list.steps.len(), 2);
        let unknown = world.open(path, "g").unwrap_err();
        let quoted = r#"neither Commit has a Function "function:a \"b\"\nINFO c.rs//g""#;
        assert_eq!(unknown.to_string(), quoted);
        let lines = heard().split_off(before);
        assert_eq!(lines.len(), 2);
        for line in lines {
            assert!(line.contains(r#"a \"b\"\nINFO c.rs//"#), "{line}");
            assert!(!line.contains('\n') && !line.contains("secret"), "{line}");
        }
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
    fn whatever_the_opener_gives_the_answer_is_the_two_compared_and_placed(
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
        prop_assert_eq!(world.whole("a.rs", "f"), in_place(Sides::Both { base, head }));
    }
}

/// Keeps every log line of this run, written on one line as a logger would, and who wrote it.
struct Lines(Mutex<Vec<(ThreadId, String)>>);

static LINES: Lines = Lines(Mutex::new(Vec::new()));

impl log::Log for Lines {
    fn enabled(&self, _: &log::Metadata) -> bool {
        true
    }

    fn log(&self, record: &log::Record) {
        struct Fields(String);
        impl<'a> log::kv::VisitSource<'a> for Fields {
            fn visit_pair(
                &mut self,
                key: log::kv::Key<'a>,
                value: log::kv::Value<'a>,
            ) -> Result<(), log::kv::Error> {
                self.0 += &format!(" {key}={value}");
                Ok(())
            }
        }
        let mut line = Fields(format!("{} {}", record.level(), record.args()));
        record.key_values().visit(&mut line).unwrap();
        let line = (thread::current().id(), line.0);
        self.0.lock().unwrap().push(line);
    }

    fn flush(&self) {}
}

/// Has to be called before what is to be heard.
fn listen() {
    static ONCE: Once = Once::new();
    ONCE.call_once(|| {
        log::set_logger(&LINES).unwrap();
        log::set_max_level(log::LevelFilter::Trace);
    });
}

/// What this very test has written. Each test has a thread of its own.
fn heard() -> Vec<String> {
    let (all, own) = (LINES.0.lock().unwrap(), thread::current().id());
    let own = all.iter().filter(|(thread, _)| *thread == own);
    own.map(|(_, line)| line.clone()).collect()
}
