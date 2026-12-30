//! The steps as an explanation goes by them (D-210).

use core_rules::inside::{InnerNumber, ListedInput, Source};
use core_rules::walk::Within;

use super::*;

/// Its number, where it stands, its ways and what it uses.
type Row = (
    u32,
    Option<(u32, Option<usize>)>,
    Vec<(String, Option<Leaves>)>,
    Vec<Source>,
);

fn rows(of: &Explained<'_>) -> Vec<Row> {
    let steps = of.steps().into_iter().map(|step| {
        let within = step.within.map(|Within { step, way }| (step.get(), way));
        let ways = step.ways.iter();
        let ways = ways.map(|(answer, leaves)| (answer.to_string(), *leaves));
        (step.own.number.get(), within, ways.collect(), step.uses)
    });
    steps.collect()
}

/// The same from the inside of the one Commit, before anything was compared.
fn written(steps: &[InnerStep], within: Option<(u32, Option<usize>)>, rows: &mut Vec<Row>) {
    for step in steps {
        let number = step.number.get();
        let ways = step.ways.iter();
        let ways = ways.map(|way| (way.answer.to_string(), way.leaves));
        let uses = step.uses.iter().copied();
        rows.push((number, within, ways.collect(), uses.collect()));
        written(&step.inside, Some((number, None)), rows);
        for (place, way) in (1..).zip(&step.ways) {
            written(&way.steps, Some((number, Some(place))), rows);
        }
    }
}

fn way(answer: &str, leaves: Option<Leaves>, steps: Vec<InnerStep>) -> Way {
    Way {
        answer: text(answer),
        leaves,
        steps,
    }
}

fn using(inner: InnerStep, uses: &[Source]) -> InnerStep {
    InnerStep {
        uses: uses.iter().copied().collect(),
        ..inner
    }
}

/// Of the inputs the head has another first one, and of the steps another first one and another
/// first way, so nothing has the number in the list that it has in the head.
fn before_and_after() -> ComparedInside {
    let base = InsideParts {
        steps: vec![
            step(1, Symbol::Cube, "gone", 1),
            InnerStep {
                ways: vec![
                    way("old", None, vec![step(3, Symbol::Cube, "was", 3)]),
                    way("yes", None, vec![]),
                ],
                ..using(
                    step(2, Symbol::Diamond, "ask", 2),
                    &[input(2), from_step(1)],
                )
            },
        ],
        ..plain(&["lost", "kept"])
    };
    let inner = using(step(3, Symbol::Cube, "keep", 3), &[from_step(2), input(2)]);
    let last = using(
        step(4, Symbol::Cube, "send", 4),
        &[input(1), from_step(1), from_step(2)],
    );
    let head = InsideParts {
        steps: vec![
            InnerStep {
                inside: vec![InnerStep {
                    ways: vec![
                        way("yes", Some(Leaves::Call), vec![]),
                        way("new", None, vec![inner]),
                    ],
                    ..using(step(2, Symbol::Diamond, "ask", 2), &[input(1)])
                }],
                ..step(1, Symbol::Funnel, "filter", 1)
            },
            last,
        ],
        ..plain(&["kept", "added"])
    };
    let of = |parts| Inside::new(generated_lines(), parts).unwrap();
    compare(Sides::Both {
        base: of(base),
        head: of(head),
    })
}

#[test]
fn they_have_the_numbers_places_ways_and_uses_of_the_head() {
    let (function, inside) = (claims(), before_and_after());
    let of = Explained {
        function: Sides::Both {
            base: &function,
            head: &function,
        },
        inside: &inside,
    };
    let ways = vec![
        ("yes".to_owned(), Some(Leaves::Call)),
        ("new".to_owned(), None),
    ];
    let expected = [
        (1, None, vec![], vec![]),
        (2, Some((1, None)), ways, vec![input(1)]),
        (3, Some((2, Some(2))), vec![], vec![input(2), from_step(2)]),
        (4, None, vec![], vec![input(1), from_step(1), from_step(2)]),
    ];
    assert_eq!(rows(&of), expected);
    let steps = of.steps();
    let symbols: Vec<_> = steps.iter().map(|step| step.symbol).collect();
    let expected = [Symbol::Funnel, Symbol::Diamond, Symbol::Cube, Symbol::Cube];
    assert_eq!(symbols, expected);
    assert_eq!(steps[3].own.name, text("send"));
    // The same two Commits, for a new Function that came from another one.
    let moved = only_head(&function, &inside);
    assert_eq!(moved.steps(), steps);
}

