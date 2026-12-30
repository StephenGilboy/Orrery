//! What Claude writes about the steps of a Function (D-185, D-201): CORE-0022.
#![cfg(test)]

#[path = "explanations/called.rs"]
mod called;
#[path = "explanations/calls.rs"]
mod calls;
mod insides;
#[path = "explanations/route.rs"]
mod route;
#[path = "explanations/steps.rs"]
mod steps;

use std::cell::RefCell;
use std::collections::BTreeMap;

use core_rules::inside::{
    Call, Called, CodeText, Column, ComparedInside, Each, InnerStep, Input, InputNumber, Inside,
    InsideParts, Leaves, Place, Sides, Symbol, Way, compare,
};
use core_rules::model::{FunctionId, LineNumber, QualifiedName, RepoPath, Side};
use core_rules::walk::{
    EntryError, Explained, ExplanationDraft, ExplanationError, ExplanationText, FunctionDraft,
    FunctionExplanation, Functions, InputDraft, RouteError, StepDraft, name_to_repeat,
};
use insides::{
    CLAIMS_FOR_ROUTED, FIRST, any_inside, any_leaves, claims_for_routed, from_step,
    generated_lines, input, lines, step, text,
};
use proptest::prelude::*;

/// A letter of one byte and one of four.
const LETTERS: [&str; 2] = ["a", "𝄞"];

/// Texts of nothing that can be seen.
const BLANKS: [&str; 5] = ["", " ", "\n\t\u{a0}\u{2028}", "\u{0}\u{7f}", "\u{9f}"];

/// The names of the steps of `claims_for_routed`, by their numbers from 1. The first is a decision
/// whose `yes` ends the call. The values of the third and the fifth have a name.
const NAMES: [&str; 6] = [
    "!ctx.token_scopes.allows(required)",
    "missing_scope",
    "filter",
    "scope.motif() == audience",
    "checked_add · and_then",
    "ScopeClaims::new",
];

fn id(path: &str, name: &str) -> FunctionId {
    FunctionId {
        path: RepoPath::new(path).unwrap(),
        name: QualifiedName::new(name).unwrap(),
    }
}

fn claims() -> FunctionId {
    id("src/calls.rs", "claims_for_routed")
}

fn inside(steps: Vec<InnerStep>) -> Inside {
    let parts = InsideParts {
        steps,
        ..plain(&[])
    };
    Inside::new(generated_lines(), parts).unwrap()
}

/// A Function without steps that takes these.
fn plain(takes: &[&str]) -> InsideParts {
    let takes = takes.iter().map(|name| Input {
        name: text(name),
        written_type: None,
    });
    InsideParts {
        takes: takes.collect(),
        gives: None,
        steps: vec![],
        left_out: vec![],
        text: text("{ }"),
    }
}

fn routed() -> Inside {
    let count = CLAIMS_FOR_ROUTED.lines().count() as u32;
    Inside::new(lines(FIRST, FIRST + count - 1), claims_for_routed()).unwrap()
}

/// A line for this step of `claims_for_routed`.
fn line(number: u32) -> StepDraft {
    line_for(number, NAMES[number as usize - 1])
}

fn line_for(number: u32, name: &str) -> StepDraft {
    StepDraft {
        number,
        name: name.to_owned(),
        line: "What it does.".to_owned(),
        ends: None,
        holds: None,
        calls: None,
    }
}

fn holds(number: u32, name: &str) -> InputDraft {
    InputDraft {
        number,
        name: name.to_owned(),
        holds: "What it is.".to_owned(),
    }
}

fn of_steps(steps: Vec<StepDraft>) -> ExplanationDraft {
    ExplanationDraft {
        steps,
        ..ExplanationDraft::default()
    }
}

fn of_inputs(inputs: Vec<InputDraft>) -> ExplanationDraft {
    ExplanationDraft {
        inputs,
        ..ExplanationDraft::default()
    }
}

/// Hands it in for a Function that only the head has.
fn hand_in(
    draft: ExplanationDraft,
    inside: Inside,
) -> Result<FunctionExplanation, ExplanationError> {
    hand_in_with(draft, inside, &nothing())
}

fn hand_in_with(
    draft: ExplanationDraft,
    inside: Inside,
    functions: &Known,
) -> Result<FunctionExplanation, ExplanationError> {
    let (function, inside) = (claims(), compare(Sides::Head(inside)));
    FunctionExplanation::new(draft, "Claude", &only_head(&function, &inside), functions)
}

/// The Functions of a version with their texts, and the names of those whose text was asked for.
#[derive(Default)]
struct Known {
    texts: BTreeMap<FunctionId, String>,
    read: RefCell<Vec<String>>,
}

impl Known {
    fn new(functions: &[(&FunctionDraft, &str)]) -> Self {
        let texts = functions.iter();
        let texts = texts.map(|(it, text)| (id(&it.path, &it.name), (*text).to_owned()));
        Self {
            texts: texts.collect(),
            read: RefCell::default(),
        }
    }
}

impl Functions for Known {
    type Error = ExplanationError;

    fn has(&self, function: &FunctionId) -> bool {
        self.texts.contains_key(function)
    }

    fn text(&self, function: &FunctionId) -> Result<String, ExplanationError> {
        self.read.borrow_mut().push(function.name.to_string());
        Ok(self.texts[function].clone())
    }
}

/// A version without any other Function.
fn nothing() -> Known {
    Known::default()
}

fn at(path: &str, name: &str) -> FunctionDraft {
    FunctionDraft {
        path: path.to_owned(),
        name: name.to_owned(),
    }
}

fn of_route(route: Vec<FunctionDraft>) -> ExplanationDraft {
    ExplanationDraft {
        route,
        ..ExplanationDraft::default()
    }
}

fn wrong_place(place: usize, why: RouteError) -> ExplanationError {
    ExplanationError::Route { place, why }
}

fn only_head<'a>(function: &'a FunctionId, inside: &'a ComparedInside) -> Explained<'a> {
    Explained {
        function: Sides::Head(function),
        inside,
    }
}

fn wrong_step(number: u32, why: EntryError) -> ExplanationError {
    ExplanationError::Step { number, why }
}

fn wrong_input(number: u32, why: EntryError) -> ExplanationError {
    ExplanationError::Input { number, why }
}

