//! The inside of a Function before and after: CORE-0011.
#![cfg(test)]

#[path = "insides/after_565.rs"]
mod after_565;
mod insides;

use after_565::{CLAIMS_AFTER_565, FIRST_AFTER, claims_after_565};
use core_rules::inside::{
    Change, ComparedInside, ComparedStep, ComparedWay, Each, InnerNumber, InnerStep, Inside,
    InsideParts, Sides, StepInCommit, Symbol, Way, compare,
};
use insides::{
    CLAIMS_FOR_ROUTED, FIRST, any_inside, claims_for_routed, generated_lines, lines, step, text,
};
use proptest::prelude::*;

const LOOP: Symbol = Symbol::Hexagon(Each::Loop);
const MAP: Symbol = Symbol::Hexagon(Each::ListCall);

/// A step that has its name as own text. It gets its number from [`inside`].
fn named(symbol: Symbol, name: &str) -> InnerStep {
    step(1, symbol, name, 1)
}

fn cube(name: &str) -> InnerStep {
    named(Symbol::Cube, name)
}

/// The cube `name` with this in its brackets, so with an own text apart from its name.
fn given(name: &str, what: &str) -> InnerStep {
    InnerStep {
        text: text(&format!("{name} ( {what} )")),
        ..cube(name)
    }
}

fn holding(outer: InnerStep, inside: Vec<InnerStep>) -> InnerStep {
    InnerStep { inside, ..outer }
}

fn way(answer: &str, steps: Vec<InnerStep>) -> Way {
    Way {
        answer: text(answer),
        leaves: false,
        steps,
    }
}

fn diamond(name: &str, ways: Vec<Way>) -> InnerStep {
    InnerStep {
        ways,
        ..named(Symbol::Diamond, name)
    }
}

/// An `if` with nothing on its ways.
fn decide(name: &str) -> InnerStep {
    diamond(name, vec![way("yes", vec![]), way("no", vec![])])
}

fn number(steps: &mut [InnerStep], next: &mut u32) {
    for step in steps {
        *next += 1;
        step.number = InnerNumber::new(*next).unwrap();
        number(&mut step.inside, next);
        for way in &mut step.ways {
            number(&mut way.steps, next);
        }
    }
}

/// An inside with these steps and nothing else.
fn inside(mut steps: Vec<InnerStep>) -> Inside {
    number(&mut steps, &mut 0);
    made(InsideParts {
        takes: vec![],
        gives: None,
        steps,
        left_out: vec![],
        text: text("{ }"),
    })
}

fn made(parts: InsideParts) -> Inside {
    Inside::new(generated_lines(), parts).unwrap()
}

fn sign(change: Change) -> char {
    match change {
        Change::Same => '=',
        Change::Changed => '~',
        Change::OnlyBase => '-',
        Change::OnlyHead => '+',
    }
}

/// The name of a step with the name it is bound to, by the Commits that have it, as `a => b` if
/// they differ.
fn name_of(sides: &Sides<StepInCommit>) -> String {
    let name = |step: &StepInCommit| match &step.bound_to {
        Some(bound) => format!("{} -> {bound}", step.name),
        None => step.name.to_string(),
    };
    match (sides.base().map(name), sides.head().map(name)) {
        (Some(base), Some(head)) if base != head => format!("{base} => {head}"),
        (base, head) => base.or(head).unwrap(),
    }
}

/// One row for each step and way: what became of it, `*` if something inside it changed, and its
/// name, deeper ones further in.
fn rows_of(steps: &[ComparedStep], indent: usize, rows: &mut Vec<String>) {
    for step in steps {
        let sign = sign(step.step.change());
        let inside = if step.changed_inside { "*" } else { "" };
        let name = name_of(step.step.sides());
        rows.push(format!("{:indent$}{sign}{inside} {name}", ""));
        rows_of(&step.inside, indent + 2, rows);
        for way in &step.ways {
            let sign = self::sign(way.leaves.change());
            rows.push(format!("{:1$}{sign} [{2}]", "", indent + 2, way.answer));
            rows_of(&way.steps, indent + 4, rows);
        }
    }
}

fn rows(list: &ComparedInside) -> Vec<String> {
    let mut rows = vec![];
    rows_of(&list.steps, 0, &mut rows);
    rows
}