/// The base has `lost` and `kept`, and the head `kept` and `added`.
#[test]
fn an_input_of_the_list_has_the_number_of_the_explained_version() {
    let (function, inside) = (claims(), before_and_after());
    let names = inside.takes.iter().map(|input| {
        let sides = input.sides();
        sides.head().or(sides.base()).unwrap().name.to_string()
    });
    let names: Vec<_> = names.collect();
    let numbers = |of: Explained<'_>| {
        let listed = (1..).filter_map(ListedInput::new).zip(&names);
        let numbers = listed.map(|(listed, name)| (name.as_str(), of.number_of(listed)));
        let mut numbers: Vec<_> = numbers
            .map(|(name, own)| (name, own.map(InputNumber::get)))
            .collect();
        numbers.sort();
        numbers
    };
    let of_head = [("added", Some(2)), ("kept", Some(1)), ("lost", None)];
    let both = Sides::Both {
        base: &function,
        head: &function,
    };
    let of = |function| Explained {
        function,
        inside: &inside,
    };
    assert_eq!(numbers(of(both)), of_head);
    assert_eq!(numbers(only_head(&function, &inside)), of_head);
    let none = ListedInput::new(4).unwrap();
    assert_eq!(only_head(&function, &inside).number_of(none), None);
}

/// A step that only the other version has is none.
#[test]
fn whether_there_is_any_goes_by_the_explained_version() {
    let function = claims();
    let of = |steps: Vec<InnerStep>| {
        let parts = InsideParts {
            steps,
            ..plain(&[])
        };
        Inside::new(generated_lines(), parts).unwrap()
    };
    let one = || of(vec![step(1, Symbol::Cube, "send", 1)]);
    let none = || of(vec![]);
    for (base, head, expected) in [
        (one(), none(), false),
        (none(), one(), true),
        (one(), one(), true),
        (none(), none(), false),
    ] {
        let of = Explained {
            function: Sides::Both {
                base: &function,
                head: &function,
            },
            inside: &compare(Sides::Both { base, head }),
        };
        assert_eq!(of.has_steps(), expected);
        assert_eq!(of.steps().is_empty(), !expected);
    }
}

#[test]
fn what_is_said_is_found_by_its_number() {
    let steps = vec![line(5), line(2)];
    let inputs = vec![holds(2, "spec"), holds(1, "ctx")];
    let draft = ExplanationDraft {
        steps,
        inputs,
        ..ExplanationDraft::default()
    };
    let said = hand_in(draft, routed()).unwrap();
    let step = |number| said.step(InnerNumber::new(number).unwrap());
    assert_eq!(step(5), Some(&said.steps()[0]));
    assert_eq!(step(2), Some(&said.steps()[1]));
    assert_eq!(step(1), None);
    let input = |number| said.input(InputNumber::new(number).unwrap());
    assert_eq!(input(2), Some(&said.inputs()[0]));
    assert_eq!(input(1), Some(&said.inputs()[1]));
    assert_eq!(input(3), None);
}

proptest! {
    #![proptest_config(ProptestConfig { failure_persistence: None, ..Default::default() })]

    #[test]
    fn they_are_those_of_the_version_that_is_explained(
        base in any_inside(), head in any_inside(),
    ) {
        let function = claims();
        let of = |parts: &InsideParts| Inside::new(generated_lines(), parts.clone()).unwrap();
        let both = compare(Sides::Both { base: of(&base), head: of(&head) });
        let alone = compare(Sides::Base(of(&base)));
        let both = Explained {
            function: Sides::Both { base: &function, head: &function },
            inside: &both,
        };
        let alone = Explained { function: Sides::Base(&function), inside: &alone };
        for (explained, parts) in [(both, &head), (alone, &base)] {
            let mut expected = vec![];
            written(&parts.steps, None, &mut expected);
            prop_assert_eq!(rows(&explained), expected);
        }
    }
}