/// One of `claims_for_routed` with all that one can have.
fn full() -> ExplanationDraft {
    ExplanationDraft {
        steps: vec![
            StepDraft {
                line: "Is the permission missing?".to_owned(),
                ends: Some("The call is refused.".to_owned()),
                ..line(1)
            },
            StepDraft {
                line: "Adds a short lifetime.".to_owned(),
                holds: Some("when the pass runs out".to_owned()),
                ..line(5)
            },
            line(4),
        ],
        inputs: vec![holds(3, "now"), holds(1, "ctx")],
        route: vec![],
    }
}

mod taken {
    use super::*;

    #[test]
    fn it_has_its_function_its_version_its_writer_and_all_in_the_order_given() {
        let taken = hand_in(full(), routed()).unwrap();
        assert_eq!(*taken.function(), claims());
        assert_eq!(taken.side(), Side::Head);
        assert_eq!(taken.by().unwrap().as_str(), "Claude");
        assert!(taken.is_generated());

        let steps = taken.steps().iter();
        let steps = steps.map(|it| (it.number().get(), it.line(), it.ends(), it.holds()));
        let expected = [
            (
                1,
                "Is the permission missing?",
                Some("The call is refused."),
                None,
            ),
            (
                5,
                "Adds a short lifetime.",
                None,
                Some("when the pass runs out"),
            ),
            (4, "What it does.", None, None),
        ];
        assert_eq!(steps.collect::<Vec<_>>(), expected);
        let inputs = taken.inputs().iter();
        let inputs: Vec<_> = inputs.map(|it| (it.number().get(), it.holds())).collect();
        assert_eq!(inputs, [(3, "What it is."), (1, "What it is.")]);
    }

    #[test]
    fn a_writer_without_a_name_that_can_be_seen_has_none() {
        let inside = compare(Sides::Head(routed()));
        let function = claims();
        let of = only_head(&function, &inside);
        let taken = FunctionExplanation::new(full(), "\u{202e}", &of, &nothing()).unwrap();
        assert_eq!(taken.by(), None);
    }

    #[test]
    fn texts_are_kept_as_they_were_given() {
        let given = " 'q\"; drop\r\n<b>[x](y)</b>\u{0}\u{202e} ";
        let mut draft = full();
        draft.steps[0].line = given.to_owned();
        draft.steps[0].ends = Some(given.to_owned());
        draft.steps[1].holds = Some(given.to_owned());
        draft.inputs[0].holds = given.to_owned();
        let taken = hand_in(draft, routed()).unwrap();
        assert_eq!(taken.steps()[0].line(), given);
        assert_eq!(taken.steps()[0].ends(), Some(given));
        assert_eq!(taken.steps()[1].holds(), Some(given));
        assert_eq!(taken.inputs()[0].holds(), given);
    }
}

mod limits {
    use super::*;

    fn many(count: u32) -> Inside {
        let steps = (1..=count).map(|number| step(number, Symbol::Cube, "f", number));
        inside(steps.collect())
    }

    fn lines_to(last: u32) -> Vec<StepDraft> {
        (1..=last).map(|number| line_for(number, "f")).collect()
    }

    #[test]
    fn there_are_40_lines_at_most() {
        let taken = hand_in(of_steps(lines_to(40)), many(41)).unwrap();
        assert_eq!(taken.steps().len(), 40);
        let over = ExplanationError::TooManySteps { steps: 41 };
        assert_eq!(hand_in(of_steps(lines_to(41)), many(41)), Err(over));
    }

    #[test]
    fn there_are_20_inputs_at_most() {
        let takes = || Inside::new(generated_lines(), plain(&["a"; 21])).unwrap();
        let to = |last| of_inputs((1..=last).map(|number| holds(number, "a")).collect());
        assert_eq!(hand_in(to(20), takes()).unwrap().inputs().len(), 20);
        let over = ExplanationError::TooManyInputs { inputs: 21 };
        assert_eq!(hand_in(to(21), takes()), Err(over));
    }

    #[test]
    fn one_with_nothing_in_it_is_refused_and_one_with_only_inputs_is_not() {
        let nothing = Err(ExplanationError::Nothing);
        assert_eq!(hand_in(of_steps(vec![]), routed()), nothing);
        assert!(hand_in(of_inputs(vec![holds(2, "spec")]), routed()).is_ok());
        let main = at("src/main.rs", "main");
        let known = Known::new(&[(&main, "fn main() { claims_for_routed() }")]);
        assert!(hand_in_with(of_route(vec![main]), routed(), &known).is_ok());
    }

    /// What is said of `claims_for_routed` with this text at one place, and how it is refused.
    type Put = fn(String) -> ExplanationDraft;

    #[test]
    fn each_text_has_its_own_limit_and_is_not_empty() {
        let line_with = |given| {
            let draft = line(5);
            of_steps(vec![StepDraft {
                line: given,
                ..draft
            }])
        };
        let ends = |ends| {
            let ends = Some(ends);
            of_steps(vec![StepDraft { ends, ..line(1) }])
        };
        let holds_with = |holds| {
            let holds = Some(holds);
            of_steps(vec![StepDraft { holds, ..line(5) }])
        };
        let input = |text| {
            of_inputs(vec![InputDraft {
                holds: text,
                ..holds(2, "spec")
            }])
        };
        let of_step: [(Put, u32, ExplanationText, usize); 3] = [
            (line_with, 5, ExplanationText::Line, 160),
            (ends, 1, ExplanationText::Ends, 100),
            (holds_with, 5, ExplanationText::Holds, 60),
        ];
        let of_step = of_step.map(|(put, number, text, limit)| {
            let refused: fn(u32, EntryError) -> ExplanationError = wrong_step;
            (put, number, text, limit, refused)
        });
        let of_input: (Put, _, _, _, fn(u32, EntryError) -> ExplanationError) =
            (input, 2, ExplanationText::Holds, 60, wrong_input);
        for (put, number, text, limit, refused) in of_step.into_iter().chain([of_input]) {
            for letter in LETTERS {
                for count in [1, limit] {
                    let taken = hand_in(put(letter.repeat(count)), routed());
                    assert!(taken.is_ok(), "{text} {count}: {taken:?}");
                }
                let characters = limit + 1;
                let why = EntryError::TooLong { text, characters };
                let taken = hand_in(put(letter.repeat(characters)), routed());
                assert_eq!(taken, Err(refused(number, why)));
                // White space around a text counts too.
                let around = format!(" {}\n", letter.repeat(limit - 1));
                assert_eq!(hand_in(put(around), routed()), Err(refused(number, why)));
            }
            for blank in BLANKS {
                for blank in [blank.to_owned(), format!("{blank}{}", " ".repeat(200))] {
                    let taken = hand_in(put(blank), routed());
                    assert_eq!(taken, Err(refused(number, EntryError::Empty { text })));
                }
            }
        }
    }