fn both(base: Vec<InnerStep>, head: Vec<InnerStep>) -> ComparedInside {
    compare(Sides::Both {
        base: inside(base),
        head: inside(head),
    })
}

fn changes(base: Vec<InnerStep>, head: Vec<InnerStep>) -> Vec<String> {
    rows(&both(base, head))
}

/// All steps of the list, those inside others too, in the order in which it numbers them.
fn all(steps: &[ComparedStep]) -> Vec<&ComparedStep> {
    let mut found = vec![];
    for step in steps {
        found.push(step);
        found.extend(all(&step.inside));
        found.extend(step.ways.iter().flat_map(|way| all(&way.steps)));
    }
    found
}

fn before_565() -> Inside {
    let last = FIRST + CLAIMS_FOR_ROUTED.lines().count() as u32 - 1;
    Inside::new(lines(FIRST, last), claims_for_routed()).unwrap()
}

fn after_565() -> Inside {
    let last = FIRST_AFTER + CLAIMS_AFTER_565.lines().count() as u32 - 1;
    Inside::new(lines(FIRST_AFTER, last), claims_after_565()).unwrap()
}

#[test]
fn claims_for_routed_after_565_is_written_down_as_its_source_has_it() {
    let head = after_565();
    let without_spaces = |text: &str| text.replace([' ', '\n'], "").replace(",}", "}");
    let (_, body) = CLAIMS_AFTER_565.split_once("CounterpointError> ").unwrap();
    assert_eq!(without_spaces(head.text().as_str()), without_spaces(body));
    let in_steps: usize = head.in_order().map(|step| step.calls.len()).sum();
    assert_eq!((in_steps, head.left_out().len()), (9, 10));
}

#[test]
fn claims_for_routed_before_and_after_565_is_one_list_where_a_filter_went_and_a_scope_came() {
    let list = compare(Sides::Both {
        base: before_565(),
        head: after_565(),
    });
    assert_eq!(
        rows(&list),
        [
            "= !ctx.token_scopes.allows(required)",
            "  = [yes]",
            "    = missing_scope",
            "  = [no]",
            "- filter -> scopes",
            "  - scope.motif() == audience",
            "= checked_add · and_then -> expires_at",
            "+ std::iter::once",
            "~ ScopeClaims::new",
        ]
    );

    // Each step has its number in the list, and its own number and lines in each Commit.
    let own = |step: &StepInCommit| (step.number.get(), step.lines.first().get());
    let steps = all(&list.steps).into_iter().map(|step| {
        let sides = step.step.sides();
        (
            step.number.get(),
            sides.base().map(own),
            sides.head().map(own),
        )
    });
    assert_eq!(
        steps.collect::<Vec<_>>(),
        [
            (1, Some((1, 467)), Some((1, 469))),
            (2, Some((2, 468)), Some((2, 470))),
            (3, Some((3, 471)), None),
            (4, Some((4, 474)), None),
            (5, Some((5, 477)), Some((3, 473))),
            (6, None, Some((4, 483))),
            (7, Some((6, 482)), Some((5, 478))),
        ]
    );
}

#[test]
fn a_reworded_condition_has_changed_if_it_is_the_only_one_left_between_two_matches() {
    let base = vec![cube("a"), decide("x > 1"), cube("b"), decide("y")];
    let head = vec![cube("a"), decide("x > 2"), cube("b"), decide("y")];
    let expected = [
        "= a",
        "~ x > 1 => x > 2",
        "  = [yes]",
        "  = [no]",
        "= b",
        "= y",
        "  = [yes]",
        "  = [no]",
    ];
    assert_eq!(changes(base, head), expected);
}

#[test]
fn two_reworded_conditions_between_two_matches_went_and_came() {
    let base = vec![cube("a"), decide("x"), decide("y"), cube("b")];
    let head = vec![cube("a"), decide("p"), decide("q"), cube("b")];
    let gone_and_new = ["x", "y", "p", "q"];
    let list = both(base, head);
    let steps: Vec<_> = list.steps.iter().map(|step| step.step.change()).collect();
    let (gone, new) = (Change::OnlyBase, Change::OnlyHead);
    assert_eq!(steps, [Change::Same, gone, gone, new, new, Change::Same]);
    let names = list.steps.iter().map(|step| name_of(step.step.sides()));
    assert_eq!(names.skip(1).take(4).collect::<Vec<_>>(), gone_and_new);
}

