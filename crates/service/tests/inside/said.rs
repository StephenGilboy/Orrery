//! What Claude said comes with an opened Function, and which Functions its steps call (SVC-0018,
//! D-211).

use core_rules::walk::{ExplanationDraft, FunctionDraft, InputDraft, NarratorName, StepDraft};
use service::api::FunctionId;
use service::api::inside::{Explaining, ListedInput, SaidOfFunction, ToldBy};

use super::*;

/// `f` calls what is in it, what is in this File and what Orrery doesn't know. A call gets to it
/// from `into`.
const FILE: &str = "\
fn f(b: u8) {
    let own = || 1;
    own();
    last();
    b.into();
}
fn into() { f(1); }
fn last() {}
";

fn function(path: &str, name: &str) -> FunctionId {
    FunctionId {
        path: RepoPath::new(path).unwrap(),
        name: QualifiedName::new(name).unwrap(),
    }
}

fn draft(path: &str, name: &str) -> FunctionDraft {
    FunctionDraft {
        path: path.to_owned(),
        name: name.to_owned(),
    }
}

/// A line for this step, with the Function that it calls.
fn line(number: u32, name: &str, line: &str, calls: Option<FunctionDraft>) -> StepDraft {
    StepDraft {
        number,
        name: name.to_owned(),
        line: line.to_owned(),
        ends: None,
        holds: None,
        calls,
    }
}

fn lines_of(steps: Vec<StepDraft>) -> ExplanationDraft {
    ExplanationDraft {
        steps,
        ..ExplanationDraft::default()
    }
}

/// All that is said of `f` in these tests.
fn of_f(says: &str) -> ExplanationDraft {
    ExplanationDraft {
        route: vec![draft("a.rs", "into")],
        ..lines_of(vec![line(3, "into", says, Some(draft("a.rs", "into")))])
    }
}

/// What a step is called, and the path, the name and who says so.
type Row = (String, Option<(String, String, ToldBy)>);

fn row(name: &str, called: Option<(&str, &str, ToldBy)>) -> Row {
    let called = called.map(|(path, name, by)| (path.to_owned(), name.to_owned(), by));
    (name.to_owned(), called)
}

/// The steps of the first level that this Commit has.
fn calls(answer: &InsideAnswer, side: Side) -> Vec<Row> {
    let (OpenedFunction::Whole(inside) | OpenedFunction::InPart { inside, .. }) = &*answer.function
    else {
        return vec![];
    };
    let rows = inside.list.steps.iter().filter_map(|step| {
        let sides = step.step.sides();
        let own = match side {
            Side::Base => sides.base(),
            Side::Head => sides.head(),
        };
        let called = answer.said.called(step, side);
        let called = called.map(|it| (it.path.to_string(), it.name.to_string(), it.by));
        Some((own?.name.to_string(), called))
    });
    rows.collect()
}

/// The lines of an explanation that fits, by their steps.
fn said(said: &SaidOfFunction) -> Vec<(u32, String)> {
    let Explaining::Fits(whole) = said.explanation() else {
        panic!("{:?}", said.explanation());
    };
    let lines = whole.steps().iter();
    let lines = lines.map(|step| (step.number().get(), step.line().to_string()));
    lines.collect()
}

impl World {
    fn say(&self, path: &str, name: &str, draft: ExplanationDraft) {
        let id = self.service.pull_request().unwrap().id().clone();
        let function = function(path, name);
        let said = self
            .service
            .explain_function(&id, &function, draft, "Claude");
        said.unwrap();
    }

    fn answer(&self, path: &str, name: &str) -> InsideAnswer {
        self.service.inside(&id(path, name)).unwrap()
    }

    /// The same data folder and Pull request, as another start finds them.
    fn started_again(&self, repository: &Fixture, make: fn(DataFolder) -> Service) -> Service {
        let service = make(DataFolder::at(&self._folder.0).unwrap());
        service.open_repository(repository.folder()).unwrap();
        let head = self.service.pull_request().unwrap().id().head.clone();
        service.open_pull_request(&head).unwrap();
        service
    }
}