    #[test]
    fn a_step_or_an_input_is_there_once() {
        let twice = hand_in(of_steps(vec![line(3), line(1), line(3)]), routed());
        assert_eq!(twice, Err(wrong_step(3, EntryError::Twice)));
        let twice = of_inputs(vec![holds(2, "spec"), holds(1, "ctx"), holds(2, "spec")]);
        let twice = hand_in(twice, routed());
        assert_eq!(twice, Err(wrong_input(2, EntryError::Twice)));
        // A step and an input can have one number.
        let both = ExplanationDraft {
            steps: vec![line(1)],
            inputs: vec![holds(1, "ctx")],
            route: vec![],
        };
        assert!(hand_in(both, routed()).is_ok());
    }
}

mod its_step {
    use super::*;

    #[test]
    fn each_step_of_each_level_is_found_by_its_number_and_name() {
        for number in 1..=6 {
            let taken = hand_in(of_steps(vec![line(number)]), routed());
            assert!(taken.is_ok(), "{number}: {taken:?}");
        }
    }

    #[test]
    fn a_slip_by_one_is_refused_at_the_first_whose_name_is_another() {
        for (number, name) in [
            (1, NAMES[1]),
            (2, NAMES[0]),
            (6, NAMES[4]),
            (3, "Filter"),
            (3, " filter"),
            (3, "filter "),
        ] {
            let taken = hand_in(of_steps(vec![line_for(number, name)]), routed());
            assert_eq!(taken, Err(wrong_step(number, EntryError::AnotherName)));
        }
        let slipped = (2..=6).map(|number| StepDraft {
            number,
            ..line(number - 1)
        });
        let taken = hand_in(of_steps(slipped.collect()), routed());
        assert_eq!(taken, Err(wrong_step(2, EntryError::AnotherName)));
    }

    #[test]
    fn a_number_that_the_version_does_not_have_is_refused() {
        for number in [0, 7, u32::MAX] {
            let taken = hand_in(of_steps(vec![line_for(number, NAMES[5])]), routed());
            assert_eq!(taken, Err(wrong_step(number, EntryError::NoSuchNumber)));
        }
        for number in [0, 4, u32::MAX] {
            let taken = hand_in(of_inputs(vec![holds(number, "now")]), routed());
            assert_eq!(taken, Err(wrong_input(number, EntryError::NoSuchNumber)));
        }
    }

    #[test]
    fn an_input_is_found_by_its_number_and_name() {
        for (number, name) in [(1, "ctx"), (2, "spec"), (3, "now")] {
            assert!(hand_in(of_inputs(vec![holds(number, name)]), routed()).is_ok());
        }
        for (number, name) in [(1, "spec"), (2, "ctx"), (3, ""), (3, " now"), (3, "now ")] {
            let taken = hand_in(of_inputs(vec![holds(number, name)]), routed());
            assert_eq!(taken, Err(wrong_input(number, EntryError::AnotherName)));
        }
    }

    #[test]
    fn of_a_long_name_the_first_100_characters_are_given_and_no_more() {
        for letter in LETTERS {
            let name = |count| letter.repeat(count);
            for (own, given, is_taken) in [
                (99, 99, true),
                (99, 98, false),
                (100, 100, true),
                (100, 99, false),
                (101, 100, true),
                (101, 101, false),
                (300, 100, true),
                (300, 300, false),
            ] {
                let of_step = inside(vec![step(1, Symbol::Cube, &name(own), 1)]);
                let draft = of_steps(vec![line_for(1, &name(given))]);
                assert_eq!(hand_in(draft, of_step).is_ok(), is_taken, "{own} {given}");
                let takes = plain(&[&name(own)]);
                let takes = Inside::new(generated_lines(), takes).unwrap();
                let draft = of_inputs(vec![holds(1, &name(given))]);
                assert_eq!(hand_in(draft, takes).is_ok(), is_taken, "{own} {given}");
            }
            assert_eq!(name_to_repeat(&text(&name(99))), name(99));
            assert_eq!(name_to_repeat(&text(&name(101))), name(100));
        }
        // Nobody sees a space at the end, so one that the cut leaves there is no part of it.
        let words = format!("{} b", "a".repeat(99));
        assert_eq!(name_to_repeat(&text(&words)), "a".repeat(99));
        let sorts = format!("{} \t\n\u{a0} b", "a".repeat(95));
        assert_eq!(name_to_repeat(&text(&sorts)), "a".repeat(95));
        let before = format!(" {}", "a".repeat(100));
        assert_eq!(name_to_repeat(&text(&before)), &before[..100]);
        assert_eq!(name_to_repeat(&text(" a ")), " a ", "nothing is cut");
        for (given, is_taken) in [
            ("a".repeat(99), true),
            (format!("{} ", "a".repeat(99)), false),
        ] {
            let of_step = inside(vec![step(1, Symbol::Cube, &words, 1)]);
            let taken = hand_in(of_steps(vec![line_for(1, &given)]), of_step);
            assert_eq!(taken.is_ok(), is_taken, "{given:?}");
            let takes = Inside::new(generated_lines(), plain(&[&words])).unwrap();
            let taken = hand_in(of_inputs(vec![holds(1, &given)]), takes);
            assert_eq!(taken.is_ok(), is_taken, "{given:?}");
        }
    }

    fn ways(leaves: Vec<Option<Leaves>>) -> InnerStep {
        let ways = leaves.into_iter().map(|leaves| Way {
            answer: text("a"),
            leaves,
            steps: vec![],
        });
        InnerStep {
            ways: ways.collect(),
            ..step(1, Symbol::Diamond, "f", 1)
        }
    }

    fn with_ends(inner: InnerStep) -> Result<FunctionExplanation, ExplanationError> {
        let ends = Some("It is over.".to_owned());
        let draft = StepDraft {
            ends,
            ..line_for(1, "f")
        };
        hand_in(of_steps(vec![draft]), inside(vec![inner]))
    }