#[test]
fn one_condition_that_became_two_isnt_matched_and_neither_are_two_that_became_one() {
    let one = || vec![decide("x")];
    let two = || vec![decide("p"), decide("q")];
    let signs = |base, head| {
        let list = both(base, head);
        list.steps
            .iter()
            .map(|step| sign(step.step.change()))
            .collect::<String>()
    };
    assert_eq!(signs(one(), two()), "-++");
    assert_eq!(signs(two(), one()), "--+");
}

#[test]
fn a_condition_is_the_only_one_left_if_a_step_beside_it_that_changed_parts_it_from_another() {
    let a = |what| given("a", what);
    let base = vec![named(LOOP, "for x in xs"), a("1"), named(LOOP, "while x")];
    let head = vec![named(LOOP, "for y in ys"), a("2"), named(LOOP, "while y")];
    let expected = [
        "~ for x in xs => for y in ys",
        "~ a",
        "~ while x => while y",
    ];
    assert_eq!(changes(base, head), expected);
}

#[test]
fn a_loop_that_stands_alone_is_matched_and_a_list_call_isnt() {
    let steps = |of| vec![named(LOOP, of), cube("a"), named(MAP, of)];
    let expected = ["~ x => y", "= a", "- x", "+ y"];
    assert_eq!(changes(steps("x"), steps("y")), expected);
}

#[test]
fn a_loop_isnt_matched_with_a_condition_or_a_list_call() {
    for other in [
        Symbol::Diamond,
        MAP,
        Symbol::Cube,
        Symbol::Funnel,
        Symbol::Wedge,
    ] {
        let other = match other {
            Symbol::Diamond => decide("x"),
            _ => named(other, "x"),
        };
        let list = both(vec![named(LOOP, "x")], vec![other]);
        let changes = list.steps.iter().map(|step| step.step.change());
        let gone_and_new = [Change::OnlyBase, Change::OnlyHead];
        assert_eq!(changes.collect::<Vec<_>>(), gone_and_new);
    }
}

#[test]
fn of_a_condition_and_a_loop_that_changed_places_the_first_in_the_base_is_matched() {
    let list = both(
        vec![decide("x"), named(LOOP, "for a in b")],
        vec![named(LOOP, "for c in d"), decide("y")],
    );
    let expected = [
        "+ for c in d",
        "~ x => y",
        "  = [yes]",
        "  = [no]",
        "- for a in b",
    ];
    assert_eq!(rows(&list), expected);

    let list = both(
        vec![named(LOOP, "for a in b"), decide("x")],
        vec![decide("y"), named(LOOP, "for c in d")],
    );
    let expected = [
        "+ y",
        "  + [yes]",
        "  + [no]",
        "~ for a in b => for c in d",
        "- x",
        "  - [yes]",
        "  - [no]",
    ];
    assert_eq!(rows(&list), expected);
}

#[test]
fn other_steps_that_are_left_dont_keep_a_condition_that_stands_alone_from_being_matched() {
    let base = vec![decide("x"), cube("a"), cube("b")];
    let head = vec![cube("c"), cube("d"), decide("y")];
    let list = changes(base, head);
    let expected = [
        "+ c",
        "+ d",
        "~ x => y",
        "  = [yes]",
        "  = [no]",
        "- a",
        "- b",
    ];
    assert_eq!(list, expected);
}

#[test]
fn a_while_that_became_a_do_while_with_the_same_condition_has_changed() {
    let looped = |name| InnerStep {
        text: text("( x )"),
        ..named(LOOP, name)
    };
    let expected = ["~ while (x) => do … while (x)"];
    let list = changes(vec![looped("while (x)")], vec![looped("do … while (x)")]);
    assert_eq!(list, expected);
    // Only the word counts: the header is what the own text is for.
    let list = changes(vec![looped("while (x)")], vec![looped("while (y)")]);
    assert_eq!(list, ["= while (x) => while (y)"]);
}

#[test]
fn a_condition_named_after_a_step_that_changed_is_the_same_if_its_own_text_is() {
    let asked = |list| InnerStep {
        text: text("! …"),
        ..decide(&format!("!{list}.any(f)"))
    };
    let any = |list| InnerStep {
        text: text(&format!("{list} . any ( f )")),
        ..named(Symbol::Wedge, "any")
    };
    let list = changes(vec![any("xs"), asked("xs")], vec![any("ys"), asked("ys")]);
    let expected = [
        "~ any",
        "= !xs.any(f) => !ys.any(f)",
        "  = [yes]",
        "  = [no]",
    ];
    assert_eq!(list, expected);
}