#[test]
fn it_is_there_with_who_says_what_each_step_calls_and_the_route() {
    let (fixture, ends) = change(&[], &[("a.rs", FILE)]);
    let world = World::at(&fixture, &ends.head);
    let last = Some(("a.rs", "last", ToldBy::Orrery));
    let before = world.answer("a.rs", "f");
    assert_eq!(before.said.explanation(), &Explaining::Missing);
    let expected = [row("own", None), row("last", last), row("into", None)];
    assert_eq!(calls(&before, Side::Head), expected);

    world.say("a.rs", "f", of_f("Adds it."));
    let after = world.answer("a.rs", "f");
    assert_eq!(said(&after.said), [(3, "Adds it.".to_owned())]);
    let into = Some(("a.rs", "into", ToldBy::Narrator));
    let expected = [row("own", None), row("last", last), row("into", into)];
    assert_eq!(calls(&after, Side::Head), expected);
    assert_eq!(calls(&after, Side::Base), []);
    let Explaining::Fits(whole) = after.said.explanation() else {
        unreachable!();
    };
    assert_eq!(whole.route(), [function("a.rs", "into")]);
    // It leads to the version that is explained, and there is none before it is said.
    assert_eq!(after.said.route(Side::Head), whole.route());
    assert_eq!(after.said.route(Side::Base), []);
    assert_eq!(before.said.route(Side::Head), []);
    // The steps are the same, and nothing is said of another Function.
    assert!(Arc::ptr_eq(&after.function, &before.function));
    let other = world.answer("a.rs", "into");
    assert_eq!(other.said.explanation(), &Explaining::Missing);
}

/// What Claude says of one Function changes nothing at another.
#[test]
fn the_newest_one_is_given_and_the_others_are_as_they_were() {
    let (fixture, ends) = change(&[], &[("a.rs", FILE)]);
    let world = World::at(&fixture, &ends.head);
    world.say("a.rs", "f", of_f("First."));
    let of_into = lines_of(vec![line(1, "f", "Other.", None)]);
    world.say("a.rs", "into", of_into);
    let before = world.answer("a.rs", "into").said;
    world.say("a.rs", "f", of_f("Second."));
    let of_f = world.answer("a.rs", "f").said;
    assert_eq!(said(&of_f), [(3, "Second.".to_owned())]);
    assert_eq!(world.answer("a.rs", "into").said, before);
    assert_eq!(said(&before), [(1, "Other.".to_owned())]);
}

/// Nothing of it is given then, and what Orrery knows is still there.
#[test]
fn one_that_does_not_fit_or_cannot_be_read_is_told_as_that() {
    let (fixture, ends) = change(&[], &[("a.rs", FILE)]);
    let last = Some(("a.rs", "last", ToldBy::Orrery));
    for (sql, expected) in [
        (
            r#"replace(explanation, '"name":"into","line"', '"name":"onto","line"')"#,
            Explaining::DoesNotFit,
        ),
        ("'x'", Explaining::Unreadable),
    ] {
        let world = World::at(&fixture, &ends.head);
        world.say("a.rs", "f", of_f("Adds it."));
        let data = DataFolder::at(&world._folder.0).unwrap();
        let file = data.of_repository(fixture.folder()).unwrap();
        let sqlite = rusqlite::Connection::open(file.join("state.sqlite")).unwrap();
        let old: String = sqlite
            .query_row("SELECT explanation FROM explanations", [], |row| row.get(0))
            .unwrap();
        let sql = format!("UPDATE explanations SET explanation = {sql} WHERE explanation = ?1");
        assert_eq!(sqlite.execute(&sql, [&old]).unwrap(), 1);
        let new: String = sqlite
            .query_row("SELECT explanation FROM explanations", [], |row| row.get(0))
            .unwrap();
        assert_ne!(new, old);
        drop(sqlite);
        let again = world.started_again(&fixture, |data| Service::new(data, || ()));
        let answer = again.inside(&id("a.rs", "f")).unwrap();
        assert_eq!(answer.said.explanation(), &expected);
        assert_eq!(answer.said.route(Side::Head), []);
        assert!(answer.said.can_be_explained());
        let rows = [row("own", None), row("last", last), row("into", None)];
        assert_eq!(calls(&answer, Side::Head), rows);
    }
}