    #[test]
    fn ends_stands_only_at_a_decision_with_a_way_that_ends_the_call() {
        let none = Err(wrong_step(1, EntryError::NothingEnds));
        let others = [
            Leaves::Callback,
            Leaves::Round,
            Leaves::Loop,
            Leaves::Switch,
            Leaves::Block,
            Leaves::Catch,
        ];
        let call = Some(Leaves::Call);
        for leaves in [vec![call], vec![call, None], vec![None, None, call]] {
            assert!(with_ends(ways(leaves)).is_ok());
        }
        for other in others {
            assert_eq!(with_ends(ways(vec![Some(other), None])), none, "{other:?}");
        }
        assert_eq!(with_ends(ways(vec![None])), none);
        for symbol in [
            Symbol::Cube,
            Symbol::Funnel,
            Symbol::Wedge,
            Symbol::Hexagon(Each::Loop),
            Symbol::Hexagon(Each::ListCall),
        ] {
            let may = InnerStep {
                may_leave: call,
                ..step(1, symbol, "f", 1)
            };
            assert_eq!(with_ends(may), none, "{symbol:?}");
        }
        // A `?` in the condition only may leave, and so does a step on a way.
        let may = InnerStep {
            may_leave: call,
            ..ways(vec![None])
        };
        assert_eq!(with_ends(may), none);
        let mut deeper = ways(vec![None]);
        let inner = InnerStep {
            number: step(2, Symbol::Diamond, "g", 2).number,
            ..ways(vec![call])
        };
        deeper.ways[0].steps = vec![inner];
        assert_eq!(with_ends(deeper), none);
    }

    #[test]
    fn holds_stands_only_at_a_step_whose_value_has_a_name() {
        for number in 1..=6 {
            let draft = StepDraft {
                holds: Some("What it is.".to_owned()),
                ..line(number)
            };
            let taken = hand_in(of_steps(vec![draft]), routed());
            if [3, 5].contains(&number) {
                assert!(taken.is_ok());
            } else {
                assert_eq!(taken, Err(wrong_step(number, EntryError::NothingNamed)));
            }
        }
    }
}

mod first {
    use super::*;

    /// Puts right one thing after the other, in the order in which they are looked at.
    #[test]
    fn the_first_that_is_wrong_is_named_in_the_order_of_the_decision() {
        let mut draft = ExplanationDraft {
            steps: vec![line(2); 41],
            inputs: vec![holds(1, "ctx"); 21],
            route: vec![],
        };
        let refused = |draft: &ExplanationDraft| hand_in(draft.clone(), routed()).unwrap_err();
        let (steps, inputs) = (41, 21);
        assert_eq!(refused(&draft), ExplanationError::TooManySteps { steps });
        let (empty, long) = (" ".to_owned(), "a".repeat(161));
        let bad = |line: &str, ends: &str, holds: &str| StepDraft {
            line: line.to_owned(),
            ends: Some(ends.to_owned()),
            holds: Some(holds.to_owned()),
            calls: Some(at("/", "")),
            ..line_for(9, "nothing")
        };
        draft.steps = vec![line(6), bad(&empty, &empty, &empty), line_for(6, &empty)];
        assert_eq!(refused(&draft), ExplanationError::TooManyInputs { inputs });
        draft.route = vec![at("a.rs", "gone"); 9];
        draft.inputs = vec![holds(3, "now"), holds(9, ""), holds(3, "")];
        draft.inputs[1].holds.clear();
        draft.inputs[2].holds.clear();
        let functions = 9;
        assert_eq!(
            refused(&draft),
            ExplanationError::RouteTooLong { functions }
        );
        draft.route.truncate(1);

        let is = |text| EntryError::Empty { text };
        let over = |text| EntryError::TooLong {
            text,
            characters: 161,
        };
        assert_eq!(refused(&draft), wrong_step(9, is(ExplanationText::Line)));
        draft.steps[1] = bad(&long, &empty, &empty);
        assert_eq!(refused(&draft), wrong_step(9, over(ExplanationText::Line)));
        draft.steps[1] = bad("a", &empty, &empty);
        assert_eq!(refused(&draft), wrong_step(9, is(ExplanationText::Ends)));
        draft.steps[1] = bad("a", &long, &empty);
        assert_eq!(refused(&draft), wrong_step(9, over(ExplanationText::Ends)));
        draft.steps[1] = bad("a", "a", &empty);
        assert_eq!(refused(&draft), wrong_step(9, is(ExplanationText::Holds)));
        draft.steps[1] = bad("a", "a", &long);
        assert_eq!(refused(&draft), wrong_step(9, over(ExplanationText::Holds)));
        draft.steps[1] = bad("a", "a", "a");
        assert_eq!(refused(&draft), wrong_step(9, EntryError::NotAFunction));
        draft.steps[1].calls = Some(at("a.rs", "gone"));
        assert_eq!(refused(&draft), wrong_step(9, EntryError::NoSuchNumber));
        draft.steps[1].number = 4;
        assert_eq!(refused(&draft), wrong_step(4, EntryError::AnotherName));
        draft.steps[1].name = NAMES[3].to_owned();
        assert_eq!(refused(&draft), wrong_step(4, EntryError::NothingEnds));
        draft.steps[1].ends = None;
        assert_eq!(refused(&draft), wrong_step(4, EntryError::NothingNamed));
        draft.steps[1].holds = None;
        assert_eq!(refused(&draft), wrong_step(4, EntryError::NoSuchFunction));
        draft.steps[1].calls = None;
        draft.steps[2].line = empty;
        assert_eq!(refused(&draft), wrong_step(6, EntryError::Twice));
        draft.steps.pop();

        assert_eq!(refused(&draft), wrong_input(9, is(ExplanationText::Holds)));
        draft.inputs[1].holds = long;
        assert_eq!(
            refused(&draft),
            wrong_input(9, over(ExplanationText::Holds))
        );
        draft.inputs[1].holds = "a".to_owned();
        assert_eq!(refused(&draft), wrong_input(9, EntryError::NoSuchNumber));
        draft.inputs[1].number = 2;
        assert_eq!(refused(&draft), wrong_input(2, EntryError::AnotherName));
        draft.inputs[1].name = "spec".to_owned();
        assert_eq!(refused(&draft), wrong_input(3, EntryError::Twice));
        draft.inputs.pop();
        assert_eq!(refused(&draft), wrong_place(1, RouteError::NoSuchFunction));
        draft.route.pop();
        assert!(hand_in(draft, routed()).is_ok());
    }

