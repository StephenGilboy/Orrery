//! Which Function a step calls, by Claude's word.

use super::*;

/// A step with this many calls, of which Orrery says this.
fn calling(symbol: Symbol, calls: u32, called: Option<Called>) -> Inside {
    let mut one = step(1, symbol, "f", 1);
    let call = |column| Call {
        place: Place {
            line: LineNumber::new(1).unwrap(),
            column: Column::new(column),
        },
        name: text("f"),
        text: text("f"),
        called: Called::NotKnown,
    };
    one.calls = (0..calls).map(call).collect();
    one.called = called;
    if symbol == Symbol::Diamond {
        one.ways = vec![Way {
            answer: text("yes"),
            leaves: None,
            steps: vec![],
        }];
    }
    inside(vec![one])
}

fn there() -> FunctionDraft {
    at("src/api.ts", "publishPageIndex")
}

fn naming(calls: FunctionDraft) -> ExplanationDraft {
    of_steps(vec![StepDraft {
        calls: Some(calls),
        ..line_for(1, "f")
    }])
}

fn name_at(calls: FunctionDraft, inside: Inside) -> Result<FunctionExplanation, ExplanationError> {
    let known = Known::new(&[(&there(), "")]);
    let taken = hand_in_with(naming(calls), inside, &known);
    assert!(known.read.borrow().is_empty());
    taken
}

#[test]
fn a_function_can_be_named_where_orrery_does_not_know_what_is_called() {
    for (symbol, calls, called) in [
        (Symbol::Cube, 1, Some(Called::Imported)),
        (Symbol::Cube, 1, Some(Called::NotKnown)),
        (Symbol::Cube, 1, None),
        (Symbol::Cube, 3, Some(Called::NotKnown)),
        (Symbol::Diamond, 1, None),
        (Symbol::Funnel, 1, None),
        (Symbol::Wedge, 2, None),
        (Symbol::Hexagon(Each::Loop), 1, None),
        (Symbol::Hexagon(Each::ListCall), 1, None),
    ] {
        let taken = name_at(there(), calling(symbol, calls, called)).unwrap();
        let expected = id("src/api.ts", "publishPageIndex");
        assert_eq!(taken.steps()[0].calls(), Some(&expected));
    }
}

#[test]
fn it_is_refused_where_orrery_knows_and_where_nothing_is_called() {
    let known = Err(wrong_step(1, EntryError::CallIsKnown));
    let in_file = Called::InFile(QualifiedName::new("publishPageIndex").unwrap());
    for called in [Called::InFunction, in_file] {
        let inside = calling(Symbol::Cube, 1, Some(called));
        assert_eq!(name_at(there(), inside), known);
    }
    let nothing = Err(wrong_step(1, EntryError::CallsNothing));
    for symbol in [Symbol::Cube, Symbol::Diamond, Symbol::Funnel] {
        assert_eq!(name_at(there(), calling(symbol, 0, None)), nothing);
    }
}

/// Two things that are wrong with what is called, for each pair that stands next to each other.
#[test]
fn the_first_of_two_things_that_are_wrong_is_named() {
    let refused = |calls, inside| name_at(calls, inside).unwrap_err();
    let gone = || at("src/api.ts", "gone");
    let silent = || calling(Symbol::Cube, 0, None);
    let never = refused(at("/", ""), silent());
    assert_eq!(never, wrong_step(1, EntryError::NotAFunction));
    let nothing = refused(gone(), silent());
    assert_eq!(nothing, wrong_step(1, EntryError::CallsNothing));
    let known = refused(gone(), calling(Symbol::Cube, 1, Some(Called::InFunction)));
    assert_eq!(known, wrong_step(1, EntryError::CallIsKnown));
}

#[test]
fn the_version_has_the_function() {
    let inside = || calling(Symbol::Cube, 1, None);
    for (path, name) in [
        ("src/api.ts", "publishPage"),
        ("src/api.ts", "publishPageIndex#2"),
        ("src/other.ts", "publishPageIndex"),
        ("api.ts", "publishPageIndex"),
    ] {
        let gone = Err(wrong_step(1, EntryError::NoSuchFunction));
        assert_eq!(name_at(at(path, name), inside()), gone, "{path} {name}");
    }
    for (path, name) in [
        ("src/api.ts", ""),
        ("", "publishPageIndex"),
        ("/src/api.ts", "publishPageIndex"),
        ("../src/api.ts", "publishPageIndex"),
        ("src/./api.ts", "publishPageIndex"),
    ] {
        let never = Err(wrong_step(1, EntryError::NotAFunction));
        assert_eq!(name_at(at(path, name), inside()), never, "{path} {name}");
    }
}

#[test]
fn what_orrery_knows_is_what_it_knows_of_the_version_explained() {
    let in_file = Called::InFile(QualifiedName::new("f").unwrap());
    let made = |called| calling(Symbol::Cube, 1, Some(called));
    for (base, head, is_taken) in [
        (in_file.clone(), Called::Imported, true),
        (Called::Imported, in_file, false),
    ] {
        let inside = compare(Sides::Both {
            base: made(base),
            head: made(head),
        });
        let function = claims();
        let of = Explained {
            function: Sides::Both {
                base: &function,
                head: &function,
            },
            inside: &inside,
        };
        let known = Known::new(&[(&there(), "")]);
        let taken = FunctionExplanation::new(naming(there()), "Claude", &of, &known);
        assert_eq!(taken.is_ok(), is_taken);
    }
}

#[test]
fn a_stored_one_fits_while_the_function_is_there_and_something_is_called() {
    let taken = name_at(there(), calling(Symbol::Cube, 1, None)).unwrap();
    let fits = |inside, known: &Known| {
        let inside = compare(Sides::Head(inside));
        taken.fits(&only_head(&claims(), &inside), |one| known.has(one))
    };
    let known = Known::new(&[(&there(), "")]);
    assert!(fits(calling(Symbol::Cube, 1, None), &known));
    assert!(!fits(calling(Symbol::Cube, 0, None), &known));
    assert!(!fits(calling(Symbol::Cube, 1, None), &nothing()));
    // Orrery has learned where the call leads, and the line still has its place.
    let learned = calling(Symbol::Cube, 1, Some(Called::InFunction));
    assert!(fits(learned, &known));
    assert!(known.read.borrow().is_empty());
}