#[test]
fn a_match_on_what_an_if_asked_is_the_same_condition_with_other_ways() {
    let arms = vec![way("true", vec![cube("a")]), way("false", vec![])];
    let list = changes(vec![decide("x")], vec![diamond("x", arms)]);
    let expected = [
        "=* x",
        "  - [yes]",
        "  - [no]",
        "  + [true]",
        "    + a",
        "  + [false]",
    ];
    assert_eq!(list, expected);
}

#[test]
fn a_step_with_the_same_name_has_changed_if_its_text_its_bound_name_or_its_question_mark_did() {
    let a = || given("a", "1");
    let bound = |to| InnerStep {
        bound_to: Some(text(to)),
        ..a()
    };
    let may_leave = InnerStep {
        may_leave: true,
        ..a()
    };
    assert_eq!(changes(vec![a()], vec![a()]), ["= a"]);
    assert_eq!(changes(vec![a()], vec![given("a", "2")]), ["~ a"]);
    assert_eq!(changes(vec![a()], vec![bound("x")]), ["~ a => a -> x"]);
    let renamed = changes(vec![bound("x")], vec![bound("y")]);
    assert_eq!(renamed, ["~ a -> x => a -> y"]);
    assert_eq!(changes(vec![a()], vec![may_leave]), ["~ a"]);
}

#[test]
fn a_step_with_another_name_or_symbol_went_and_another_came() {
    assert_eq!(changes(vec![cube("a")], vec![cube("b")]), ["- a", "+ b"]);
    let filter = |symbol| vec![named(symbol, "a")];
    let list = changes(filter(Symbol::Funnel), filter(Symbol::Wedge));
    assert_eq!(list, ["- a", "+ a"]);
}

#[test]
fn a_step_that_is_the_same_is_matched_before_one_that_only_has_its_name() {
    let base = vec![given("a", "1"), given("a", "2")];
    assert_eq!(changes(base, vec![given("a", "2")]), ["- a", "= a"]);
}

#[test]
fn where_as_many_can_be_matched_the_earliest_of_the_base_and_then_of_the_head_is() {
    let own = |list: ComparedInside| {
        let steps = list.steps.iter().map(|step| {
            let own = |step: &StepInCommit| step.number.get();
            (
                step.step.sides().base().map(own),
                step.step.sides().head().map(own),
            )
        });
        steps.collect::<Vec<_>>()
    };
    let cubes = |names: &str| names.split(' ').map(cube).collect::<Vec<_>>();
    let two_in_the_base = own(both(cubes("a a"), cubes("a")));
    assert_eq!(two_in_the_base, [(Some(1), Some(1)), (Some(2), None)]);
    let two_in_the_head = own(both(cubes("a"), cubes("a a")));
    assert_eq!(two_in_the_head, [(Some(1), Some(1)), (None, Some(2))]);
    // Either of the two could stay. The one that is first in the base does.
    let changed_places = own(both(cubes("a b"), cubes("b a")));
    let expected = [(None, Some(1)), (Some(1), Some(2)), (Some(2), None)];
    assert_eq!(changed_places, expected);
    // The first of the base gives way where more can be matched without it.
    let expected = [
        (Some(1), None),
        (Some(2), Some(1)),
        (Some(3), Some(2)),
        (None, Some(3)),
    ];
    assert_eq!(own(both(cubes("a b c"), cubes("b c a"))), expected);
}

#[test]
fn what_only_the_base_has_stands_behind_what_it_stood_behind_and_before_what_is_new_there() {
    let cubes = |names: &str| names.split(' ').map(cube).collect::<Vec<_>>();
    let list = changes(cubes("x y a z b w"), cubes("p a q r b s"));
    let expected = [
        "- x", "- y", "+ p", "= a", "- z", "+ q", "+ r", "= b", "- w", "+ s",
    ];
    assert_eq!(list, expected);
}