    #[test]
    fn the_number_is_the_one_given_wherever_it_stands() {
        let wrong = |number| line_for(number, "another");
        for (steps, first) in [
            (vec![wrong(5), wrong(1), line(3)], 5),
            (vec![line(6), wrong(3), wrong(1)], 3),
            (vec![line(6), line(1), wrong(4)], 4),
        ] {
            let taken = hand_in(of_steps(steps), routed());
            assert_eq!(taken, Err(wrong_step(first, EntryError::AnotherName)));
        }
        let taken = hand_in(
            of_inputs(vec![holds(3, "now"), holds(2, "a"), holds(1, "a")]),
            routed(),
        );
        assert_eq!(taken, Err(wrong_input(2, EntryError::AnotherName)));
    }

    #[test]
    fn no_refusal_has_a_text_that_was_handed_in() {
        let secret = "s3cr3t";
        let long = secret.repeat(50);
        let mut drafts = vec![
            of_steps(vec![line_for(1, secret)]),
            of_steps(vec![line_for(99, secret)]),
            of_inputs(vec![holds(1, secret)]),
        ];
        let mut with = |change: fn(&mut StepDraft, String)| {
            let mut one = line(1);
            change(&mut one, long.clone());
            drafts.push(of_steps(vec![one]));
        };
        with(|one, text| one.line = text);
        with(|one, text| one.ends = Some(text));
        with(|one, text| one.holds = Some(text));
        with(|one, text| one.calls = Some(at("a.rs", &text)));
        with(|one, text| one.calls = Some(at(&format!("/{text}"), "a")));
        drafts.push(of_route(vec![at("a.rs", secret)]));
        drafts.push(of_route(vec![at(&format!("../{secret}"), "a")]));
        for draft in drafts {
            let error = hand_in(draft, routed()).unwrap_err();
            assert!(!format!("{error} {error:?}").contains(secret), "{error}");
        }
    }

    #[test]
    fn a_refusal_says_in_words_what_to_mend() {
        let text = ExplanationText::Ends;
        for (error, words) in [
            (ExplanationError::Nothing, "there is nothing in it"),
            (
                ExplanationError::TooManySteps { steps: 41 },
                "it has lines for 41 steps, and 40 is the most",
            ),
            (
                ExplanationError::TooManyInputs { inputs: 21 },
                "it is about 21 inputs, and 20 is the most",
            ),
            (
                wrong_step(
                    3,
                    EntryError::TooLong {
                        text,
                        characters: 101,
                    },
                ),
                "step 3: `ends` has 101 characters, and 100 is the most",
            ),
            (
                wrong_input(2, EntryError::AnotherName),
                "input 2: its name is not the one that was given",
            ),
            (
                ExplanationError::RouteTooLong { functions: 9 },
                "its route has 9 Functions, and 8 is the most",
            ),
            (
                wrong_step(4, EntryError::CallIsKnown),
                "step 4: it has `calls`, and Orrery knows what it calls",
            ),
            (
                wrong_place(2, RouteError::NotNamed),
                "place 2 of the route: no Function before it in the route has its name in its text",
            ),
        ] {
            assert_eq!(error.to_string(), words);
        }
    }
}

mod version {
    use super::*;

    /// `a` and `b` before, and `n`, `b` and `a` after, so the numbers of all differ.
    fn both() -> ComparedInside {
        let made = |names: &[&str]| {
            let steps = names.iter().zip(1..);
            let steps = steps.map(|(name, number)| step(number, Symbol::Cube, name, number));
            let parts = InsideParts {
                steps: steps.collect(),
                ..plain(names)
            };
            Inside::new(generated_lines(), parts).unwrap()
        };
        compare(Sides::Both {
            base: made(&["a", "b", "old"]),
            head: made(&["n", "b", "a"]),
        })
    }

    #[test]
    fn it_is_of_the_head_if_that_has_the_function_with_the_numbers_there() {
        let (old, new) = (id("src/old.rs", "f"), id("src/new.rs", "f"));
        let inside = both();
        let function = Sides::Both {
            base: &old,
            head: &new,
        };
        let of = Explained {
            function,
            inside: &inside,
        };
        assert_eq!((of.side(), of.id()), (Side::Head, &new));
        let inputs = of.inputs().map(|(number, it)| (number, it.name.as_str()));
        let number = |number| InputNumber::new(number).unwrap();
        let expected = [(number(1), "n"), (number(2), "b"), (number(3), "a")];
        assert_eq!(inputs.collect::<Vec<_>>(), expected);

        for (number, name, is_there) in [
            (1, "n", true),
            (2, "b", true),
            (3, "a", true),
            (1, "a", false),
            (3, "old", false),
            (4, "old", false),
        ] {
            let of_step = of_steps(vec![line_for(number, name)]);
            let of_input = of_inputs(vec![holds(number, name)]);
            for draft in [of_step, of_input] {
                let taken = FunctionExplanation::new(draft, "Claude", &of, &nothing());
                assert_eq!(taken.is_ok(), is_there, "{number} {name}");
                if let Ok(taken) = taken {
                    assert_eq!((taken.side(), taken.function()), (Side::Head, &new));
                }
            }
        }
    }

    #[test]
    fn it_is_of_the_base_if_the_head_lacks_the_function() {
        let (function, inside) = (claims(), compare(Sides::Base(routed())));
        let of = Explained {
            function: Sides::Base(&function),
            inside: &inside,
        };
        let taken = FunctionExplanation::new(full(), "Claude", &of, &nothing()).unwrap();
        assert_eq!((taken.side(), taken.function()), (Side::Base, &function));
        assert!(taken.fits(&of, |one| nothing().has(one)));
    }

    #[test]
    fn a_way_that_ends_the_call_only_before_has_no_ends() {
        let decision = |leaves| InnerStep {
            ways: vec![Way {
                answer: text("yes"),
                leaves,
                steps: vec![],
            }],
            ..step(1, Symbol::Diamond, "f", 1)
        };
        let named = |bound: Option<&str>| InnerStep {
            bound_to: bound.map(CodeText::new),
            ..step(2, Symbol::Cube, "g", 2)
        };
        let function = claims();
        let inside = compare(Sides::Both {
            base: inside(vec![decision(Some(Leaves::Call)), named(Some("x"))]),
            head: inside(vec![decision(None), named(None)]),
        });
        let of = Explained {
            function: Sides::Both {
                base: &function,
                head: &function,
            },
            inside: &inside,
        };
        let mut one = line_for(1, "f");
        one.ends = Some("It is over.".to_owned());
        let taken = FunctionExplanation::new(of_steps(vec![one]), "Claude", &of, &nothing());
        assert_eq!(taken, Err(wrong_step(1, EntryError::NothingEnds)));
        let mut two = line_for(2, "g");
        two.holds = Some("What it is.".to_owned());
        let taken = FunctionExplanation::new(of_steps(vec![two]), "Claude", &of, &nothing());
        assert_eq!(taken, Err(wrong_step(2, EntryError::NothingNamed)));
    }

