//! Which Function a step calls, and who says so (D-198, D-201, D-211).

use core_rules::inside::ComparedStep;
use core_rules::walk::{CalledFunction, ToldBy, called_function};

use super::*;

/// A step that calls this once, of which Orrery says this.
fn calling(number: u32, name: &str, called: Option<Called>) -> InnerStep {
    let mut one = step(number, Symbol::Cube, name, number);
    one.calls = vec![call(number, Called::NotKnown)];
    one.called = called;
    one
}

fn call(line: u32, called: Called) -> Call {
    Call {
        place: Place {
            line: LineNumber::new(line).unwrap(),
            column: Column::new(1),
        },
        name: text("f"),
        text: text("f"),
        called,
    }
}

fn in_file(name: &str) -> Called {
    Called::InFile(QualifiedName::new(name).unwrap())
}

/// The Functions that Claude names here.
fn said_file() -> Known {
    Known::new(&[
        (&at("src/api.ts", "first"), ""),
        (&at("src/api.ts", "second"), ""),
    ])
}

/// A line for each of these steps, with what Claude says it calls.
fn naming(steps: &[(u32, &str, Option<&str>)], of: &Explained<'_>) -> FunctionExplanation {
    let steps = steps.iter().map(|&(number, name, calls)| StepDraft {
        calls: calls.map(|calls| at("src/api.ts", calls)),
        ..line_for(number, name)
    });
    FunctionExplanation::new(of_steps(steps.collect()), "Claude", of, &said_file()).unwrap()
}

/// The path, the name and who says so.
fn told(
    step: &ComparedStep,
    side: Side,
    said: Option<&FunctionExplanation>,
) -> Option<(String, String, ToldBy)> {
    // Not the same File in both, as for one that was renamed or that a Function was moved out of.
    let of = match side {
        Side::Base => id("src/old.rs", "f"),
        Side::Head => id("src/new.rs", "f"),
    };
    let called = called_function(step, side, &of, said)?;
    let CalledFunction { path, name, by } = called;
    Some((path.to_string(), name.to_string(), by))
}

fn by(path: &str, name: &str, by: ToldBy) -> Option<(String, String, ToldBy)> {
    Some((path.to_owned(), name.to_owned(), by))
}

fn claude(name: &str) -> Option<(String, String, ToldBy)> {
    by("src/api.ts", name, ToldBy::Narrator)
}

#[test]
fn orrerys_own_answer_goes_before_claudes() {
    let function = claims();
    let once = compare(Sides::Head(inside(vec![calling(1, "f", None)])));
    // It was said when Orrery knew less.
    let said = naming(&[(1, "f", Some("first"))], &only_head(&function, &once));
    let orrery = by("src/new.rs", "own", ToldBy::Orrery);
    for (called, alone, with_claude) in [
        (None, None, claude("first")),
        (Some(Called::NotKnown), None, claude("first")),
        (Some(Called::Imported), None, claude("first")),
        (Some(in_file("own")), orrery.clone(), orrery),
        (Some(Called::InFunction), None, None),
    ] {
        let now = compare(Sides::Head(inside(vec![calling(1, "f", called.clone())])));
        let step = &now.steps[0];
        assert_eq!(told(step, Side::Head, None), alone, "{called:?}");
        assert_eq!(
            told(step, Side::Head, Some(&said)),
            with_claude,
            "{called:?}"
        );
    }
}