#[test]
fn a_change_deep_inside_is_said_at_every_level_above_it_and_nowhere_else() {
    let deep = |what| {
        let closure = holding(named(MAP, "map"), vec![given("a", what), cube("b")]);
        let on_no = diamond(
            "x",
            vec![way("yes", vec![cube("c")]), way("no", vec![closure])],
        );
        vec![
            holding(named(LOOP, "loop"), vec![cube("d"), on_no]),
            holding(cube("e"), vec![cube("f")]),
        ]
    };
    let expected = [
        "=* loop",
        "  = d",
        "  =* x",
        "    = [yes]",
        "      = c",
        "    = [no]",
        "      =* map",
        "        ~ a",
        "        = b",
        "= e",
        "  = f",
    ];
    assert_eq!(changes(deep("1"), deep("2")), expected);
}

#[test]
fn a_step_that_changed_says_too_whether_something_inside_it_did() {
    let outer = |what, inner| holding(given("a", what), vec![cube(inner)]);
    let same_inside = changes(vec![outer("1", "b")], vec![outer("2", "b")]);
    assert_eq!(same_inside, ["~ a", "  = b"]);
    let other_inside = changes(vec![outer("1", "b")], vec![outer("2", "c")]);
    assert_eq!(other_inside, ["~* a", "  - b", "  + c"]);
}

#[test]
fn a_way_that_came_or_went_or_now_leaves_is_a_change_inside_its_diamond() {
    let leaving = Way {
        leaves: true,
        ..way("no", vec![])
    };
    let one = || vec![diamond("x", vec![way("yes", vec![])])];
    let two = || vec![decide("x")];
    let leaves = || vec![diamond("x", vec![way("yes", vec![]), leaving.clone()])];
    let new = ["=* x", "  = [yes]", "  + [no]"];
    assert_eq!(changes(one(), two()), new);
    let gone = ["=* x", "  = [yes]", "  - [no]"];
    assert_eq!(changes(two(), one()), gone);
    let changed = ["=* x", "  = [yes]", "  ~ [no]"];
    assert_eq!(changes(two(), leaves()), changed);
    assert_eq!(changes(leaves(), two()), changed);
    let same = ["= x", "  = [yes]", "  = [no]"];
    assert_eq!(changes(leaves(), leaves()), same);
}

#[test]
fn a_new_arm_of_a_match_is_one_new_way_and_the_others_are_the_same() {
    let arm = |pattern: &str| way(pattern, vec![cube(pattern)]);
    let list = changes(
        vec![diamond("x", vec![arm("A"), arm("C")])],
        vec![diamond("x", vec![arm("A"), arm("B"), arm("C")])],
    );
    let expected = [
        "=* x", "  = [A]", "    = A", "  + [B]", "    + B", "  = [C]", "    = C",
    ];
    assert_eq!(list, expected);
}

#[test]
fn arms_that_changed_places_are_matched_by_their_patterns_and_stand_as_in_the_head() {
    let arm = |pattern: &str| way(pattern, vec![cube(pattern)]);
    let list = changes(
        vec![diamond("x", vec![arm("A"), arm("B"), arm("gone")])],
        vec![diamond("x", vec![arm("B"), arm("A")])],
    );
    let expected = [
        "=* x",
        "  = [B]",
        "    = B",
        "  - [gone]",
        "    - gone",
        "  = [A]",
        "    = A",
    ];
    assert_eq!(list, expected);
}

#[test]
fn two_arms_with_one_pattern_are_matched_in_their_order() {
    let arms = |names: &[&str]| {
        let arms = names.iter().map(|name| way("A", vec![cube(name)]));
        vec![diamond("x", arms.collect())]
    };
    let list = changes(arms(&["a", "b"]), arms(&["a", "b", "c"]));
    let expected = [
        "=* x", "  = [A]", "    = a", "  = [A]", "    = b", "  + [A]", "    + c",
    ];
    assert_eq!(list, expected);
}

#[test]
fn a_function_in_one_commit_has_all_its_steps_there_and_says_nothing_of_a_change_inside() {
    let steps = || vec![holding(cube("a"), vec![cube("b")]), decide("x")];
    let base = compare(Sides::Base(inside(steps())));
    let expected = ["- a", "  - b", "- x", "  - [yes]", "  - [no]"];
    assert_eq!(rows(&base), expected);
    let head = compare(Sides::Head(inside(steps())));
    let expected = ["+ a", "  + b", "+ x", "  + [yes]", "  + [no]"];
    assert_eq!(rows(&head), expected);
}