    /// The decision is in both Commits, and the way that ended the call is gone from the head.
    #[test]
    fn a_way_that_only_the_base_has_gives_no_ends() {
        let decision = |ways: &[(&str, Option<Leaves>)]| {
            let ways = ways.iter().map(|&(answer, leaves)| Way {
                answer: text(answer),
                leaves,
                steps: vec![],
            });
            inside(vec![InnerStep {
                ways: ways.collect(),
                ..step(1, Symbol::Diamond, "f", 1)
            }])
        };
        let (yes, no) = (("yes", Some(Leaves::Call)), ("no", None));
        let function = claims();
        for (base, head, taken) in [
            (&[yes, no][..], &[no][..], Err(EntryError::NothingEnds)),
            (&[no], &[yes, no], Ok(())),
        ] {
            let (base, head) = (decision(base), decision(head));
            let inside = compare(Sides::Both { base, head });
            assert_eq!(inside.steps.len(), 1, "both Commits have the decision");
            assert_eq!(inside.steps[0].ways.len(), 2);
            let of = Explained {
                function: Sides::Both {
                    base: &function,
                    head: &function,
                },
                inside: &inside,
            };
            let mut draft = line_for(1, "f");
            draft.ends = Some("It is over.".to_owned());
            let said = FunctionExplanation::new(of_steps(vec![draft]), "Claude", &of, &nothing());
            assert_eq!(said.map(|_| ()), taken.map_err(|why| wrong_step(1, why)));
        }
    }

    /// The head has the Function too, and couldn't be taken apart.
    #[test]
    fn nothing_can_stand_at_steps_that_only_the_base_has() {
        let (function, inside) = (claims(), compare(Sides::Base(routed())));
        let of = Explained {
            function: Sides::Both {
                base: &function,
                head: &function,
            },
            inside: &inside,
        };
        let taken = FunctionExplanation::new(of_steps(vec![line(1)]), "Claude", &of, &nothing());
        assert_eq!(taken, Err(wrong_step(1, EntryError::NoSuchNumber)));
        assert_eq!(of.inputs().count(), 0);
    }
}

mod read_again {
    use super::*;

    fn fits(taken: &FunctionExplanation, inside: InsideParts) -> bool {
        let count = CLAIMS_FOR_ROUTED.lines().count() as u32;
        let inside = Inside::new(lines(FIRST, FIRST + count - 1), inside).unwrap();
        taken.fits(
            &only_head(&claims(), &compare(Sides::Head(inside))),
            |one| nothing().has(one),
        )
    }

    #[test]
    fn it_fits_the_same_steps() {
        let taken = hand_in(full(), routed()).unwrap();
        assert!(fits(&taken, claims_for_routed()));
    }

    #[test]
    fn it_does_not_fit_steps_with_other_numbers() {
        let taken = hand_in(of_steps(vec![line(5)]), routed()).unwrap();
        let mut one_less = claims_for_routed();
        let filter = &mut one_less.steps[1];
        filter.inside.clear();
        filter.only_in_closures.clear();
        one_less.steps[2].number = step(4, Symbol::Cube, "", 1).number;
        one_less.steps[3].number = step(5, Symbol::Cube, "", 1).number;
        one_less.steps[3].uses = [input(1), from_step(4)].into();
        assert!(!fits(&taken, one_less.clone()));
        let before = hand_in(of_steps(vec![line(1), line(3)]), routed()).unwrap();
        assert!(fits(&before, one_less));
    }

    #[test]
    fn it_does_not_fit_if_one_thing_has_lost_its_place() {
        let taken = hand_in(full(), routed()).unwrap();
        let changes: [fn(&mut InsideParts); 6] = [
            |parts| parts.steps[0].name = text("!allows"),
            |parts| parts.steps[1].inside[0].name = text("motif"),
            |parts| parts.steps[0].ways[0].leaves = Some(Leaves::Callback),
            |parts| parts.steps[2].bound_to = None,
            |parts| parts.takes[2].name = text("then"),
            |parts| parts.takes.swap(0, 1),
        ];
        for (at, change) in changes.into_iter().enumerate() {
            let mut parts = claims_for_routed();
            change(&mut parts);
            assert!(!fits(&taken, parts), "{at}");
        }
        // Nothing is said about these.
        let others: [fn(&mut InsideParts); 3] = [
            |parts| parts.steps[3].name = text("another"),
            |parts| parts.steps[1].bound_to = None,
            |parts| parts.takes[1].name = text("another"),
        ];
        for change in others {
            let mut parts = claims_for_routed();
            change(&mut parts);
            assert!(fits(&taken, parts));
        }
    }

    #[test]
    fn it_does_not_fit_another_function_or_version() {
        let taken = hand_in(full(), routed()).unwrap();
        let (own, head) = (claims(), compare(Sides::Head(routed())));
        for other in [
            id("src/calls.rs", "claims"),
            id("src/other.rs", "claims_for_routed"),
        ] {
            assert!(!taken.fits(&only_head(&other, &head), |one| nothing().has(one)));
        }
        let base = compare(Sides::Base(routed()));
        let of_base = Explained {
            function: Sides::Base(&own),
            inside: &base,
        };
        assert!(!taken.fits(&of_base, |one| nothing().has(one)));
        let old = FunctionExplanation::new(full(), "Claude", &of_base, &nothing()).unwrap();
        let both = compare(Sides::Both {
            base: routed(),
            head: routed(),
        });
        let of_both = Explained {
            function: Sides::Both {
                base: &own,
                head: &own,
            },
            inside: &both,
        };
        assert!(taken.fits(&of_both, |one| nothing().has(one)));
        assert!(!old.fits(&of_both, |one| nothing().has(one)));
        let in_part = Explained {
            inside: &base,
            ..of_both
        };
        assert!(!taken.fits(&in_part, |one| nothing().has(one)));
    }
}