/// Orrery's File is that of the Function in that Commit, and the numbers are those of that Commit.
#[test]
fn each_commit_has_its_own_file_and_numbers() {
    let base = vec![calling(1, "a", Some(in_file("own"))), calling(2, "b", None)];
    let head = vec![
        calling(1, "new", None),
        calling(2, "a", Some(in_file("own"))),
        calling(3, "b", None),
    ];
    let list = compare(Sides::Both {
        base: inside(base),
        head: inside(head),
    });
    let function = claims();
    let of = Explained {
        function: Sides::Both {
            base: &function,
            head: &function,
        },
        inside: &list,
    };
    let said = naming(&[(1, "new", Some("first")), (3, "b", Some("second"))], &of);
    let both = |name: &str| {
        let mut steps = list.steps.iter();
        let step = steps.find(|step| {
            let sides = step.step.sides();
            sides.head().is_some_and(|own| own.name.as_str() == name)
        });
        [Side::Base, Side::Head].map(|side| told(step.unwrap(), side, Some(&said)))
    };
    // The base lacks this one, though it has a step with its number.
    assert_eq!(both("new"), [None, claude("first")]);
    let own = |path| by(path, "own", ToldBy::Orrery);
    assert_eq!(both("a"), [own("src/old.rs"), own("src/new.rs")]);
    // What Claude says is of the head alone.
    assert_eq!(both("b"), [None, claude("second")]);
}

#[test]
fn a_step_that_the_explained_version_lacks_calls_nothing_there() {
    let list = compare(Sides::Both {
        base: inside(vec![calling(1, "gone", None)]),
        head: inside(vec![calling(1, "new", None)]),
    });
    let function = claims();
    let of = Explained {
        function: Sides::Both {
            base: &function,
            head: &function,
        },
        inside: &list,
    };
    let said = naming(&[(1, "new", Some("first"))], &of);
    let gone = list
        .steps
        .iter()
        .find(|step| step.step.sides().head().is_none());
    for side in [Side::Base, Side::Head] {
        assert_eq!(told(gone.unwrap(), side, Some(&said)), None);
    }
}

#[test]
fn a_function_that_was_removed_is_explained_as_the_base_had_it() {
    let list = compare(Sides::Base(inside(vec![calling(1, "f", None)])));
    let function = claims();
    let of = Explained {
        function: Sides::Base(&function),
        inside: &list,
    };
    let said = naming(&[(1, "f", Some("first"))], &of);
    let step = &list.steps[0];
    assert_eq!(told(step, Side::Base, Some(&said)), claude("first"));
    assert_eq!(told(step, Side::Head, Some(&said)), None);
}

#[test]
fn a_line_that_names_no_function_and_a_step_without_a_line_say_nothing() {
    let steps = vec![
        calling(1, "f", None),
        calling(2, "g", None),
        calling(3, "h", None),
    ];
    let list = compare(Sides::Head(inside(steps)));
    let function = claims();
    let of = only_head(&function, &list);
    let said = naming(&[(1, "f", None), (3, "h", Some("first"))], &of);
    let told = |place: usize| told(&list.steps[place], Side::Head, Some(&said));
    assert_eq!([told(0), told(1), told(2)], [None, None, claude("first")]);
}

/// Then the step as a whole stays open, also if Orrery knows one of them (D-213).
#[test]
fn claude_can_say_it_for_a_step_with_several_calls() {
    let mut one = calling(1, "f", Some(Called::NotKnown));
    one.lines = lines(1, 2);
    one.calls = vec![call(1, in_file("own")), call(2, Called::NotKnown)];
    let list = compare(Sides::Head(inside(vec![one])));
    let function = claims();
    let said = naming(&[(1, "f", Some("first"))], &only_head(&function, &list));
    let step = &list.steps[0];
    assert_eq!(told(step, Side::Head, None), None);
    assert_eq!(told(step, Side::Head, Some(&said)), claude("first"));
}

/// Orrery says nothing of what the condition calls, and what is in the ways has steps of its own.
#[test]
fn claude_can_say_it_for_a_decision_and_for_a_loop() {
    let yes = Way {
        answer: text("yes"),
        leaves: None,
        steps: vec![],
    };
    for (symbol, ways) in [
        (Symbol::Diamond, vec![yes]),
        (Symbol::Hexagon(Each::Loop), vec![]),
    ] {
        let mut one = calling(1, "f", None);
        (one.symbol, one.ways) = (symbol, ways);
        let list = compare(Sides::Head(inside(vec![one])));
        let function = claims();
        let said = naming(&[(1, "f", Some("first"))], &only_head(&function, &list));
        let step = &list.steps[0];
        assert_eq!(told(step, Side::Head, Some(&said)), claude("first"));
    }
}