#[test]
fn a_function_without_steps_is_compared_with_one_that_has_some_or_none() {
    assert!(both(vec![], vec![]).steps.is_empty());
    assert_eq!(changes(vec![], vec![cube("a")]), ["+ a"]);
    assert_eq!(changes(vec![cube("a")], vec![]), ["- a"]);
}

#[test]
fn two_thousand_steps_with_nothing_alike_are_compared() {
    let steps = |of: &str| (0..2_000).map(|i| cube(&format!("{of}{i}"))).collect();
    let list = both(steps("a"), steps("b"));
    assert_eq!(list.steps.len(), 4_000);
    assert_eq!(list.steps.last().unwrap().number.get(), 4_000);
}

#[test]
fn a_hundred_thousand_ways_are_compared_in_time_by_their_number() {
    // By the square of their number it would be ten billion pairs.
    let ways = |of: &str| {
        (0..100_000)
            .map(|i| way(&format!("{of}{i}"), vec![]))
            .collect()
    };
    let list = both(vec![diamond("x", ways("a"))], vec![diamond("x", ways("b"))]);
    let [step] = &list.steps[..] else {
        panic!("one diamond")
    };
    assert_eq!(step.ways.len(), 200_000);
}

/// Takes the steps of one Commit out of the list again, as they were but for what they use. Ways
/// come in the order of the list.
fn of_commit(steps: &[ComparedStep], side: Side) -> Vec<InnerStep> {
    let one = |step: &ComparedStep| {
        let own = side.of(step.step.sides())?.clone();
        let ways = step.ways.iter().filter_map(|way: &ComparedWay| {
            Some(Way {
                answer: way.answer.clone(),
                leaves: *side.of(way.leaves.sides())?,
                steps: of_commit(&way.steps, side),
            })
        });
        Some(InnerStep {
            number: own.number,
            symbol: step.symbol,
            name: own.name,
            bound_to: own.bound_to,
            text: own.text,
            lines: own.lines,
            may_leave: own.may_leave,
            calls: own.calls,
            uses: [].into(),
            ways: ways.collect(),
            inside: of_commit(&step.inside, side),
        })
    };
    steps.iter().filter_map(one).collect()
}

#[derive(Clone, Copy)]
enum Side {
    Base,
    Head,
}

impl Side {
    fn of<T>(self, sides: &Sides<T>) -> Option<&T> {
        match self {
            Self::Base => sides.base(),
            Self::Head => sides.head(),
        }
    }
}

/// These steps without what they use, and with their ways in an order that says nothing of where
/// each stood.
fn plain(steps: &[InnerStep]) -> Vec<InnerStep> {
    let one = |step: &InnerStep| {
        let mut ways = step.ways.clone();
        for way in &mut ways {
            way.steps = plain(&way.steps);
        }
        ways.sort_by_key(|way| format!("{way:?}"));
        InnerStep {
            uses: [].into(),
            inside: plain(&step.inside),
            ways,
            ..step.clone()
        }
    };
    steps.iter().map(one).collect()
}

/// Whether the step or something inside it came, went or changed.
fn differs(step: &ComparedStep) -> bool {
    step.step.change() != Change::Same || differs_inside(step)
}

/// The same for what is inside it alone, looked up without what the list says of it.
fn differs_inside(step: &ComparedStep) -> bool {
    let mut ways = step.ways.iter();
    step.inside.iter().any(differs)
        || ways.any(|way| way.leaves.change() != Change::Same || way.steps.iter().any(differs))
}

type Pairs = Vec<(usize, usize)>;

/// Every way there is to match the two in order.
fn every_matching(
    base: &[Option<String>],
    head: &[Option<String>],
    from: (usize, usize),
) -> Vec<Pairs> {
    let mut found = vec![vec![]];
    for (i, one) in base.iter().enumerate().skip(from.0) {
        for (j, other) in head.iter().enumerate().skip(from.1) {
            if one.is_some() && one == other {
                let rest = every_matching(base, head, (i + 1, j + 1));
                found.extend(rest.into_iter().map(|rest| [vec![(i, j)], rest].concat()));
            }
        }
    }
    found
}