mod json {
    use serde_json::{Value, from_str, from_value, json, to_string};

    use super::*;

    const STORED: &str = concat!(
        r#"{"function":{"path":"src/calls.rs","name":"claims_for_routed"},"side":"head","steps":["#,
        r#"{"number":1,"name":"!ctx.token_scopes.allows(required)","line":"Is the permission missing?","ends":"The call is refused.","holds":null,"calls":null},"#,
        r#"{"number":5,"name":"checked_add · and_then","line":"Adds a short lifetime.","ends":null,"holds":"when the pass runs out","calls":{"path":"src/time.rs","name":"later"}},"#,
        r#"{"number":4,"name":"scope.motif() == audience","line":"What it does.","ends":null,"holds":null,"calls":null}],"#,
        r#""inputs":[{"number":3,"name":"now","holds":"What it is."},{"number":1,"name":"ctx","holds":"What it is."}],"#,
        r#""route":[{"path":"src/main.rs","name":"main"},{"path":"src/calls.rs","name":"serve"}],"#,
        r#""by":"Claude","generated":true}"#,
    );

    /// The Functions that the stored one names.
    fn known() -> Known {
        let serving = "fn serve() { claims_for_routed() }";
        Known::new(&[
            (&at("src/time.rs", "later"), ""),
            (&at("src/main.rs", "main"), "fn main() { serve() }"),
            (&at("src/calls.rs", "serve"), serving),
        ])
    }

    fn stored() -> Value {
        from_str(STORED).unwrap()
    }

    fn read(value: Value) -> Result<FunctionExplanation, serde_json::Error> {
        from_value(value)
    }

    #[test]
    fn the_stored_text_never_changes() {
        let mut draft = full();
        draft.steps[1].calls = Some(at("src/time.rs", "later"));
        draft.route = vec![at("src/main.rs", "main"), at("src/calls.rs", "serve")];
        let taken = hand_in_with(draft, routed(), &known()).unwrap();
        assert_eq!(to_string(&taken).unwrap(), STORED);
        assert_eq!(from_str::<FunctionExplanation>(STORED).unwrap(), taken);
    }

    #[test]
    fn what_is_not_there_is_null_or_an_empty_list() {
        let (function, inside) = (claims(), compare(Sides::Base(routed())));
        let of = Explained {
            function: Sides::Base(&function),
            inside: &inside,
        };
        let taken = |draft| FunctionExplanation::new(draft, "", &of, &nothing()).unwrap();
        let only_steps = json!({
            "function": {"path": "src/calls.rs", "name": "claims_for_routed"},
            "side": "base",
            "steps": [{
                "number": 2, "name": "missing_scope", "line": "What it does.",
                "ends": null, "holds": null, "calls": null,
            }],
            "inputs": [],
            "route": [],
            "by": null,
            "generated": true,
        });
        let steps = taken(of_steps(vec![line(2)]));
        assert_eq!(serde_json::to_value(&steps).unwrap(), only_steps);
        assert_eq!(read(only_steps).unwrap(), steps);
        let inputs = taken(of_inputs(vec![holds(2, "spec")]));
        let written = serde_json::to_value(&inputs).unwrap();
        assert_eq!(written["steps"], json!([]));
        assert_eq!(read(written).unwrap(), inputs);
    }

    #[test]
    fn a_field_that_is_left_out_is_refused_and_so_is_null_for_a_list() {
        for (within, fields) in [
            (
                "",
                &[
                    "function",
                    "side",
                    "steps",
                    "inputs",
                    "route",
                    "by",
                    "generated",
                ][..],
            ),
            ("/function", &["path", "name"]),
            (
                "/steps/1",
                &["number", "name", "line", "ends", "holds", "calls"],
            ),
            ("/steps/1/calls", &["path", "name"]),
            ("/inputs/1", &["number", "name", "holds"]),
            ("/route/1", &["path", "name"]),
        ] {
            let count = stored().pointer(within).unwrap().as_object().unwrap().len();
            assert_eq!(count, fields.len());
            for field in fields {
                let mut value = stored();
                let object = value.pointer_mut(within).unwrap().as_object_mut().unwrap();
                object.remove(*field).unwrap();
                assert!(read(value).is_err(), "{within} {field}");
            }
        }
        for list in ["steps", "inputs", "route"] {
            let mut value = stored();
            value[list] = Value::Null;
            assert!(read(value).is_err(), "{list}");
        }
    }

    #[test]
    fn a_rule_that_needs_no_version_holds_for_what_is_read() {
        let long = |count| Value::from("a".repeat(count));
        let same = stored()["steps"][0].clone();
        let main = stored()["route"][0].clone();
        let own = stored()["function"].clone();
        let cases = [
            ("/generated", json!(false), "generated"),
            ("/by", json!("a\u{202e}"), "name of a Narrator"),
            ("/function/path", json!("../a.rs"), "can't be a Function"),
            ("/function/name", json!(""), "can't be a Function"),
            (
                "/steps/1/number",
                json!(0),
                "step 0: there is no such number",
            ),
            ("/steps/2", same, "step 1: it is there twice"),
            ("/steps/1/line", json!("\n"), "step 5: `line` is empty"),
            ("/steps/1/line", long(161), "step 5: `line` has 161"),
            ("/steps/1/ends", long(101), "step 5: `ends` has 101"),
            ("/steps/1/holds", long(61), "step 5: `holds` has 61"),
            ("/inputs/1/number", json!(3), "input 3: it is there twice"),
            ("/inputs/1/number", json!(0), "input 0: there is no such"),
            ("/inputs/0/holds", json!(""), "input 3: `holds` is empty"),
            ("/steps/1/calls/path", json!("a//b"), "step 5: what `calls`"),
            ("/steps/1/calls/name", json!(""), "step 5: what `calls`"),
            (
                "/route/1/path",
                json!("/a"),
                "place 2 of the route: it can't",
            ),
            ("/route/0/name", json!(""), "place 1 of the route: it can't"),
            ("/route/1", main, "place 2 of the route: it is in"),
            ("/route/1", own, "place 2 of the route: it is the"),
        ];
        for (at, wrong, words) in cases {
            let mut value = stored();
            *value.pointer_mut(at).unwrap() = wrong;
            let error = read(value).unwrap_err().to_string();
            assert!(error.contains(words), "{at}: {error}");
        }
        let mut value = stored();
        value["steps"] = json!([]);
        assert!(read(value.clone()).is_ok());
        value["inputs"] = json!([]);
        assert!(read(value.clone()).is_ok());
        value["route"] = json!([]);
        let error = read(value).unwrap_err().to_string();
        assert!(error.contains("there is nothing in it"), "{error}");

        let mut many = stored();
        let entry = |number, text: &str| json!({"number": number, "name": "a", text: "a", "ends": null, "holds": "a", "calls": null});
        many["steps"] = (1..=41).map(|number| entry(number, "line")).collect();
        let error = read(many.clone()).unwrap_err().to_string();
        assert!(error.contains("41 steps"), "{error}");
        many["steps"].as_array_mut().unwrap().pop();
        assert!(read(many.clone()).is_ok());
        many["inputs"] = (1..=21).map(|number| entry(number, "line")).collect();
        let error = read(many).unwrap_err().to_string();
        assert!(error.contains("21 inputs"), "{error}");

        let mut long = stored();
        let named = |number: u32| json!({"path": "a", "name": number.to_string()});
        long["route"] = (1..=9).map(named).collect();
        let error = read(long.clone()).unwrap_err().to_string();
        assert!(error.contains("9 Functions"), "{error}");
        long["route"].as_array_mut().unwrap().pop();
        assert!(read(long).is_ok());
    }