/// `f` is in both Commits. In the head it has a 2, in the base a 1.
#[test]
fn only_a_version_that_opens_has_one() {
    let (fixture, ends) = change(
        &[("a.rs", "fn f() { 1 }\n"), ("old.rs", "fn f() { 1 }\n")],
        &[("a.rs", "fn f() { 2 }\nfn g() { f(); }\n")],
    );
    let world = World::with(&fixture, &ends.head, Says::default());
    let nothing = |words: &[(&'static str, Option<NotOpened>)], path| {
        let world = World::with(&fixture, &ends.head, Says::new(words));
        world.answer(path, "f").said.explanation().clone()
    };
    for path in ["a.rs", "old.rs"] {
        world.say(path, "f", lines_of(vec![line(1, "f", "It.", None)]));
        assert_eq!(said(&world.answer(path, "f").said), [(1, "It.".to_owned())]);
    }
    let with = |make| world.started_again(&fixture, make);
    let no_base = with(|data| refusing(data, &["1"]));
    let no_head = with(|data| refusing(data, &["2"]));
    let neither = with(|data| refusing(data, &["1", "2"]));
    let of = |service: &Service, path| service.inside(&id(path, "f")).unwrap();

    // The head is what is explained, so it doesn't matter that the base can't be opened.
    let answer = of(&no_base, "a.rs");
    assert!(matches!(
        &*answer.function,
        OpenedFunction::InPart {
            missing: Side::Base,
            ..
        }
    ));
    assert_eq!(said(&answer.said), [(1, "It.".to_owned())]);
    // The steps that are there have the same number and name, and it isn't about them.
    let answer = of(&no_head, "a.rs");
    assert!(matches!(
        &*answer.function,
        OpenedFunction::InPart {
            missing: Side::Head,
            ..
        }
    ));
    assert_eq!(answer.said.explanation(), &Explaining::DoesNotFit);
    let answer = of(&neither, "a.rs");
    assert!(matches!(&*answer.function, OpenedFunction::Refused(_)));
    assert_eq!(answer.said.explanation(), &Explaining::DoesNotFit);
    // One that was removed is explained as the base had it.
    assert_eq!(said(&of(&no_head, "old.rs").said), [(1, "It.".to_owned())]);
    let answer = of(&no_base, "old.rs");
    assert_eq!(answer.said.explanation(), &Explaining::DoesNotFit);

    // Not even one that says nothing of a step.
    let route = vec![draft("a.rs", "g")];
    let only_route = ExplanationDraft {
        route,
        ..ExplanationDraft::default()
    };
    world.say("a.rs", "f", only_route);
    assert_eq!(said(&world.answer("a.rs", "f").said), []);
    let answer = of(&with(|data| refusing(data, &["2"])), "a.rs");
    assert_eq!(answer.said.explanation(), &Explaining::DoesNotFit);

    let why = Some(NotOpened::TooDeep);
    for words in [&[("1", why)][..], &[("2", why)], &[("1", why), ("2", why)]] {
        assert_eq!(nothing(words, "a.rs"), Explaining::Missing);
        assert_eq!(nothing(words, "old.rs"), Explaining::Missing);
    }
}

fn refusing(data: DataFolder, words: &[&'static str]) -> Service {
    let words = words.iter().map(|word| (*word, Some(NotOpened::TooDeep)));
    let opener = Says::new(&words.collect::<Vec<_>>());
    Service::with_opener(data, || (), opener)
}

/// The code of `f` or what it became, which calls something in its File and something else.
fn code(name: &str, more: &str) -> String {
    let calls = "    a();\n    b();\n    c();\n    d();\n    e();\n    g();\n    h();\n    i();\n";
    format!("fn {name}() {{\n    last();\n{calls}{more}}}\nfn last() {{}}\n")
}

/// Its steps before are those of the Function that it came from, in the File of that one.
#[test]
fn what_the_old_steps_of_a_moved_function_call_is_in_the_file_that_it_came_from() {
    let (base, head) = (code("old", ""), code("new", "    j();\n"));
    let (fixture, ends) = change(&[("a.rs", &base)], &[("b.rs", &head)]);
    let world = World::at(&fixture, &ends.head);
    let calls_last = Some(draft("b.rs", "last"));
    world.say(
        "b.rs",
        "new",
        lines_of(vec![line(2, "a", "Starts.", calls_last)]),
    );
    let answer = world.answer("b.rs", "new");
    let old = answer.compared_with.as_ref().unwrap();
    assert_eq!(*old.function, function("a.rs", "old"));
    assert_eq!(said(&answer.said), [(2, "Starts.".to_owned())]);
    let at = |side| calls(&answer, side)[..3].to_vec();
    let orrery = |path| Some((path, "last", ToldBy::Orrery));
    let expected = [row("last", orrery("a.rs")), row("a", None), row("b", None)];
    assert_eq!(at(Side::Base), expected);
    let claude = Some(("b.rs", "last", ToldBy::Narrator));
    let expected = [
        row("last", orrery("b.rs")),
        row("a", claude),
        row("b", None),
    ];
    assert_eq!(at(Side::Head), expected);
}

#[test]
fn a_function_in_the_same_file_has_the_path_that_the_file_has_in_each_commit() {
    let (base, head) = (code("f", ""), code("f", "    j();\n"));
    let (fixture, ends) = change(&[("old.rs", &base)], &[("new.rs", &head)]);
    let world = World::at(&fixture, &ends.head);
    let answer = world.answer("new.rs", "f");
    assert_eq!(answer.compared_with, None);
    for (side, path) in [(Side::Base, "old.rs"), (Side::Head, "new.rs")] {
        let last = Some((path, "last", ToldBy::Orrery));
        assert_eq!(calls(&answer, side)[0], row("last", last));
    }
}

/// Two steps with one name, one in a way of a decision and one behind it.
#[test]
fn a_step_in_a_way_has_its_own_line_and_call() {
    let text = "\
fn f(b: u8) {
    if b > 1 {
        b.into();
        last();
    }
    b.into();
}
fn into() {}
fn other() {}
fn last() {}
";
    let (fixture, ends) = change(&[], &[("a.rs", text)]);
    let world = World::at(&fixture, &ends.head);
    let into = |number, name| line(number, "into", name, Some(draft("a.rs", name)));
    world.say(
        "a.rs",
        "f",
        lines_of(vec![into(2, "other"), into(4, "into")]),
    );
    let answer = world.answer("a.rs", "f");
    let OpenedFunction::Whole(inside) = &*answer.function else {
        panic!("it is not whole");
    };
    let [decision, behind] = &inside.list.steps[..] else {
        panic!("{:?}", inside.list.steps);
    };
    let of = |step| {
        let called = answer.said.called(step, Side::Head)?;
        Some((called.name.to_string(), called.by))
    };
    let inner: Vec<_> = decision.ways[0].steps.iter().map(of).collect();
    let claude = |name: &str| Some((name.to_owned(), ToldBy::Narrator));
    let last = Some(("last".to_owned(), ToldBy::Orrery));
    assert_eq!(inner, [claude("other"), last]);
    assert_eq!([of(decision), of(behind)], [None, claude("into")]);
}

/// A call of the Function that the step is in, once as Orrery sees it and once as only Claude does.
#[test]
fn a_function_can_call_itself_by_either_word() {
    let text = "fn f(b: u8) {\n    f(b);\n    b.f();\n}\n";
    let (fixture, ends) = change(&[], &[("a.rs", text)]);
    let world = World::at(&fixture, &ends.head);
    world.say(
        "a.rs",
        "f",
        lines_of(vec![line(2, "f", "Again.", Some(draft("a.rs", "f")))]),
    );
    let by = |by| row("f", Some(("a.rs", "f", by)));
    let expected = [by(ToldBy::Orrery), by(ToldBy::Narrator)];
    assert_eq!(calls(&world.answer("a.rs", "f"), Side::Head), expected);
}

/// So the service doesn't have to keep it, and nothing that a program asks for can push it out.
#[test]
fn it_is_made_again_from_the_same_steps_and_nothing_is_read() {
    let functions: String = (0..70).map(|n| format!("fn f{n}() {{ 2 }}\n")).collect();
    let (fixture, ends) = change(&[("a.rs", "fn f0() { 1 }\n")], &[("a.rs", &functions)]);
    let opener = Says::default();
    let given = opener.given.clone();
    let world = World::with(&fixture, &ends.head, opener);
    let old = world.answer("a.rs", "f0");
    let state = || world.service.pull_request().unwrap();
    assert!(old.said.is_as_in(&state()));
    world.say("a.rs", "f0", lines_of(vec![line(1, "f0", "It.", None)]));
    // More than are kept.
    for number in 1..70 {
        world.answer("a.rs", &format!("f{number}"));
    }
    let read = given.lock().unwrap().len();
    let now = state();
    assert!(!old.said.is_as_in(&now));
    let new = old.said.again(&now).unwrap();
    assert_eq!(said(&new), [(1, "It.".to_owned())]);
    assert!(new.is_as_in(&now));
    // The old one is as it was, and a copy of the state is the same.
    assert_eq!(old.said.explanation(), &Explaining::Missing);
    assert!(new.is_as_in(&now.clone()));
    assert_eq!(given.lock().unwrap().len(), read);
    // What is said of another Function makes nothing old.
    world.say("a.rs", "f1", lines_of(vec![line(1, "f1", "Else.", None)]));
    assert!(new.is_as_in(&state()));
}

/// The old Function and the names are the same as with the steps.
#[test]
fn made_again_it_says_the_same_of_each_call() {
    let (base, head) = (code("old", ""), code("new", "    j();\n"));
    let (fixture, ends) = change(&[("a.rs", &base)], &[("b.rs", &head)]);
    let world = World::at(&fixture, &ends.head);
    let before = world.answer("b.rs", "new");
    let calls_last = Some(draft("b.rs", "last"));
    let lines = vec![line(2, "a", "Starts.", calls_last)];
    world.say("b.rs", "new", lines_of(lines));
    let state = world.service.pull_request().unwrap();
    let again = InsideAnswer {
        said: Arc::new(before.said.again(&state).unwrap()),
        ..before.clone()
    };
    let after = world.answer("b.rs", "new");
    for side in [Side::Base, Side::Head] {
        assert_eq!(calls(&again, side), calls(&after, side));
    }
    assert_ne!(calls(&again, Side::Head), calls(&before, Side::Head));
    assert_eq!(again.said, after.said);
    // Of another Pull request it says nothing.
    let other = change(&[], &[("b.rs", &head)]);
    let other = World::at(&other.0, &other.1.head);
    let state = other.service.pull_request().unwrap();
    assert_eq!(before.said.again(&state), None);
}

/// By the numbers of the explained version, and nothing for the other one, also if that is the old
/// Function of a moved one.
#[test]
fn what_is_said_of_a_step_and_of_an_input_is_for_its_own_version() {
    let calls = "    a();\n    b();\n    c();\n    d();\n    e();\n    g();\n    h();\n    i();\n";
    let code =
        |name: &str, takes: &str, first: &str| format!("fn {name}({takes}) {{\n{first}{calls}}}\n");
    let base = code("old", "lost: u8, kept: u8", "");
    let head = code("new", "kept: u8, added: u8", "    z();\n");
    let (fixture, ends) = change(&[("a.rs", &base)], &[("b.rs", &head)]);
    let world = World::at(&fixture, &ends.head);
    let input = |number, name: &str, holds: &str| InputDraft {
        number,
        name: name.to_owned(),
        holds: holds.to_owned(),
    };
    let inputs = vec![input(1, "kept", "one"), input(2, "added", "two")];
    let steps = vec![line(2, "a", "Starts.", None)];
    world.say(
        "b.rs",
        "new",
        ExplanationDraft {
            steps,
            inputs,
            ..ExplanationDraft::default()
        },
    );
    let answer = world.answer("b.rs", "new");
    assert!(answer.compared_with.is_some());
    let OpenedFunction::Whole(inside) = &*answer.function else {
        panic!("it is not whole");
    };
    assert_eq!(answer.said.side(), Side::Head);
    let lines = |side| {
        let lines = inside.list.steps.iter();
        let lines = lines.filter_map(|step| answer.said.of_step(step, side));
        lines.map(|step| step.line().to_owned()).collect::<Vec<_>>()
    };
    assert_eq!(lines(Side::Head), ["Starts."]);
    assert_eq!(lines(Side::Base), Vec::<String>::new());
    let held = |side| {
        let listed = (1..).filter_map(ListedInput::new).zip(&inside.list.takes);
        let mut held: Vec<_> = listed
            .filter_map(|(listed, input)| {
                let said = answer.said.of_input(listed, side)?;
                let name = input.sides().head()?.name.to_string();
                Some((name, said.holds().to_owned()))
            })
            .collect();
        held.sort();
        held
    };
    let both = [("added", "two"), ("kept", "one")];
    let both = both.map(|(name, holds)| (name.to_owned(), holds.to_owned()));
    assert_eq!(held(Side::Head), both);
    assert_eq!(held(Side::Base), []);
    assert_eq!(answer.said.by().map(NarratorName::as_str), Some("Claude"));
}

/// It has a step in the version that an explanation is about, whether Claude said anything or not.
#[test]
fn a_function_with_a_step_can_be_explained() {
    let (fixture, ends) = change(
        &[
            ("a.rs", "fn lost() { g(); }\nfn got() {}\nfn none() {}\n"),
            ("old.rs", "fn f() { g(1); }\n"),
        ],
        &[(
            "a.rs",
            "fn lost() {}\nfn got() { g(); }\nfn none() { }\nfn new() { g(2); }\n",
        )],
    );
    let world = World::at(&fixture, &ends.head);
    let all = |service: &Service| {
        let of = |path, name| service.inside(&id(path, name)).unwrap().said;
        let own = ["lost", "got", "none", "new"].map(|name| of("a.rs", name));
        let own = own.map(|said| said.can_be_explained());
        (own, of("old.rs", "f").can_be_explained())
    };
    let whole = world.started_again(&fixture, |data| Service::new(data, || ()));
    assert_eq!(all(&whole), ([false, true, false, true], true));
    // Neither File can be taken apart as it is explained.
    let neither = world.started_again(&fixture, |data| refusing(data, &["1", "2"]));
    assert_eq!(all(&neither), ([false; 4], false));
}

/// The last Function of a File that the head lacks, before anything is said and then.
#[test]
fn a_removed_function_is_explained_as_the_base_has_it() {
    let (fixture, ends) = change(
        &[("a.rs", "fn f(a: u8) { g(a) }\nfn caller() { f(1) }\n")],
        &[],
    );
    let world = World::at(&fixture, &ends.head);
    let nothing = world.answer("a.rs", "f").said;
    assert_eq!((nothing.side(), nothing.by()), (Side::Base, None));
    assert!(!nothing.has_an_explanation());
    let mut all = lines_of(vec![line(1, "g", "It.", None)]);
    all.route = vec![draft("a.rs", "caller")];
    world.say("a.rs", "f", all);
    let answer = world.answer("a.rs", "f");
    assert!(answer.said.has_an_explanation() && answer.said.can_be_explained());
    let route = [function("a.rs", "caller")];
    assert_eq!(answer.said.route(Side::Base), route);
    assert_eq!(answer.said.route(Side::Head), []);
    let OpenedFunction::Whole(inside) = &*answer.function else {
        panic!("it is not whole");
    };
    let of = |side| {
        let said = answer.said.of_step(&inside.list.steps[0], side);
        said.map(|said| said.line().to_owned())
    };
    assert_eq!([of(Side::Base), of(Side::Head)], [Some("It.".into()), None]);
}