/// D-121's three rules for one level, by looking at every matching there is.
fn by_looking_at_all(base: &[InnerStep], head: &[InnerStep], rule: usize) -> Pairs {
    let key = |step: &InnerStep, level: &[InnerStep]| {
        let InnerStep {
            symbol,
            name,
            text,
            bound_to,
            may_leave,
            ..
        } = step;
        let is_alone = level.iter().filter(|other| other.symbol == *symbol).count() == 1;
        let can_change = matches!(*symbol, Symbol::Diamond | LOOP);
        match rule {
            0 => {
                let word = (*symbol == LOOP).then_some(name);
                Some(format!(
                    "{symbol:?} {text} {bound_to:?} {may_leave} {word:?}"
                ))
            }
            1 => Some(format!("{symbol:?} {name}")),
            _ => (is_alone && can_change).then(|| format!("{symbol:?}")),
        }
    };
    let keys = |level: &[InnerStep]| {
        level
            .iter()
            .map(|step| key(step, level))
            .collect::<Vec<_>>()
    };
    let every = every_matching(&keys(base), &keys(head), (0, 0));
    let most = every.iter().map(Vec::len).max().unwrap();
    let bases = |pairs: &Pairs| pairs.iter().map(|pair| pair.0).collect::<Vec<_>>();
    let heads = |pairs: &Pairs| pairs.iter().map(|pair| pair.1).collect::<Vec<_>>();
    let longest = every.into_iter().filter(|pairs| pairs.len() == most);
    let first = longest.min_by_key(|pairs| (bases(pairs), heads(pairs)));
    let first = first.unwrap();
    if rule == 2 {
        return first;
    }
    let mut pairs = vec![];
    let mut from = (0, 0);
    for end in first.into_iter().map(Some).chain([None]) {
        let to = end.unwrap_or((base.len(), head.len()));
        let between = by_looking_at_all(&base[from.0..to.0], &head[from.1..to.1], rule + 1);
        pairs.extend(between.into_iter().map(|(i, j)| (from.0 + i, from.1 + j)));
        pairs.extend(end);
        from = (to.0 + 1, to.1 + 1);
    }
    pairs
}

fn level() -> impl Strategy<Value = Vec<InnerStep>> {
    let kinds = prop::sample::select(vec![Symbol::Diamond, LOOP, Symbol::Cube]);
    let words = || prop::sample::select(vec!["a", "b", "c"]);
    let one = (kinds, words(), words()).prop_map(|(symbol, name, own)| InnerStep {
        text: text(own),
        ..match symbol {
            Symbol::Diamond => decide(name),
            _ => named(symbol, name),
        }
    });
    prop::collection::vec(one, 0..6)
}

proptest! {
    #[test]
    fn each_level_of_the_list_is_the_base_and_the_head_in_their_order(base in any_inside(), head in any_inside()) {
        let list = compare(Sides::Both { base: made(base.clone()), head: made(head.clone()) });
        prop_assert_eq!(plain(&of_commit(&list.steps, Side::Base)), plain(&base.steps));
        prop_assert_eq!(plain(&of_commit(&list.steps, Side::Head)), plain(&head.steps));

        let steps = all(&list.steps);
        let numbers: Vec<_> = steps.iter().map(|step| step.number.get()).collect();
        prop_assert_eq!(numbers, (1..=steps.len() as u32).collect::<Vec<_>>());
        for step in steps {
            let in_both = matches!(step.step.sides(), Sides::Both { .. });
            prop_assert_eq!(step.changed_inside, in_both && differs_inside(step));
        }
    }

    #[test]
    fn a_function_compared_with_itself_has_only_steps_that_are_the_same(parts in any_inside()) {
        let list = compare(Sides::Both { base: made(parts.clone()), head: made(parts) });
        prop_assert!(!list.steps.iter().any(differs));
        prop_assert!(!all(&list.steps).iter().any(|step| step.changed_inside));
    }

    #[test]
    fn a_level_is_matched_as_by_looking_at_every_matching(base in level(), head in level()) {
        let list = both(base.clone(), head.clone());
        let found = list.steps.iter().filter_map(|step| match step.step.sides() {
            Sides::Both { base, head } => Some((base.number, head.number)),
            _ => None,
        });
        let numbered = |steps: Vec<InnerStep>| inside(steps).steps().to_vec();
        let (base, head) = (numbered(base), numbered(head));
        let expected = by_looking_at_all(&base, &head, 0);
        let expected = expected.iter().map(|&(i, j)| (base[i].number, head[j].number));
        prop_assert_eq!(found.collect::<Vec<_>>(), expected.collect::<Vec<_>>());
    }
}