    /// An error is logged, and whatever is in the state file is no part of it.
    #[test]
    fn no_refusal_of_the_core_has_a_text_that_was_read() {
        const SECRET: &str = "s3cr3t";
        let long = || SECRET.repeat(30);
        for (at, wrong) in [
            ("/by", format!("{SECRET}\u{202e}")),
            ("/function/path", format!("../{SECRET}")),
            ("/function/path", format!("/{SECRET}")),
            ("/steps/1/calls/path", format!("../{SECRET}")),
            ("/route/0/path", format!("../{SECRET}")),
            ("/steps/1/line", long()),
            ("/steps/1/ends", long()),
            ("/steps/1/holds", long()),
            ("/inputs/0/holds", long()),
        ] {
            let mut value = stored();
            *value.pointer_mut(at).unwrap() = wrong.into();
            let error = read(value).unwrap_err();
            assert!(
                !format!("{error} {error:?}").contains(SECRET),
                "{at}: {error}"
            );
        }
    }

    #[test]
    fn a_field_that_is_not_known_is_passed_over() {
        for at in [
            "",
            "/function",
            "/steps/1",
            "/steps/1/calls",
            "/inputs/0",
            "/route/0",
        ] {
            let mut value = stored();
            value.pointer_mut(at).unwrap()["more"] = json!(1);
            let read = read(value).unwrap();
            assert_eq!(to_string(&read).unwrap(), STORED, "{at}");
        }
    }

    /// Whether a step has this number and name is for whoever knows the version.
    #[test]
    fn a_name_that_no_step_has_is_read_and_does_not_fit() {
        let long = "a".repeat(101);
        for (at, other) in [
            ("/steps/0/name", ""),
            ("/inputs/0/name", "then"),
            ("/steps/0/name", &long),
        ] {
            let mut value = stored();
            *value.pointer_mut(at).unwrap() = other.into();
            let read = read(value).unwrap();
            let inside = compare(Sides::Head(routed()));
            assert!(!read.fits(&only_head(&claims(), &inside), |one| known().has(one)));
        }
    }
}

/// What an explanation could say of each step and input here, whether it may or not.
fn all_of(parts: &InsideParts) -> (Vec<StepDraft>, Vec<InputDraft>) {
    let inside = Inside::new(generated_lines(), parts.clone()).unwrap();
    let steps = inside.in_order().take(FunctionExplanation::MOST_STEPS);
    let steps = steps.map(|step| StepDraft {
        ends: Some("It is over.".to_owned()),
        holds: Some("What it is.".to_owned()),
        ..line_for(step.number.get(), step.name.as_str())
    });
    let inputs = inside.takes().iter().zip(1..);
    let inputs = inputs.map(|(input, number)| holds(number, input.name.as_str()));
    (steps.collect(), inputs.collect())
}

proptest! {
    /// Any two Commits: what each step may have goes by the head alone, as it was taken apart.
    #[test]
    fn for_any_inside_each_text_is_taken_where_it_has_a_place(
        base in prop::option::of(any_inside()),
        head in any_inside(),
        leaves in any_leaves(),
    ) {
        let mut head = head;
        if let Some(way) = head.steps.iter_mut().flat_map(|step| &mut step.ways).next() {
            way.leaves = leaves;
        }
        let made = |parts: &InsideParts| Inside::new(generated_lines(), parts.clone()).unwrap();
        let own = made(&head);
        let (function, sides) = (claims(), Sides::of(base.as_ref().map(made), Some(made(&head))));
        let inside = compare(sides.unwrap());
        let of = Explained {
            function: Sides::of(base.as_ref().map(|_| &function), Some(&function)).unwrap(),
            inside: &inside,
        };
        let (mut steps, inputs) = all_of(&head);
        for (draft, step) in steps.iter_mut().zip(own.in_order()) {
            let number = draft.number;
            let hand_in = |draft: &StepDraft| {
                FunctionExplanation::new(of_steps(vec![draft.clone()]), "Claude", &of, &nothing())
            };
            if !step.ways.iter().any(|way| way.leaves == Some(Leaves::Call)) {
                prop_assert_eq!(hand_in(draft), Err(wrong_step(number, EntryError::NothingEnds)));
                draft.ends = None;
            }
            if step.bound_to.is_none() {
                prop_assert_eq!(hand_in(draft), Err(wrong_step(number, EntryError::NothingNamed)));
                draft.holds = None;
            }
            prop_assert!(hand_in(draft).is_ok());
        }
        let route = vec![];
        let draft = ExplanationDraft { steps, inputs, route };
        prop_assume!(!(draft.steps.is_empty() && draft.inputs.is_empty()));
        let taken = FunctionExplanation::new(draft, "Claude", &of, &nothing()).unwrap();
        prop_assert!(taken.fits(&of, |one| nothing().has(one)));
        let text = serde_json::to_string(&taken).unwrap();
        prop_assert_eq!(serde_json::from_str::<FunctionExplanation>(&text).unwrap(), taken);
    }
}
