//! The inside of a Function before and after: CORE-0011.
#![cfg(test)]

#[path = "insides/after_565.rs"]
mod after_565;
mod insides;

use std::collections::BTreeSet;

use after_565::{CLAIMS_AFTER_565, FIRST_AFTER, claims_after_565};
use core_rules::inside::{
    Call, Called, CanEnd, Change, CodeText, Column, Compared, ComparedInside, ComparedStep,
    ComparedWay, Each, Giver, InnerNumber, InnerStep, Input, Inside, InsideParts, Leaves,
    ListedInput, Place, Sides, Source, StepInCommit, Symbol, Way, Written, compare,
};
use core_rules::map::BlockId;
use core_rules::model::{
    self, FunctionId, FunctionLines, LineNumber, LineRange, QualifiedName, RepoPath,
};
use core_rules::world::{self, Changed, Function, Presence, Thing};
use insides::{
    CLAIMS_FOR_ROUTED, FIRST, any_inside, claims_for_routed, from_step, generated_lines, input,
    lines, step, text,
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
        leaves: None,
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

/// These steps and nothing else.
fn parts(mut steps: Vec<InnerStep>) -> InsideParts {
    number(&mut steps, &mut 0);
    InsideParts {
        takes: vec![],
        gives: None,
        steps,
        left_out: vec![],
        text: text("{ }"),
    }
}

fn inside(steps: Vec<InnerStep>) -> Inside {
    made(parts(steps))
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

fn both_of(base: InsideParts, head: InsideParts) -> ComparedInside {
    compare(Sides::Both {
        base: made(base),
        head: made(head),
    })
}

fn both(base: Vec<InnerStep>, head: Vec<InnerStep>) -> ComparedInside {
    both_of(parts(base), parts(head))
}

/// Parameters as `name: Type`, or only `name`.
fn taking(inputs: &[&str]) -> InsideParts {
    let inputs = inputs.iter().map(|input| {
        let (name, written) = match input.split_once(": ") {
            Some((name, written)) => (name, Some(text(written))),
            None => (*input, None),
        };
        Input {
            name: text(name),
            written_type: written,
        }
    });
    InsideParts {
        takes: inputs.collect(),
        ..parts(vec![])
    }
}

/// One row for each parameter: what became of it, and how it is written.
fn sheets(list: &ComparedInside) -> Vec<String> {
    let written = |input: &Input| match &input.written_type {
        Some(written) => format!("{}: {written}", input.name),
        None => input.name.to_string(),
    };
    let row = |input: &Compared<Input>| {
        let sides = input.sides();
        let row = match (sides.base().map(written), sides.head().map(written)) {
            (Some(base), Some(head)) if base != head => format!("{base} => {head}"),
            (base, head) => base.or(head).unwrap(),
        };
        format!("{} {row}", sign(input.change()))
    };
    list.takes.iter().map(row).collect()
}

/// One row for each line: which Commit has it, what gives, `i` for a parameter, and to which step.
fn lines_of(list: &ComparedInside) -> Vec<String> {
    let row = |line: &core_rules::inside::Use| {
        let giver = match line.giver {
            Giver::Input(number) => format!("i{number}"),
            Giver::Step(number) => number.to_string(),
        };
        let sign = match line.presence {
            Presence::InBoth => '=',
            Presence::OnlyBase => '-',
            Presence::OnlyHead => '+',
        };
        format!("{sign} {giver} to {}", line.user)
    };
    list.uses.iter().map(row).collect()
}

/// One row for each call that was left out: which Commit has it, and its text.
fn left_out(list: &ComparedInside) -> Vec<String> {
    let row = |call: &Sides<Call>| match call {
        Sides::Base(call) => format!("- {}", call.text),
        Sides::Head(call) => format!("+ {}", call.text),
        Sides::Both { base, .. } => format!("= {}", base.text),
    };
    list.left_out.iter().map(row).collect()
}

/// Nothing but these calls that belong to no step, one behind the other.
fn leaving_out(texts: impl IntoIterator<Item = CodeText>) -> InsideParts {
    let call = |(column, own): (u32, CodeText)| Call {
        place: Place {
            line: LineNumber::new(1).unwrap(),
            column: Column::new(column),
        },
        name: text("f"),
        text: own,
        called: Called::NotKnown,
    };
    InsideParts {
        left_out: (0..).zip(texts).map(call).collect(),
        ..parts(vec![])
    }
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
fn claims_for_routed_before_and_after_565_takes_and_gives_the_same_and_uses_the_scope_that_came() {
    let list = compare(Sides::Both {
        base: before_565(),
        head: after_565(),
    });
    let expected = [
        "= ctx: &CallContext",
        "= spec: &ToolSpec",
        "= now: UnixSeconds",
    ];
    assert_eq!(sheets(&list), expected);
    let gives = list.gives.as_ref().unwrap();
    assert_eq!(gives.change(), Change::Same);

    // 3 is the filter, 5 gives expires_at, 6 is std::iter::once and 7 ScopeClaims::new.
    let expected = [
        "= i1 to 1",
        "= i2 to 1",
        "= i2 to 2",
        "- i1 to 3",
        "- i2 to 3",
        "- i2 to 4",
        "- 3 to 4",
        "= i3 to 5",
        "+ i2 to 6",
        "= i1 to 7",
        "= i2 to 7",
        "= i3 to 7",
        "- 3 to 7",
        "= 5 to 7",
        "+ 6 to 7",
    ];
    assert_eq!(lines_of(&list), expected);

    let expected = [
        "= spec . required_scope ( )",
        "= Err ( … )",
        "= spec . name ( )",
        "= spec . name ( ) . motif ( )",
        "= ctx . issuer . clone ( )",
        "= audience . clone ( )",
        "= ctx . subject . clone ( )",
        "= ctx . grant . clone ( )",
        "+ required . clone ( )",
        "= ctx . request . clone ( )",
    ];
    assert_eq!(left_out(&list), expected);
    let Sides::Both { base, head } = &list.left_out[0] else {
        panic!("required_scope is in both")
    };
    assert_eq!((base.place.line.get(), head.place.line.get()), (466, 468));
    assert!(!list.something_else);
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
        may_leave: Some(Leaves::Call),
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
        leaves: Some(Leaves::Call),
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

/// D-184: another thing that it leaves is another way.
#[test]
fn a_way_that_leaves_something_else_has_changed() {
    let all = [
        None,
        Some(Leaves::Call),
        Some(Leaves::Callback),
        Some(Leaves::Round),
        Some(Leaves::Loop),
        Some(Leaves::Switch),
        Some(Leaves::Block),
        Some(Leaves::Catch),
    ];
    for base in all {
        for head in all {
            let one = |leaves| {
                let yes = Way {
                    leaves,
                    ..way("yes", vec![])
                };
                vec![diamond("x", vec![yes])]
            };
            let list = both(one(base), one(head));
            let (step, way) = (&list.steps[0], &list.steps[0].ways[0]);
            let [change, inside] = match base == head {
                true => [Change::Same, Change::Same],
                false => [Change::Changed, Change::Same],
            };
            assert_eq!([way.leaves.change(), step.step.change()], [change, inside]);
            assert_eq!(step.changed_inside, base != head, "{base:?} {head:?}");
            let sides = way.leaves.sides();
            assert_eq!([sides.base(), sides.head()], [Some(&base), Some(&head)]);
            let question = |may_leave| {
                vec![InnerStep {
                    may_leave,
                    ..given("a", "1")
                }]
            };
            let list = both(question(base), question(head));
            assert_eq!(list.steps[0].step.change(), change, "{base:?} {head:?}");
            let sides = list.steps[0].step.sides();
            let sides = [sides.base(), sides.head()].map(|it| it.unwrap().may_leave);
            assert_eq!(sides, [base, head]);
        }
    }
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
fn a_parameter_with_another_type_has_changed_and_one_with_another_name_went_and_came() {
    let sheets = |base: &[&str], head: &[&str]| sheets(&both_of(taking(base), taking(head)));
    assert_eq!(sheets(&["a: T"], &["a: U"]), ["~ a: T => a: U"]);
    assert_eq!(sheets(&["a: T"], &["a"]), ["~ a: T => a"]);
    assert_eq!(
        sheets(&["a: T", "c"], &["b: T", "c"]),
        ["- a: T", "+ b: T", "= c"]
    );
    // Two can have one name, and are matched in their order.
    let expected = ["= _: T", "~ _: U => _: V", "+ _: W"];
    assert_eq!(
        sheets(&["_: T", "_: U"], &["_: T", "_: V", "_: W"]),
        expected
    );
    assert!(sheets(&[], &[]).is_empty());
}

#[test]
fn another_return_type_is_a_change_of_what_comes_out() {
    let giving = |gives: Option<&str>| InsideParts {
        gives: gives.map(text),
        ..parts(vec![])
    };
    let gives = |base, head| {
        let list = both_of(giving(base), giving(head));
        assert!(!list.something_else);
        list.gives.map(|gives| gives.change())
    };
    assert_eq!(gives(Some("T"), Some("T")), Some(Change::Same));
    assert_eq!(gives(Some("T"), Some("U")), Some(Change::Changed));
    assert_eq!(gives(Some("T"), None), Some(Change::OnlyBase));
    assert_eq!(gives(None, Some("T")), Some(Change::OnlyHead));
    assert_eq!(gives(None, None), None);
}

/// The same with another text of the body, as with another constant that is given back.
fn reworded(parts: InsideParts) -> InsideParts {
    InsideParts {
        text: text("{ other }"),
        ..parts
    }
}

#[test]
fn a_body_whose_only_change_is_a_constant_says_that_something_else_changed() {
    let some = || InsideParts {
        steps: parts(vec![decide("x"), cube("a")]).steps,
        gives: Some(text("T")),
        left_out: leaving_out([text("f ( )")]).left_out,
        ..taking(&["a", "b"])
    };
    assert!(!both_of(some(), some()).something_else);
    assert!(both_of(some(), reworded(some())).something_else);
    assert!(both_of(parts(vec![]), reworded(parts(vec![]))).something_else);
    // The calls that were left out changed places, which shows nowhere else.
    let calls = |texts: [&str; 2]| leaving_out(texts.map(text));
    let list = both_of(
        calls(["f ( )", "g ( )"]),
        reworded(calls(["g ( )", "f ( )"])),
    );
    assert_eq!(left_out(&list), ["= g ( )", "= f ( )"]);
    assert!(list.something_else);
}

/// A Function of the World of which it says this.
fn function(changed: Changed, presence: Presence, is_test: bool) -> Function {
    Function {
        thing: Thing {
            id: BlockId::parse("function:a.rs//f").unwrap(),
            place: world::Place {
                x: 0.0,
                y: 0.0,
                width: 1.0,
                depth: 1.0,
                height: 1.0,
            },
            presence,
            changed,
            steps: vec![],
        },
        name: QualifiedName::new("f").unwrap(),
        is_test,
    }
}

/// D-176. What only the lines, a sheet, a step or a way shows is drawn.
#[test]
fn a_function_hides_a_change_that_nothing_drawn_shows() {
    let some = || InsideParts {
        steps: parts(vec![decide("x"), cube("a")]).steps,
        ..leaving_out([text("f ( )")])
    };
    let changed = |steps| InsideParts { steps, ..some() };
    let using = |source| {
        let mut parts = InsideParts {
            left_out: some().left_out,
            ..taking(&["a", "b"])
        };
        parts.steps = vec![InnerStep {
            uses: [input(source)].into(),
            ..cube("a")
        }];
        parts
    };
    let leaves = |leaves| {
        changed(
            parts(vec![diamond(
                "x",
                vec![Way {
                    leaves,
                    ..way("yes", vec![])
                }],
            )])
            .steps,
        )
    };
    let without_calls = || InsideParts {
        left_out: vec![],
        ..some()
    };
    let (code, both) = (Changed::Code, Presence::InBoth);
    let of = |changed| function(changed, both, false);
    let test = |changed| function(changed, both, true);
    for (name, base, head, function, is_hidden) in [
        ("a constant", some(), reworded(some()), of(code), true),
        (
            "a constant in a test",
            some(),
            reworded(some()),
            test(Changed::NotCode),
            true,
        ),
        // The World sees none of these two today, and the rule doesn't lean on that.
        (
            "a constant that the World doesn't see",
            some(),
            reworded(some()),
            of(Changed::NotCode),
            true,
        ),
        (
            "a call that it doesn't see",
            some(),
            without_calls(),
            of(Changed::NotCode),
            true,
        ),
        ("async", some(), some(), of(code), true),
        (
            "a test, whatever it was",
            some(),
            some(),
            test(Changed::NotCode),
            true,
        ),
        (
            "a comment above",
            some(),
            some(),
            of(Changed::NotCode),
            false,
        ),
        ("nothing", some(), some(), of(Changed::Nothing), false),
        (
            "nothing in a test",
            some(),
            some(),
            test(Changed::Nothing),
            false,
        ),
        (
            "a call that went",
            some(),
            reworded(without_calls()),
            of(code),
            true,
        ),
        (
            "a call that came",
            without_calls(),
            reworded(some()),
            of(code),
            true,
        ),
        (
            "a step and a constant",
            some(),
            reworded(changed(parts(vec![decide("x"), given("a", "1")]).steps)),
            of(code),
            false,
        ),
        (
            "a way",
            leaves(None),
            reworded(leaves(Some(Leaves::Call))),
            of(code),
            false,
        ),
        ("a line", using(1), reworded(using(2)), of(code), false),
        (
            "what comes out",
            some(),
            InsideParts {
                gives: Some(text("T")),
                ..some()
            },
            of(code),
            false,
        ),
        (
            "what goes in",
            some(),
            InsideParts {
                takes: taking(&["a"]).takes,
                ..some()
            },
            of(code),
            false,
        ),
        // Nothing is in it, so nothing drawn says so, but the map says that it is new or gone.
        (
            "a new one",
            parts(vec![]),
            parts(vec![]),
            function(code, Presence::OnlyHead, false),
            false,
        ),
        (
            "one that is gone",
            parts(vec![]),
            parts(vec![]),
            function(code, Presence::OnlyBase, false),
            false,
        ),
    ] {
        assert_eq!(
            both_of(base, head).hides_a_change(&function),
            is_hidden,
            "{name}"
        );
    }
}

/// A Function by its name and its code, with the text of its File. Lines with `///` are its doc
/// comment, the next one is its signature and what follows its body. For each name its File has
/// something else around it.
fn moved(name: &str, code: &str) -> (model::Function, Vec<u8>) {
    let around = name.as_bytes();
    let above = format!("// {around:?}\n\n");
    let first = above.lines().count() as u32 + 1;
    let docs = code.lines().take_while(|line| line.starts_with("///"));
    let signature = first + docs.count() as u32;
    let last = first + code.lines().count() as u32 - 1;
    let range = |first, last| (first <= last).then(|| LineRange::new(first, last).unwrap());
    let lines = FunctionLines::new(
        range(first, signature - 1),
        range(signature, signature),
        range(signature + 1, last),
    );
    let function = model::Function {
        id: FunctionId {
            path: RepoPath::new("a.rs").unwrap(),
            name: QualifiedName::new(name).unwrap(),
        },
        lines: lines.unwrap(),
        is_test: false,
    };
    (function, format!("{above}{code}\n// {around:?}\n").into())
}

/// The name and the code in each Commit.
type Pair<'a> = [(&'a str, &'a str); 2];

fn moved_hides(list: &ComparedInside, [base, head]: Pair<'_>) -> bool {
    let (base, head) = (moved(base.0, base.1), moved(head.0, head.1));
    let written = |(function, text)| Written { function, text };
    list.moved_hides_a_change(written((&base.0, &base.1)), written((&head.0, &head.1)))
}

/// Some Function with a step, an input and a left-out call, the same in both Commits.
fn some_inside() -> InsideParts {
    InsideParts {
        steps: parts(vec![decide("x"), cube("a")]).steps,
        left_out: leaving_out([text("f ( )")]).left_out,
        ..taking(&["a", "b"])
    }
}

/// These differ in nothing but their code, so in nothing that `compare` sees. If a step differs
/// as well, that is drawn, and nothing is hidden.
fn assert_moved(expected: bool, pairs: &[(&str, Pair<'_>)]) {
    let same = both_of(some_inside(), some_inside());
    let differs = both_of(
        some_inside(),
        InsideParts {
            steps: parts(vec![decide("x"), given("a", "1")]).steps,
            ..some_inside()
        },
    );
    for (what, pair) in pairs {
        assert_eq!(moved_hides(&same, *pair), expected, "{what}");
        let [base, head] = *pair;
        assert_eq!(moved_hides(&same, [head, base]), expected, "{what}, back");
        assert!(!moved_hides(&differs, *pair), "{what}, and a step");
    }
}

/// D-192.
#[test]
fn a_moved_function_hides_nothing_if_only_its_name_its_doc_or_its_line_ends_differ() {
    let old = ("old", "fn old(a: u8) -> u8 {\n    a\n}");
    let same = [
        ("nothing", [old, old]),
        (
            "its name",
            [old, ("new", "fn new(a: u8) -> u8 {\n    a\n}")],
        ),
        (
            "its doc comment",
            [
                ("old", "/// One.\nfn old() {\n}"),
                ("new", "/// Another.\n/// Longer.\nfn new() {\n}"),
            ],
        ),
        (
            "a doc comment that came",
            [("old", "fn old() {\n}"), ("new", "/// One.\nfn new() {\n}")],
        ),
        (
            "a signature on more lines, with the last comma",
            [old, ("new", "fn new(\n    a: u8,\n) -> u8 {\n    a\n}")],
        ),
        (
            "the same without the last comma",
            [old, ("new", "fn new(\n    a: u8\n) -> u8 {\n    a\n}")],
        ),
        (
            "a last comma before each closing bracket",
            [
                ("old", "fn old<T>(a: [T; 1]) { b([1], S { c }) }"),
                (
                    "new",
                    "fn new<T,>(\n a: [T; 1,],\n) {\n b(\n [1,],\n S { c, },\n )\n}",
                ),
            ],
        ),
        (
            "a body on the line of the signature",
            [
                ("old", "const old = (a) => a;"),
                ("new", "const new = (a) =>\n    a;"),
            ],
        ),
        (
            "an empty body on more lines",
            [("old", "fn old() {}"), ("new", "fn new() {\n}")],
        ),
        (
            "further in, with other line ends",
            [
                ("old", "fn old() {\n    a\n}"),
                ("new", "    fn new() {\r\n\ta\r\n    }\r"),
            ],
        ),
        (
            "a name that it uses itself",
            [
                ("old", "function old(old) { return old(old - 1); }"),
                ("new", "function new(new) { return new(new - 1); }"),
            ],
        ),
        (
            "one name in a Type and in a Function in another",
            [
                ("Shelf::old", "fn old(&self) {}"),
                ("outer::Desk::new", "fn new(&self) {}"),
            ],
        ),
        (
            "the second of its name",
            [("old#2", "fn old() {}"), ("Desk::new#13", "fn new() {}")],
        ),
        (
            "a private name and one with other signs",
            [
                ("Shelf.#old", "#old() {}"),
                ("Shelf.#_new$é", "#_new$é() {}"),
            ],
        ),
        (
            "the second of a private name that ends in a digit",
            [
                ("Shelf.#old2#2", "#old2() {}"),
                ("Shelf.#new2", "#new2() {}"),
            ],
        ),
        (
            "a comment with signs of more than one byte",
            [
                ("old", "fn old() { /* →é… */ }"),
                ("new", "fn new() {\n    /* → é … */\n}"),
            ],
        ),
        (
            "a name in brackets",
            [
                ("Shelf.[Symbol.old]", "[Symbol.old]() {}"),
                ("Shelf.[Symbol.new]", "[Symbol.new]() {}"),
            ],
        ),
    ];
    assert_moved(false, &same);
}

/// D-192. No step, sheet or line has any of these.
#[test]
fn a_moved_function_hides_a_change_if_its_code_differs_in_more_than_its_name() {
    let old = ("old", "fn old<T>(a: T) {\n    a // One.\n}");
    let more = [
        ("async", "async fn new<T>(a: T) {\n    a // One.\n}"),
        ("pub", "pub fn new<T>(a: T) {\n    a // One.\n}"),
        ("a bound", "fn new<T: Copy>(a: T) {\n    a // One.\n}"),
        (
            "an attribute",
            "#[inline] fn new<T>(a: T) {\n    a // One.\n}",
        ),
        (
            "a comment in the signature",
            "fn new<T>(a: T /* b */) {\n    a // One.\n}",
        ),
        (
            "another comment in the body",
            "fn new<T>(a: T) {\n    a // Two.\n}",
        ),
        ("no comment in the body", "fn new<T>(a: T) {\n    a\n}"),
        ("its last line", "fn new<T>(a: T) {\n    a // One.\n};"),
        (
            "one sign for another",
            "fn new<T>(a: T) {\n    a // One!\n}",
        ),
        ("another case", "fn new<T>(a: T) {\n    a // one.\n}"),
        ("a word in two", "fn new<T>(a: T) {\n    a // O ne.\n}"),
        (
            "a comma that isn't the last",
            "fn new<T>(a: T) {\n    a, // One.\n}",
        ),
        ("its first line gone", "<T>(a: T) {\n    a // One.\n}"),
        ("a third name", "fn third<T>(a: T) {\n    a // One.\n}"),
        ("nothing", "{"),
    ]
    .map(|(what, code)| (what, [old, ("new", code)]));
    assert_moved(true, &more);

    let names = [
        (
            "the names the other way round",
            [("old", "fn old(new) {}"), ("new", "fn new(old) {}")],
        ),
        (
            "a name with more in it",
            [("old", "fn old_one() {}"), ("new", "fn new_one() {}")],
        ),
        (
            "the Type that it is in",
            [
                ("Shelf::old", "fn old(a: Shelf) {}"),
                ("Desk::new", "fn new(a: Desk) {}"),
            ],
        ),
        (
            "a number that is no part of its name",
            [("old#2", "fn old() { 2 }"), ("new#3", "fn new() { 3 }")],
        ),
        (
            "a method that is private now",
            [("Shelf.old", "old() {}"), ("Shelf.#new", "#new() {}")],
        ),
        (
            "a number that was parted from its word",
            [
                ("old", "fn old() { /* a1 */ }"),
                ("new", "fn new() { /* a 1 */ }"),
            ],
        ),
        (
            "two that have no word for a name",
            [("[]", "[]() { a }"), ("{}", "{}() { a }")],
        ),
        (
            "a comma behind a closing bracket or before an opening one",
            [
                ("old", "fn old() { a (), () }"),
                ("new", "fn new() { a () () }"),
            ],
        ),
    ];
    assert_moved(true, &names);
}

/// Then the lines above it are no part of it either.
#[test]
fn a_moved_function_without_a_signature_is_compared_by_its_body() {
    let same = both_of(some_inside(), some_inside());
    let of = |name: &str, code: &str| {
        let (mut function, text) = moved(name, code);
        let body = function.lines.signature();
        function.lines = FunctionLines::new(None, None, body).unwrap();
        (function, text)
    };
    let hides = |old: &str, new: &str| {
        let (base, head) = (of("old", old), of("new", new));
        let written = |(function, text)| Written { function, text };
        same.moved_hides_a_change(written((&base.0, &base.1)), written((&head.0, &head.1)))
    };
    assert!(!hides("old: () => a,", "new: () => a,"));
    assert!(hides("old: () => a,", "new: async () => a,"));
}

/// The Indexers read only UTF-8. If one gives something else, its bytes count.
#[test]
fn a_moved_function_that_is_not_utf_8_hides_a_change_if_a_byte_differs() {
    let same = both_of(some_inside(), some_inside());
    let (function, text) = moved("old", "fn old() { \"?\" }");
    let with = |byte: u8| -> Vec<u8> {
        let bytes = text.iter().map(|it| if *it == b'?' { byte } else { *it });
        bytes.collect()
    };
    let hides = |base: &[u8], head: &[u8]| {
        let function = &function;
        let written = |text| Written { function, text };
        same.moved_hides_a_change(written(base), written(head))
    };
    assert!(!hides(&with(0xff), &with(0xff)));
    assert!(hides(&with(0xff), &with(0xfe)));
    assert!(hides(&with(0xff), &with(b'?')));
}

/// The own texts of these bodies differ, as the Openers write them, where the code differs only in
/// what the comparison of the code leaves out.
#[test]
fn a_moved_function_hides_a_change_if_the_own_text_of_its_body_differs() {
    let reads = |own: &str| InsideParts {
        text: text(own),
        ..some_inside()
    };
    for (what, [old_text, new_text], pair) in [
        (
            "its name as what is given back",
            ["{ return p . title ; }", "{ return p . name ; }"],
            [
                ("title", "title(p) {\n  return p.title;\n}"),
                ("name", "name(p) {\n  return p.name;\n}"),
            ],
        ),
        (
            "its name in quotes",
            [r#"{ "old" }"#, r#"{ "new" }"#],
            [
                ("old", r#"fn old() { "old" }"#),
                ("new", r#"fn new() { "new" }"#),
            ],
        ),
        (
            "its name, but not called",
            ["{ return a ; }", "{ return b ; }"],
            [
                ("a", "function a() { return a; }"),
                ("b", "function b() { return b; }"),
            ],
        ),
        (
            "spaces in quotes",
            [r#"{ "a b" }"#, r#"{ "a  b" }"#],
            [
                ("old", r#"fn old() { "a b" }"#),
                ("new", r#"fn new() { "a  b" }"#),
            ],
        ),
        (
            "a comma in quotes",
            [r#"{ "(a,)" }"#, r#"{ "(a)" }"#],
            [
                ("old", r#"fn old() { "(a,)" }"#),
                ("new", r#"fn new() { "(a)" }"#),
            ],
        ),
        (
            "a tuple of one",
            ["{ ( 1 , ) }", "{ ( 1 ) }"],
            [("old", "fn old() { (1,) }"), ("new", "fn new() { (1) }")],
        ),
    ] {
        assert!(
            moved_hides(&both_of(reads(old_text), reads(new_text)), pair),
            "{what}"
        );
        // The code alone doesn't tell the two apart.
        assert!(
            !moved_hides(&both_of(reads(old_text), reads(old_text)), pair),
            "{what}"
        );
    }
}

/// Each with code that differs in nothing, so that only the lists can tell.
#[test]
fn a_moved_function_hides_what_a_function_in_both_commits_hides() {
    let without_calls = || InsideParts {
        left_out: vec![],
        ..some_inside()
    };
    let taking_first = |names: &[&str]| InsideParts {
        takes: taking(names).takes,
        ..some_inside()
    };
    let another_step = || InsideParts {
        steps: parts(vec![decide("x"), cube("b")]).steps,
        ..some_inside()
    };
    for (what, base, head, is_hidden) in [
        ("nothing", some_inside(), some_inside(), false),
        ("a constant", some_inside(), reworded(some_inside()), true),
        ("a call that went", some_inside(), without_calls(), true),
        ("a call that came", without_calls(), some_inside(), true),
        (
            "the order of what goes in",
            some_inside(),
            taking_first(&["b", "a"]),
            true,
        ),
        ("what goes in", some_inside(), taking_first(&["a"]), false),
        ("a step", some_inside(), another_step(), false),
        (
            "a step, a constant and a call that went",
            reworded(another_step()),
            without_calls(),
            false,
        ),
    ] {
        let pair = [("old", "fn old() {}"), ("new", "fn new() {}")];
        assert_eq!(moved_hides(&both_of(base, head), pair), is_hidden, "{what}");
    }
}

#[test]
fn parameters_that_changed_places_are_the_same_and_something_else_changed() {
    let list = both_of(taking(&["a", "b"]), taking(&["b", "a"]));
    assert_eq!(sheets(&list), ["= b", "= a"]);
    assert!(list.something_else);
    // One that went and one that came move no other.
    assert!(!both_of(taking(&["a", "b", "c"]), taking(&["b", "c", "d"])).something_else);
}

#[test]
fn if_anything_that_is_shown_differs_nothing_else_is_said_to_have_changed() {
    let using = |uses: &[Source]| InsideParts {
        steps: vec![InnerStep {
            uses: uses.iter().copied().collect(),
            ..cube("a")
        }],
        ..taking(&["a", "b"])
    };
    let giving = |gives| InsideParts {
        gives: Some(text(gives)),
        ..parts(vec![])
    };
    let leaves = |leaves| {
        let yes = way("yes", vec![]);
        parts(vec![diamond("x", vec![Way { leaves, ..yes }])])
    };
    let inner = |name| parts(vec![holding(cube("a"), vec![cube(name)])]);
    let differ = [
        (taking(&["a: T"]), taking(&["a: U"])),
        (taking(&["a"]), taking(&["a", "b"])),
        (giving("T"), giving("U")),
        (parts(vec![cube("a")]), parts(vec![cube("a"), cube("b")])),
        (parts(vec![given("a", "1")]), parts(vec![given("a", "2")])),
        (inner("b"), inner("c")),
        (leaves(None), leaves(Some(Leaves::Call))),
        (leaves(Some(Leaves::Call)), leaves(Some(Leaves::Round))),
        (using(&[input(1)]), using(&[input(2)])),
        (using(&[]), using(&[input(1)])),
        (using(&[input(1)]), using(&[])),
        (leaving_out([]), leaving_out([text("f ( )")])),
        (leaving_out([text("f ( )")]), leaving_out([])),
    ];
    for (base, head) in differ {
        let list = both_of(base.clone(), reworded(head));
        assert!(!list.something_else, "{base:?}");
    }
}

#[test]
fn a_function_in_one_commit_has_everything_there_and_nothing_else_changed() {
    let mut whole = InsideParts {
        steps: parts(vec![cube("a"), cube("b")]).steps,
        gives: Some(text("T")),
        left_out: leaving_out([text("f ( )")]).left_out,
        ..taking(&["a"])
    };
    whole.steps[1].uses = [input(1), from_step(1)].into();
    let everything = |list: ComparedInside| {
        assert!(!list.something_else);
        let mut rows = [sheets(&list), rows(&list), lines_of(&list), left_out(&list)].concat();
        rows.push(sign(list.gives.unwrap().change()).to_string());
        rows
    };
    let base = everything(compare(Sides::Base(made(whole.clone()))));
    let expected = ["- a", "- a", "- b", "- i1 to 2", "- 1 to 2", "- f ( )", "-"];
    assert_eq!(base, expected);
    let head = everything(compare(Sides::Head(made(whole))));
    assert_eq!(head, expected.map(|row| row.replacen('-', "+", 1)));
}

#[test]
fn a_line_is_the_same_if_what_gives_and_what_uses_are_whatever_their_numbers_in_each_commit() {
    // The user is step 2 in the base and 3 in the head, and what it uses is input 1 and step 1
    // there, and input 2 and step 2 here.
    let user = |uses: &[Source]| InnerStep {
        uses: uses.iter().copied().collect(),
        ..cube("user")
    };
    let base = InsideParts {
        steps: parts(vec![cube("giver"), user(&[input(1), from_step(1)])]).steps,
        ..taking(&["a"])
    };
    let head = vec![cube("new"), cube("giver"), user(&[input(2), from_step(2)])];
    let head = InsideParts {
        steps: parts(head).steps,
        ..taking(&["new", "a"])
    };
    let list = both_of(base.clone(), head);
    assert_eq!(rows(&list), ["+ new", "= giver", "= user"]);
    assert_eq!(lines_of(&list), ["= i2 to 3", "= 2 to 3"]);

    // The same numbers in both Commits can be other givers.
    let head = vec![cube("other"), user(&[input(1), from_step(1)])];
    let head = InsideParts {
        steps: parts(head).steps,
        ..taking(&["b"])
    };
    let list = both_of(base, head);
    assert_eq!(rows(&list), ["- giver", "+ other", "= user"]);
    let expected = ["- i1 to 3", "+ i2 to 3", "- 1 to 3", "+ 2 to 3"];
    assert_eq!(lines_of(&list), expected);
}

#[test]
fn a_step_inside_another_or_in_a_way_has_its_lines_too() {
    let uses = |number, name| InnerStep {
        uses: [from_step(number)].into(),
        ..cube(name)
    };
    let steps = || {
        vec![
            holding(named(MAP, "map"), vec![uses(1, "in it")]),
            diamond("x", vec![way("yes", vec![uses(2, "on yes")])]),
        ]
    };
    let list = both(steps(), steps());
    assert_eq!(lines_of(&list), ["= 1 to 2", "= 2 to 4"]);
}

#[test]
fn what_only_closures_name_is_said_by_the_numbers_of_the_list_in_each_commit() {
    let using = |name: &str, uses: &[Source], only: &[Source]| InnerStep {
        uses: uses.iter().copied().collect(),
        only_in_closures: only.iter().copied().collect(),
        ..cube(name)
    };
    // In the base the way of A stands first, and what is on that of B uses its step.
    let arm = |pattern: &str, step: InnerStep| way(pattern, vec![step]);
    let base = vec![diamond(
        "x",
        vec![
            arm("A", cube("one")),
            arm(
                "B",
                using("two", &[input(2), from_step(2)], &[input(2), from_step(2)]),
            ),
        ],
    )];
    let head = vec![diamond(
        "x",
        vec![
            arm("B", using("two", &[input(1)], &[])),
            arm("A", cube("one")),
        ],
    )];
    let list = both_of(
        InsideParts {
            takes: taking(&["old", "a"]).takes,
            ..parts(base)
        },
        InsideParts {
            takes: taking(&["a"]).takes,
            ..parts(head)
        },
    );
    assert_eq!(
        rows(&list),
        ["= x", "  = [B]", "    = two", "  = [A]", "    = one"]
    );
    let two = list.steps[0].ways[0].steps[0].step.sides();
    let (one, a) = (list.steps[0].ways[1].steps[0].number, &list.takes[1]);
    assert_eq!(a.change(), Change::Same);
    let a = Giver::Input(ListedInput::new(2).unwrap());
    // The step is the same though this isn't.
    assert_eq!(two.base().unwrap().only_in_closures, [a, Giver::Step(one)]);
    assert_eq!(two.head().unwrap().only_in_closures, []);
}

/// A Function that moved calls by an import what stood beside it before (D-198).
#[test]
fn two_steps_are_the_same_though_what_they_call_is_somewhere_else() {
    let get = QualifiedName::new("get").unwrap();
    let place = Place {
        line: LineNumber::new(1).unwrap(),
        column: Column::new(0),
    };
    let call = Call {
        place,
        name: text("get"),
        text: text("get ( )"),
        called: Called::NotKnown,
    };
    let calls = |called: Option<Called>| InnerStep {
        calls: vec![Call {
            called: called.clone().unwrap_or(Called::NotKnown),
            ..call.clone()
        }],
        called,
        ..cube("get")
    };
    let all = [
        None,
        Some(Called::NotKnown),
        Some(Called::InFunction),
        Some(Called::InFile(get)),
        Some(Called::Imported),
    ];
    for base in &all {
        for head in &all {
            let [one, other] = [base, head].map(|called| parts(vec![calls(called.clone())]));
            let list = both_of(one, other);
            assert_eq!(rows(&list), ["= get"]);
            let step = list.steps[0].step.sides();
            assert_eq!(&step.base().unwrap().called, base);
            assert_eq!(&step.head().unwrap().called, head);
        }
    }
}

#[test]
fn two_left_out_calls_are_the_same_though_their_code_is_somewhere_else() {
    let of = |called| {
        let mut parts = leaving_out([text("f ( )")]);
        parts.left_out[0].called = called;
        parts
    };
    let list = both_of(of(Called::InFunction), of(Called::Imported));
    assert_eq!(list.left_out.len(), 1);
    let call = &list.left_out[0];
    assert_eq!(call.base().unwrap().called, Called::InFunction);
    assert_eq!(call.head().unwrap().called, Called::Imported);
}

/// By their numbers in the list, though the base had the two inputs the other way round.
#[test]
fn what_only_closures_name_is_sorted_as_the_list_is() {
    let with = |inputs: &[&str]| InsideParts {
        takes: taking(inputs).takes,
        ..parts(vec![InnerStep {
            uses: [input(1), input(2)].into(),
            only_in_closures: [input(1), input(2)].into(),
            ..cube("f")
        }])
    };
    let list = both_of(with(&["a", "b"]), with(&["b", "a"]));
    let both = [1, 2].map(|number| Giver::Input(ListedInput::new(number).unwrap()));
    let step = list.steps[0].step.sides();
    assert_eq!(step.base().unwrap().only_in_closures, both);
    assert_eq!(step.head().unwrap().only_in_closures, both);
}

fn ending(step: InnerStep, leaves: Leaves) -> InnerStep {
    InnerStep {
        may_leave: Some(leaves),
        ..step
    }
}

/// Where the call can end in the first step of such a Function.
fn can_end(step: InnerStep) -> Option<CanEnd> {
    let list = both(vec![], vec![step]);
    assert_eq!(list.steps[0].can_end(model::Side::Base), None);
    list.steps[0].can_end(model::Side::Head)
}

#[test]
fn the_call_can_end_in_a_step_that_leaves_it_or_has_a_way_that_does() {
    let deciding = |leaves| {
        let yes = Way {
            leaves,
            ..way("yes", vec![])
        };
        diamond("x", vec![yes, way("no", vec![])])
    };
    assert_eq!(can_end(cube("a")), None);
    assert_eq!(can_end(deciding(None)), None);
    // Each other thing that can be left is still in the call.
    for (leaves, expected) in [
        (Leaves::Call, Some(CanEnd::Here)),
        (Leaves::Callback, None),
        (Leaves::Round, None),
        (Leaves::Loop, None),
        (Leaves::Switch, None),
        (Leaves::Block, None),
        (Leaves::Catch, None),
    ] {
        assert_eq!(can_end(ending(cube("a"), leaves)), expected, "{leaves:?}");
        assert_eq!(can_end(deciding(Some(leaves))), expected, "{leaves:?}");
        let further_in = expected.map(|_| CanEnd::Inside);
        for step in [ending(cube("a"), leaves), deciding(Some(leaves))] {
            let within = holding(named(MAP, "map"), vec![cube("b"), step.clone()]);
            assert_eq!(can_end(within.clone()), further_in, "{leaves:?}");
            let on_a_way = diamond("y", vec![way("yes", vec![]), way("no", vec![within])]);
            assert_eq!(can_end(on_a_way), further_in, "{leaves:?}");
        }
    }
    // Here says more than further in.
    let both = holding(
        ending(cube("a"), Leaves::Call),
        vec![ending(cube("b"), Leaves::Call)],
    );
    assert_eq!(can_end(both), Some(CanEnd::Here));
}

#[test]
fn where_the_call_can_end_is_asked_for_one_commit() {
    let ends = || ending(cube("ends"), Leaves::Call);
    let on_ways = |yes, no| diamond("x", vec![way("yes", yes), way("no", no)]);
    let list = both(
        vec![on_ways(vec![ends()], vec![])],
        vec![on_ways(vec![], vec![ends()])],
    );
    let [yes, no] = &list.steps[0].ways[..] else {
        panic!("{list:?}");
    };
    for (side, on_yes, on_no) in [
        (model::Side::Base, true, false),
        (model::Side::Head, false, true),
    ] {
        assert_eq!(list.steps[0].can_end(side), Some(CanEnd::Inside));
        assert_eq!(yes.can_end_inside(side), on_yes);
        assert_eq!(no.can_end_inside(side), on_no);
    }
    // Where a way itself ends the call is on the way, and not inside it.
    let leaving = Way {
        leaves: Some(Leaves::Call),
        ..way("yes", vec![cube("a")])
    };
    let list = both(vec![], vec![diamond("x", vec![leaving])]);
    assert!(!list.steps[0].ways[0].can_end_inside(model::Side::Head));
    // The question mark came.
    let list = both(vec![cube("ends")], vec![ends()]);
    assert_eq!(list.steps[0].can_end(model::Side::Base), None);
    assert_eq!(list.steps[0].can_end(model::Side::Head), Some(CanEnd::Here));
}

/// By its place in the list, the input that a walk through this begins with. One step uses the
/// inputs with these numbers.
fn first_value(inputs: &[&str], used: &[u32]) -> Option<u32> {
    let mut head = taking(inputs);
    head.steps = vec![InnerStep {
        uses: used.iter().map(|number| input(*number)).collect(),
        ..cube("f")
    }];
    let list = both_of(parts(vec![]), head);
    assert_eq!(list.first_value(model::Side::Base), None);
    list.first_value(model::Side::Head).map(|it| it.get())
}

#[test]
fn a_walk_begins_with_the_first_value_that_is_used_and_plain() {
    let inputs = ["ctx: Ctx", "all: Vec<u8>", "slug: string", "n: number"];
    assert_eq!(first_value(&inputs, &[1, 2, 3, 4]), Some(3));
    assert_eq!(first_value(&inputs, &[1, 2, 4]), Some(4));
    assert_eq!(first_value(&inputs, &[1, 2]), Some(1));
    assert_eq!(first_value(&inputs, &[2]), Some(2));
    assert_eq!(first_value(&inputs, &[]), None);
    assert_eq!(first_value(&["self", "a: u8"], &[1, 2]), Some(2));
    assert_eq!(first_value(&["self", "a"], &[1, 2]), Some(1));
}

#[test]
fn a_type_is_plain_if_it_holds_one_text_one_number_or_yes_or_no() {
    for (written, is_plain) in [
        ("String", true),
        ("&str", true),
        ("& 'a str", true),
        ("&'a mut Option<&str>", true),
        ("&'static str", true),
        ("&'_ str", true),
        ("&mut u32", true),
        ("char", true),
        ("bool", true),
        ("usize", true),
        ("i8", true),
        ("i16", true),
        ("i32", true),
        ("i64", true),
        ("i128", true),
        ("isize", true),
        ("u16", true),
        ("u64", true),
        ("u128", true),
        ("f32", true),
        ("Option<Option<f64>>", true),
        ("Option < u8 >", true),
        ("string", true),
        ("number", true),
        ("bigint", true),
        ("boolean", true),
        ("string | undefined", true),
        ("string|null", true),
        ("(string | undefined)", true),
        ("| string | number", true),
        ("(string | null) | undefined", true),
        ("string[]", false),
        ("(string | undefined)[]", false),
        ("&[u8]", false),
        ("[String]", false),
        ("[u8; 4]", false),
        ("Vec<String>", false),
        ("Array<string>", false),
        ("Option<Vec<u8>>", false),
        ("Option<Slug>", false),
        ("Option", false),
        ("Option | string", false),
        ("Slug", false),
        ("strings", false),
        ("my_str", false),
        ("std::string::String", false),
        ("string & Tag", false),
        ("string | Slug", false),
        ("'a' | 'b'", false),
        ("string | 'a'", false),
        ("string | 'a b'", false),
        ("string | \"a\"", false),
        ("string | 1", false),
        ("(a: string) => number", false),
        ("fn(u8) -> bool", false),
        ("{ a: string }", false),
        ("(String, u8)", false),
        ("impl Into<String>", false),
        ("&dyn Tr", false),
        ("unknown", false),
        ("Größe", false),
        ("undefined", false),
        ("null", false),
        ("&'a", false),
        ("()", false),
    ] {
        let first = first_value(&["ctx: Ctx", &format!("a: {written}")], &[1, 2]);
        let expected = if is_plain { 2 } else { 1 };
        assert_eq!(first, Some(expected), "{written}");
    }
}

#[test]
fn the_first_value_is_the_one_that_this_commit_uses_as_it_has_it() {
    let of = |inputs: &[&str], used: &[u32]| {
        let mut one = taking(inputs);
        one.steps = vec![InnerStep {
            uses: used.iter().map(|number| input(*number)).collect(),
            ..cube("f")
        }];
        one
    };
    let first = |base, head| {
        let list = both_of(base, head);
        [model::Side::Base, model::Side::Head].map(|side| {
            let first = list.first_value(side)?;
            let sides = list.takes[first.get() as usize - 1].sides();
            let of_side = if side == model::Side::Base {
                sides.base()
            } else {
                sides.head()
            };
            Some(of_side.unwrap().name.to_string())
        })
    };
    let some = |name: &str| Some(name.to_owned());
    // It got another Type.
    assert_eq!(
        first(
            of(&["c: C", "a: A"], &[1, 2]),
            of(&["c: C", "a: u8"], &[1, 2])
        ),
        [some("c"), some("a")]
    );
    // A step no longer uses it.
    assert_eq!(
        first(
            of(&["a: u8", "b: u8"], &[1, 2]),
            of(&["a: u8", "b: u8"], &[2])
        ),
        [some("a"), some("b")]
    );
    // It went, and another came.
    assert_eq!(
        first(of(&["a: u8"], &[1]), of(&["b: u8"], &[1])),
        [some("a"), some("b")]
    );
    assert_eq!(
        first(of(&["a: u8"], &[1]), of(&["a: u8"], &[])),
        [some("a"), None]
    );
}

#[test]
fn calls_left_out_with_one_text_are_matched_in_their_order_and_one_more_is_new() {
    let calls = |texts: &[&str]| leaving_out(texts.iter().map(|own| text(own)));
    let list = both_of(
        calls(&["a ( )", "b ( )"]),
        calls(&["a ( )", "a ( )", "c ( )", "b ( )"]),
    );
    let expected = ["= a ( )", "+ a ( )", "+ c ( )", "= b ( )"];
    assert_eq!(left_out(&list), expected);
    let list = both_of(calls(&["a ( )", "a ( )", "b ( )"]), calls(&["a ( )"]));
    assert_eq!(left_out(&list), ["= a ( )", "- a ( )", "- b ( )"]);
    let list = both_of(calls(&["a ( )", "a ( )"]), calls(&["a ( )", "a ( )"]));
    let columns = list.left_out.iter().map(|call| {
        let column = |call: &Call| call.place.column.get();
        (call.base().map(column), call.head().map(column))
    });
    let expected = [(Some(0), Some(0)), (Some(1), Some(1))];
    assert_eq!(columns.collect::<Vec<_>>(), expected);
}

#[test]
fn a_text_left_out_is_compared_whole_up_to_4_000_bytes_and_by_its_length_and_ends_past_that() {
    let is_same = |base: &str, head: &str| {
        let list = both_of(leaving_out([text(base)]), leaving_out([text(head)]));
        matches!(list.left_out[..], [Sides::Both { .. }])
    };
    // An `a` with `b` in place of the byte behind this many.
    let with = |length: usize, at: usize| {
        let mut bytes = vec![b'a'; length];
        bytes[at] = b'b';
        String::from_utf8(bytes).unwrap()
    };
    let plain = |length| "a".repeat(length);
    for at in [0, 1_999, 2_000, 3_999] {
        assert!(!is_same(&plain(4_000), &with(4_000, at)), "{at} of 4,000");
    }
    for at in [0, 1_999, 2_001, 4_000] {
        assert!(!is_same(&plain(4_001), &with(4_001, at)), "{at} of 4,001");
    }
    assert!(is_same(&plain(4_001), &with(4_001, 2_000)));
    assert!(is_same(&with(4_001, 0), &with(4_001, 0)));
    assert!(!is_same(&plain(4_001), &plain(4_002)));
    // The cut can go through a character.
    let long = "é".repeat(3_000);
    assert!(is_same(&long, &long));
    assert!(!is_same(&long, &format!("a{}b", "é".repeat(2_999))));
}

#[test]
fn a_hundred_thousand_calls_of_one_chain_that_were_left_out_are_compared() {
    // Compared whole, or each with each other one, they would take minutes.
    let calls = |start: &str| {
        let chain = text(&(start.to_owned() + &" . b ( )".repeat(100_000)));
        let end = |i: usize| start.len() + 8 * i;
        leaving_out((1..=100_000).map(|i| chain.part(0..end(i)).unwrap()))
    };
    let list = both_of(calls("a"), calls("a"));
    let mut calls_in_both = list.left_out.iter();
    assert!(calls_in_both.all(|call| matches!(call, Sides::Both { .. })));
    assert_eq!(list.left_out.len(), 100_000);
    let list = both_of(calls("a"), calls("c"));
    assert_eq!(list.left_out.len(), 200_000);
}

#[test]
fn a_condition_is_matched_whether_a_step_that_is_left_stands_before_or_behind_it() {
    let list = changes(vec![cube("a"), decide("x")], vec![decide("y"), cube("b")]);
    let expected = ["- a", "~ x => y", "  = [yes]", "  = [no]", "+ b"];
    assert_eq!(list, expected);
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
            called: own.called,
            uses: [].into(),
            only_in_closures: [].into(),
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
            only_in_closures: [].into(),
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

/// What gives something in one Commit: a step by its number there, a parameter by its name and Type.
fn giver_in(list: &ComparedInside, side: Side, giver: Giver) -> String {
    match giver {
        Giver::Step(number) => {
            let step = all(&list.steps)[number.get() as usize - 1];
            side.of(step.step.sides()).unwrap().number.to_string()
        }
        Giver::Input(number) => {
            let input = &list.takes[number.get() as usize - 1];
            format!("{:?}", side.of(input.sides()).unwrap())
        }
    }
}

/// What only closures name, as [`lines_in`] has the lines.
fn only_in_closures_in(list: &ComparedInside, side: Side) -> Vec<(u32, String)> {
    let steps = all(&list.steps);
    let own = steps.iter().filter_map(|step| side.of(step.step.sides()));
    let mut lines: Vec<_> = own
        .flat_map(|own| {
            assert!(own.only_in_closures.is_sorted());
            let givers = own.only_in_closures.iter();
            givers.map(|giver| (own.number.get(), giver_in(list, side, *giver)))
        })
        .collect();
    lines.sort();
    lines
}

/// The lines that one Commit has, each as the number of the user there and what gives: a step by
/// its number there, a parameter by its name and Type.
fn lines_in(list: &ComparedInside, side: Side) -> Vec<(u32, String)> {
    let steps = all(&list.steps);
    let own = |number: u32| {
        let step = steps[number as usize - 1];
        side.of(step.step.sides()).unwrap().number.get()
    };
    let other = match side {
        Side::Base => Presence::OnlyHead,
        Side::Head => Presence::OnlyBase,
    };
    let lines = list.uses.iter().filter(|line| line.presence != other);
    let lines = lines.map(|line| (own(line.user.get()), giver_in(list, side, line.giver)));
    let mut lines: Vec<_> = lines.collect();
    lines.sort();
    lines
}

/// These lines as they were handed in, written as in [`lines_in`].
fn handed_in(
    parts: &InsideParts,
    of: impl Fn(&InnerStep) -> &BTreeSet<Source>,
) -> Vec<(u32, String)> {
    let inside = made(parts.clone());
    let lines = inside.in_order().flat_map(|step| {
        of(step).iter().map(|source| match source {
            Source::Step(number) => (step.number.get(), number.to_string()),
            Source::Input(number) => {
                let input = &parts.takes[number.get() as usize - 1];
                (step.number.get(), format!("{input:?}"))
            }
        })
    });
    let mut lines: Vec<_> = lines.collect();
    lines.sort();
    lines
}

/// All of these steps and all in them, looked up without what the list says.
fn holds(steps: &[InnerStep]) -> Vec<&InnerStep> {
    let mut found: Vec<&InnerStep> = steps.iter().collect();
    let mut at = 0;
    while let Some(step) = found.get(at).copied() {
        found.extend(&step.inside);
        found.extend(step.ways.iter().flat_map(|way| &way.steps));
        at += 1;
    }
    found
}

fn ends_here(step: &InnerStep) -> bool {
    let mut ways = step.ways.iter();
    step.may_leave == Some(Leaves::Call) || ways.any(|way| way.leaves == Some(Leaves::Call))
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
                    "{symbol:?} {text} {bound_to:?} {may_leave:?} {word:?}"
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
    fn sheets_lines_and_left_out_calls_of_each_commit_are_there_once(base in any_inside(), head in any_inside()) {
        let list = both_of(base.clone(), head.clone());
        for (parts, side) in [(base, Side::Base), (head, Side::Head)] {
            let of_side = |inputs: &mut Vec<Input>| inputs.sort_by_key(|input| format!("{input:?}"));
            let mut takes: Vec<_> = list.takes.iter().filter_map(|it| side.of(it.sides()).cloned()).collect();
            let mut expected = parts.takes.clone();
            if let Side::Base = side {
                of_side(&mut takes);
                of_side(&mut expected);
            }
            prop_assert_eq!(takes, expected);
            let gives = list.gives.as_ref().and_then(|gives| side.of(gives.sides()));
            prop_assert_eq!(gives, parts.gives.as_ref());

            let mut left_out: Vec<_> = list.left_out.iter().filter_map(|call| side.of(call).cloned()).collect();
            left_out.sort_by_key(|call| call.place);
            let mut expected = parts.left_out.clone();
            expected.sort_by_key(|call| call.place);
            prop_assert_eq!(left_out, expected);

            prop_assert_eq!(lines_in(&list, side), handed_in(&parts, |step| &step.uses));
            let only = handed_in(&parts, |step| &step.only_in_closures);
            prop_assert_eq!(only_in_closures_in(&list, side), only);
        }
    }

    #[test]
    fn where_the_call_can_end_is_what_each_commit_has(base in any_inside(), head in any_inside()) {
        let list = both_of(base.clone(), head.clone());
        for (parts, side) in [(base, model::Side::Base), (head, model::Side::Head)] {
            let steps = all(&list.steps).into_iter().map(|step| {
                let own = step.step.sides();
                let own = if side == model::Side::Base { own.base() } else { own.head() };
                let ways = step.ways.iter().map(|way| way.can_end_inside(side));
                let mut ways: Vec<_> = ways.filter(|it| *it).collect();
                ways.sort_unstable();
                (own.map(|own| own.number.get()), step.can_end(side), ways)
            });
            let steps: Vec<_> = steps.collect();
            // A step that this Commit doesn't have can't end it, and neither can a way.
            for (own, can_end, ways) in &steps {
                prop_assert!(own.is_some() || (can_end.is_none() && ways.is_empty()));
            }
            let mut steps: Vec<_> = steps.into_iter().filter(|(own, ..)| own.is_some()).collect();
            steps.sort_unstable_by_key(|(own, ..)| *own);

            let inside = made(parts);
            let expected = inside.in_order().map(|step| {
                let ends_in = |steps: &[InnerStep]| holds(steps).iter().any(|it| ends_here(it));
                let ways = step.ways.iter().map(|way| ends_in(&way.steps));
                let ways: Vec<_> = ways.filter(|it| *it).collect();
                let can_end = if ends_here(step) {
                    Some(CanEnd::Here)
                } else if !ways.is_empty() || ends_in(&step.inside) {
                    Some(CanEnd::Inside)
                } else {
                    None
                };
                (Some(step.number.get()), can_end, ways)
            });
            prop_assert_eq!(steps, expected.collect::<Vec<_>>());
        }
    }

    #[test]
    fn a_function_compared_with_itself_has_only_steps_that_are_the_same(parts in any_inside()) {
        let list = compare(Sides::Both { base: made(parts.clone()), head: made(parts) });
        prop_assert!(!list.something_else);
        prop_assert!(list.uses.iter().all(|line| line.presence == Presence::InBoth));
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
