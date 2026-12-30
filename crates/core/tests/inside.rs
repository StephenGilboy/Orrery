//! The model of the inside of a Function: CORE-0010.
#![cfg(test)]

mod insides;

use core_rules::inside::{
    Call, Called, CodeText, Column, Each, InnerNumber, InnerStep, Input, InputNumber, Inside,
    InsideError, InsideParts, Place, Symbol, Way,
};
use core_rules::inside::{NotOpened, Opener};
use core_rules::model::{LineNumber, QualifiedName, RepoPath};
use insides::{
    CLAIMS_FOR_ROUTED, FIRST, any_inside, claims_for_routed, from_step, generated_lines, input,
    lines, step, text,
};
use proptest::prelude::*;

const FUNCTION: (u32, u32) = (10, 99);

/// An inside with these steps, two inputs and nothing else, in a Function on lines 10 to 99.
fn parts(steps: Vec<InnerStep>) -> InsideParts {
    let taken = Input {
        name: text("_"),
        written_type: None,
    };
    InsideParts {
        takes: vec![taken.clone(), taken],
        gives: None,
        steps,
        left_out: vec![],
        text: text("{ }"),
    }
}

fn made(parts: InsideParts) -> Result<Inside, InsideError> {
    Inside::new(lines(FUNCTION.0, FUNCTION.1), parts)
}

fn refused(steps: Vec<InnerStep>) -> InsideError {
    made(parts(steps)).unwrap_err()
}

fn line(number: u32) -> LineNumber {
    LineNumber::new(number).unwrap()
}

fn way(answer: &str, steps: Vec<InnerStep>) -> Way {
    Way {
        answer: text(answer),
        leaves: None,
        steps,
    }
}

/// A cube on the line with ten times its number.
fn cube(number: u32) -> InnerStep {
    step(number, Symbol::Cube, "f", number * 10)
}

fn diamond(number: u32, ways: Vec<Way>) -> InnerStep {
    InnerStep {
        ways,
        ..step(number, Symbol::Diamond, "a", number * 10)
    }
}

fn call_at(name: &str, at: u32, column: u32) -> Call {
    Call {
        place: Place {
            line: line(at),
            column: Column::new(column),
        },
        name: text(name),
        text: text("f ( )"),
        called: Called::NotKnown,
    }
}

/// The step on its own, inside another and in a way of a diamond. It is given its number, and its
/// line is ten times that.
fn everywhere(it: impl Fn(u32) -> InnerStep) -> [(u32, Vec<InnerStep>); 3] {
    let outer = InnerStep {
        inside: vec![it(2)],
        ..cube(1)
    };
    [
        (10, vec![it(1)]),
        (20, vec![outer]),
        (20, vec![diamond(1, vec![way("yes", vec![it(2)])])]),
    ]
}

/// Everything that can be said of what a step calls.
fn all_called() -> [Called; 4] {
    let get = QualifiedName::new("Store::get").unwrap();
    [
        Called::NotKnown,
        Called::InFunction,
        Called::InFile(get),
        Called::Imported,
    ]
}

#[test]
fn a_cube_says_where_its_only_call_leads_and_of_several_that_nobody_knows() {
    let with = |number: u32, calls: u32, called: &Called| {
        let at = number * 10;
        InnerStep {
            calls: (0..calls).map(|column| call_at("f", at, column)).collect(),
            called: Some(called.clone()),
            ..cube(number)
        }
    };
    let not_known = Called::NotKnown;
    for called in all_called() {
        for calls in [0, 1, 2, 3] {
            let is_right = calls == 1 || (calls > 1 && called == not_known);
            for (at, steps) in everywhere(|number| with(number, calls, &called)) {
                let line = line(at);
                let expected = match is_right {
                    true => Ok(Some(called.clone())),
                    false => Err(InsideError::WrongAboutCalls { line }),
                };
                let made = made(parts(steps));
                let last = made.map(|it| it.in_order().last().unwrap().called.clone());
                assert_eq!(last, expected, "{calls} calls, {called:?}");
            }
        }
    }
}

#[test]
fn a_cube_says_nothing_else_than_its_only_call_unless_one_of_them_does_not_know() {
    let other = Called::InFile(QualifiedName::new("Store::set").unwrap());
    let all = [&all_called()[..], &[other]].concat();
    for of_call in &all {
        for of_step in &all {
            let one = |called| InnerStep {
                calls: vec![Call {
                    called: of_call.clone(),
                    ..call_at("f", 10, 0)
                }],
                called,
                ..cube(1)
            };
            let fits = of_call == of_step || [of_call, of_step].contains(&&Called::NotKnown);
            let made = made(parts(vec![one(Some(of_step.clone()))]));
            let expected = match fits {
                true => Ok(of_call.clone()),
                false => Err(InsideError::WrongAboutCalls { line: line(10) }),
            };
            let said = made.map(|it| it.steps()[0].calls[0].called.clone());
            assert_eq!(
                said, expected,
                "{of_step:?} with a call that is {of_call:?}"
            );
            assert!(self::made(parts(vec![one(None)])).is_ok());
        }
    }
}

/// Each keeps its own answer, in a step that says that nobody knows, and left out.
#[test]
fn each_of_several_calls_says_where_it_leads() {
    let calls = |at| {
        let all = all_called().into_iter().zip(0..);
        let all = all.map(|(called, column)| Call {
            called,
            ..call_at("f", at, column)
        });
        all.collect::<Vec<_>>()
    };
    let step = InnerStep {
        calls: calls(10),
        called: Some(Called::NotKnown),
        ..cube(1)
    };
    let of = InsideParts {
        left_out: calls(20),
        ..parts(vec![step])
    };
    let inside = made(of).unwrap();
    for calls in [&inside.steps()[0].calls[..], inside.left_out()] {
        let said: Vec<_> = calls.iter().map(|call| call.called.clone()).collect();
        assert_eq!(said, all_called());
    }
}

#[test]
fn only_a_cube_says_where_what_it_calls_is() {
    let others = [
        Symbol::Diamond,
        Symbol::Funnel,
        Symbol::Hexagon(Each::ListCall),
        Symbol::Hexagon(Each::Loop),
        Symbol::Wedge,
    ];
    for symbol in others {
        for called in all_called() {
            let ways = match symbol {
                Symbol::Diamond => vec![way("yes", vec![])],
                _ => vec![],
            };
            let step = |called| InnerStep {
                calls: vec![call_at("f", 10, 0)],
                called,
                ways: ways.clone(),
                ..step(1, symbol, "a", 10)
            };
            let line = line(10);
            assert!(made(parts(vec![step(None)])).is_ok());
            let error = InsideError::WrongAboutCalls { line };
            assert_eq!(refused(vec![step(Some(called))]), error);
        }
    }
}

/// So a Function that no Indexer has read can still be compared and drawn.
#[test]
fn a_cube_with_a_call_may_say_nothing_of_where_it_leads() {
    let step = InnerStep {
        calls: vec![call_at("f", 10, 0)],
        ..cube(1)
    };
    let inside = made(parts(vec![step])).unwrap();
    assert_eq!(inside.steps()[0].called, None);
}

/// One row for each step, further in with each level.
fn rows(steps: &[InnerStep], indent: usize, rows: &mut Vec<String>) {
    for step in steps {
        let bound = step.bound_to.as_ref().map(CodeText::as_str);
        let calls: Vec<_> = step.calls.iter().map(|call| call.name.as_str()).collect();
        rows.push(format!(
            "{:indent$}{} {:?} {} -> {}{} [{}] {}-{}",
            "",
            step.number,
            step.symbol,
            step.name.as_str(),
            bound.unwrap_or("_"),
            if step.may_leave.is_some() { " ?" } else { "" },
            calls.join(" "),
            step.lines.first().get(),
            step.lines.last().get(),
        ));
        self::rows(&step.inside, indent + 4, rows);
        for way in &step.ways {
            let leaves = if way.leaves.is_some() { " leaves" } else { "" };
            let answer = way.answer.as_str();
            rows.push(format!("{:indent$}  {answer}{leaves}", ""));
            self::rows(&way.steps, indent + 4, rows);
        }
    }
}

#[test]
fn claims_for_routed_before_565_can_be_written_down_and_read_back() {
    let function = lines(FIRST, FIRST + CLAIMS_FOR_ROUTED.lines().count() as u32 - 1);
    let inside = Inside::new(function, claims_for_routed()).unwrap();

    let takes = inside.takes().iter().map(|input| {
        let written = input.written_type.as_ref().unwrap().as_str();
        (input.name.as_str(), written)
    });
    let expected = [
        ("ctx", "&CallContext"),
        ("spec", "&ToolSpec"),
        ("now", "UnixSeconds"),
    ];
    assert_eq!(takes.collect::<Vec<_>>(), expected);
    let gives = inside.gives().unwrap().as_str();
    assert_eq!(gives, "Result<ScopeClaims, CounterpointError>");

    let mut steps = vec![];
    rows(inside.steps(), 0, &mut steps);
    let expected = [
        "1 Diamond !ctx.token_scopes.allows(required) -> _ [allows] 467-467",
        "  yes leaves",
        "    2 Cube missing_scope -> _ [missing_scope] 468-468",
        "  no",
        "3 Funnel filter -> scopes [iter filter cloned collect] 471-476",
        "    4 Cube scope.motif() == audience -> _ [motif] 474-474",
        "5 Cube checked_add · and_then -> expires_at ? [get checked_add ok_or and_then] 477-481",
        "6 Cube ScopeClaims::new -> _ [ScopeClaims::new] 482-491",
    ];
    assert_eq!(steps, expected);

    let left_out: Vec<_> = inside
        .left_out()
        .iter()
        .map(|call| {
            let (line, column) = (call.place.line.get(), call.place.column.get());
            (line, column, call.name.as_str(), call.text.as_str())
        })
        .collect();
    let expected = [
        (466, 24, "required_scope", "spec . required_scope ( )"),
        (468, 15, "Err", "Err ( … )"),
        (470, 24, "name", "spec . name ( )"),
        (470, 31, "motif", "spec . name ( ) . motif ( )"),
        (483, 27, "clone", "ctx . issuer . clone ( )"),
        (484, 27, "clone", "audience . clone ( )"),
        (485, 29, "clone", "ctx . subject . clone ( )"),
        (486, 25, "clone", "ctx . grant . clone ( )"),
        (490, 29, "clone", "ctx . request . clone ( )"),
    ];
    assert_eq!(left_out, expected);
    let in_steps: usize = inside.in_order().map(|step| step.calls.len()).sum();
    assert_eq!(in_steps + left_out.len(), 21);

    let without_spaces = |text: &str| text.replace([' ', '\n'], "").replace(",}", "}");
    let body = CLAIMS_FOR_ROUTED
        .split_once("CounterpointError> ")
        .unwrap()
        .1;
    assert_eq!(without_spaces(inside.text().as_str()), without_spaces(body));

    assert_eq!(inside, Inside::new(function, claims_for_routed()).unwrap());
}

#[test]
fn a_hexagon_says_whether_it_is_a_loop() {
    let each = |each| made(parts(vec![step(1, Symbol::Hexagon(each), "x", 10)])).unwrap();
    assert_ne!(each(Each::Loop), each(Each::ListCall));
    assert_eq!(each(Each::Loop), each(Each::Loop));
}

#[test]
fn a_function_without_steps_has_an_inside() {
    let empty = InsideParts {
        takes: vec![],
        ..parts(vec![])
    };
    let inside = made(empty).unwrap();
    assert_eq!(inside.steps(), []);
    assert_eq!(inside.in_order().count(), 0);
}

#[test]
fn the_steps_inside_a_diamonds_condition_come_before_those_of_its_ways_way_by_way() {
    let ways = vec![way("yes", vec![cube(4), cube(5)]), way("no", vec![cube(6)])];
    let inner = InnerStep {
        inside: vec![cube(3)],
        ..cube(2)
    };
    let asked = InnerStep {
        inside: vec![inner],
        ..diamond(1, ways)
    };
    let inside = made(parts(vec![asked, cube(7)])).unwrap();
    let numbers: Vec<_> = inside.in_order().map(|step| step.number.get()).collect();
    assert_eq!(numbers, [1, 2, 3, 4, 5, 6, 7]);
}

#[test]
fn a_step_that_is_no_diamond_and_has_ways_is_refused() {
    for symbol in [
        Symbol::Funnel,
        Symbol::Hexagon(Each::ListCall),
        Symbol::Hexagon(Each::Loop),
        Symbol::Wedge,
        Symbol::Cube,
    ] {
        let with_a_way = |number| InnerStep {
            symbol,
            ..diamond(number, vec![way("yes", vec![])])
        };
        for (at, steps) in everywhere(with_a_way) {
            let error = InsideError::WaysWithoutDiamond { line: line(at) };
            assert_eq!(refused(steps), error, "{symbol:?}");
        }
    }
}

#[test]
fn a_diamond_without_a_way_is_refused_and_one_way_is_enough() {
    for (at, steps) in everywhere(|number| diamond(number, vec![])) {
        let error = InsideError::DiamondWithoutWays { line: line(at) };
        assert_eq!(refused(steps), error);
    }
    made(parts(vec![diamond(1, vec![way("else", vec![])])])).unwrap();
}

#[test]
fn two_ways_of_a_diamond_can_have_one_answer() {
    let ways = vec![way("Some(x)", vec![]), way("Some(x)", vec![])];
    made(parts(vec![diamond(1, ways)])).unwrap();
}

#[test]
fn an_empty_text_where_there_must_be_one_is_refused_with_the_line_of_its_step() {
    let nameless = |number| InnerStep {
        name: text(""),
        ..cube(number)
    };
    let bound = |number| InnerStep {
        bound_to: Some(text("")),
        ..cube(number)
    };
    let second_answer = |number| diamond(number, vec![way("yes", vec![]), way("", vec![])]);
    let all = [
        everywhere(nameless),
        everywhere(bound),
        everywhere(second_answer),
    ];
    for (at, steps) in all.into_iter().flatten() {
        assert_eq!(refused(steps), InsideError::EmptyText { line: line(at) });
    }
}

#[test]
fn a_refusal_names_the_first_line_of_a_step_on_many_lines_and_says_what_is_wrong() {
    let long = |number| InnerStep {
        lines: lines(20, 29),
        ..cube(number)
    };
    let nameless = InnerStep {
        name: text(""),
        ..long(1)
    };
    let with_a_way = InnerStep {
        ways: vec![way("yes", vec![])],
        ..long(1)
    };
    let without_a_way = InnerStep {
        symbol: Symbol::Diamond,
        ..long(1)
    };
    let using = |used| InnerStep {
        uses: [used].into(),
        ..long(1)
    };
    let in_a_closure = InnerStep {
        only_in_closures: [input(1)].into(),
        ..long(1)
    };
    for (step, words) in [
        (nameless, "a name, an answer or a Type on line 20 is empty"),
        (with_a_way, "the step on line 20 has ways and is no diamond"),
        (without_a_way, "the diamond on line 20 has no way"),
        (long(3), "the step on line 20 has the number 3 and not 1"),
        (
            using(from_step(4)),
            "the step on line 20 uses step 4, which is not above it",
        ),
        (
            using(input(5)),
            "the step on line 20 uses input 5, which is not above it",
        ),
        (
            in_a_closure,
            "the step on line 20 has input 1 in a closure and doesn't use it",
        ),
    ] {
        assert_eq!(refused(vec![step]).to_string(), words);
    }
}

#[test]
fn an_empty_text_in_what_goes_in_or_comes_out_is_refused_with_the_functions_first_line() {
    let whole = parts(vec![cube(1)]);
    let taken = |name: &str, written: &str| Input {
        name: text(name),
        written_type: Some(text(written)),
    };
    let takes = |inputs: Vec<Input>| InsideParts {
        takes: inputs,
        ..whole.clone()
    };
    let gives = |written: &str| InsideParts {
        gives: Some(text(written)),
        ..whole.clone()
    };
    made(takes(vec![taken("a", "A"), taken("b", "B")])).unwrap();
    made(gives("T")).unwrap();
    for wrong in [
        takes(vec![taken("a", "A"), taken("", "B")]),
        takes(vec![taken("a", "A"), taken("b", "")]),
        gives(""),
    ] {
        let error = InsideError::EmptyText { line: line(10) };
        assert_eq!(made(wrong), Err(error));
    }
}

#[test]
fn an_empty_own_text_is_kept() {
    let catch = InnerStep {
        text: text(""),
        ..diamond(1, vec![way("catch", vec![])])
    };
    let whole = InsideParts {
        text: text(""),
        ..parts(vec![catch])
    };
    let inside = made(whole).unwrap();
    assert_eq!(inside.steps()[0].text, text(""));
    assert_eq!(inside.text(), &text(""));
}

#[test]
fn numbers_start_at_one_and_none_is_left_out_or_there_twice() {
    assert_eq!(InnerNumber::new(0), None);
    assert_eq!(InputNumber::new(0), None);
    let nested = InnerStep {
        inside: vec![cube(3)],
        ..cube(1)
    };
    let ways_first = InnerStep {
        inside: vec![cube(3)],
        ..diamond(1, vec![way("yes", vec![cube(2)])])
    };
    let second_way_first = vec![way("yes", vec![cube(3)]), way("no", vec![cube(2)])];
    for (at, number, expected, steps) in [
        (20, 2, 1, vec![cube(2)]),
        (30, 3, 2, vec![cube(1), cube(3)]),
        (10, 1, 2, vec![cube(1), cube(1)]),
        (30, 3, 2, vec![nested, cube(2)]),
        (30, 3, 2, vec![ways_first]),
        (30, 3, 2, vec![diamond(1, second_way_first)]),
    ] {
        let error = InsideError::NumberOutOfOrder {
            line: line(at),
            number: InnerNumber::new(number).unwrap(),
            expected,
        };
        assert_eq!(refused(steps), error);
    }
}

#[test]
fn a_step_uses_only_what_goes_in_and_steps_above_it() {
    let using = |number, source| InnerStep {
        uses: [source].into(),
        ..cube(number)
    };
    for source in [
        from_step(1),
        from_step(2),
        from_step(3),
        from_step(9),
        input(3),
    ] {
        if source != from_step(1) {
            let error = InsideError::UsesWhatIsNotAbove {
                line: line(20),
                used: source,
            };
            assert_eq!(refused(vec![cube(1), using(2, source), cube(3)]), error);
        }
        for (at, steps) in everywhere(|number| using(number, source)) {
            let above = at == 20 && source == from_step(1);
            let error = InsideError::UsesWhatIsNotAbove {
                line: line(at),
                used: source,
            };
            let expected = if above { Ok(()) } else { Err(error) };
            assert_eq!(made(parts(steps)).map(|_| ()), expected);
        }
    }
    for source in [input(1), input(2)] {
        for (_, steps) in everywhere(|number| using(number, source)) {
            made(parts(steps)).unwrap();
        }
    }
    let all = InnerStep {
        uses: [input(1), input(2), from_step(1), from_step(2), from_step(3)].into(),
        ..cube(4)
    };
    let ways = vec![way("yes", vec![cube(2)]), way("no", vec![cube(3)])];
    made(parts(vec![diamond(1, ways), all])).unwrap();
}

#[test]
fn one_wrong_source_among_right_ones_is_refused_wherever_it_stands() {
    for used in [input(3), from_step(2)] {
        let wrong = InnerStep {
            uses: [input(1), input(2), from_step(1), used].into(),
            ..cube(2)
        };
        let line = line(20);
        let error = InsideError::UsesWhatIsNotAbove { line, used };
        assert_eq!(refused(vec![cube(1), wrong]), error);
    }
}

#[test]
fn what_only_a_closure_of_a_step_names_is_a_part_of_what_the_step_uses() {
    let own = [input(1), from_step(1)];
    for only in [vec![], vec![input(1)], vec![from_step(1)], own.to_vec()] {
        let step = InnerStep {
            uses: own.into(),
            only_in_closures: only.iter().copied().collect(),
            ..cube(2)
        };
        let inside = made(parts(vec![cube(1), step.clone()])).unwrap();
        assert_eq!(inside.in_order().last(), Some(&step));
    }
    for used in [input(2), input(3), from_step(9)] {
        let wrong = |number| InnerStep {
            uses: [input(1)].into(),
            only_in_closures: [input(1), used].into(),
            ..cube(number)
        };
        for (at, steps) in everywhere(wrong) {
            let line = line(at);
            let error = InsideError::NotUsedInAClosure { line, used };
            assert_eq!(made(parts(steps)), Err(error));
        }
    }
}

#[test]
fn what_is_wrong_in_the_last_of_many_steps_is_refused() {
    let nameless = InnerStep {
        name: text(""),
        ..cube(9)
    };
    let steps = (1..9).map(cube).chain([nameless]).collect();
    assert_eq!(refused(steps), InsideError::EmptyText { line: line(90) });
}

#[test]
fn a_call_without_a_name_is_refused_with_its_line_in_a_step_and_in_the_list() {
    let call = |name: &str, line: u32| call_at(name, line, 4);
    let error = InsideError::EmptyText { line: line(12) };
    let first = vec![call("", 12), call("f", 13)];
    let last = vec![call("f", 11), call("", 12)];
    for calls in [first, last] {
        let in_a_cube = |number| InnerStep {
            calls: calls.clone(),
            ..cube(number)
        };
        let in_a_diamond = |number| InnerStep {
            calls: calls.clone(),
            ..diamond(number, vec![way("yes", vec![])])
        };
        let all = [everywhere(in_a_cube), everywhere(in_a_diamond)];
        for (_, steps) in all.into_iter().flatten() {
            assert_eq!(refused(steps), error);
        }
        // The calls are looked at before what comes out.
        let left_out = InsideParts {
            left_out: calls,
            gives: Some(text("")),
            ..parts(vec![cube(1)])
        };
        assert_eq!(made(left_out), Err(error.clone()));
    }
}

#[test]
fn a_text_of_200_characters_is_shown_whole_and_a_longer_one_as_199_and_an_ellipsis() {
    for character in ["a", "é", "語", "🎼"] {
        let whole = text(&character.repeat(200));
        assert_eq!(whole.shown(), character.repeat(200));

        let longer = text(&character.repeat(201));
        assert_eq!(longer.shown(), character.repeat(199) + "…");
        assert_eq!(longer.as_str(), character.repeat(201));
    }
    assert_eq!(text("").shown(), "");
}

#[test]
fn a_part_of_a_text_is_equal_to_the_same_text_on_its_own_and_lies_in_the_same_memory() {
    let chain = text("Some ( « x . a ( ) . b ( ) )");
    let inner = chain.part(10..chain.as_str().len() - 2).unwrap();
    assert_eq!(inner, text("x . a ( ) . b ( )"));
    assert_ne!(inner, chain);
    assert_ne!(inner, text("x . a ( ) . c ( )"));
    let first = inner.part(0..9).unwrap();
    assert_eq!(first.as_str(), "x . a ( )");
    assert_eq!(first.shown(), "x . a ( )");
    assert!(std::ptr::eq(first.as_str(), &chain.as_str()[10..19]));
    assert_eq!(format!("{first:?}"), r#""x . a ( )""#);
    assert_eq!(first.to_string(), "x . a ( )");
}

#[test]
fn what_is_no_part_of_a_text_is_none() {
    let inner = text("ab«cd").part(1..5).unwrap();
    assert_eq!(inner.as_str(), "b«c");
    assert_eq!(inner.part(0..4), Some(inner.clone()));
    assert_eq!(inner.part(4..4), Some(text("")));
    assert_eq!(inner.part(0..2), None);
    assert_eq!(inner.part(2..4), None);
    assert_eq!(inner.part(0..5), None);
    assert_eq!(inner.part(5..5), None);
    let (start, end) = (3, 1);
    assert_eq!(inner.part(start..end), None);
}

#[test]
fn an_inside_can_go_from_thread_to_thread() {
    fn can<T: Send + Sync>() {}
    can::<Inside>();
}

#[test]
fn a_step_with_a_line_outside_the_function_is_refused() {
    let on = |first, last| {
        let in_place = move |outer: InnerStep| InnerStep {
            lines: lines(first, last),
            ..outer
        };
        let cubes = everywhere(|number| in_place(cube(number)));
        let diamonds = everywhere(|number| in_place(diamond(number, vec![way("yes", vec![])])));
        cubes.into_iter().chain(diamonds)
    };
    for (_, steps) in [on(10, 10), on(99, 99), on(10, 99)].into_iter().flatten() {
        made(parts(steps)).unwrap();
    }
    for (first, last) in [(9, 9), (9, 10), (99, 100), (100, 100), (9, 100)] {
        for (_, steps) in on(first, last) {
            let error = InsideError::OutsideFunction { line: line(first) };
            assert_eq!(refused(steps), error, "{first} to {last}");
        }
    }
}

#[test]
fn a_call_outside_the_function_is_refused_in_a_step_and_in_the_list() {
    for (at, is_inside) in [(9, false), (10, true), (99, true), (100, false)] {
        let calls = vec![call_at("f", 50, 0), call_at("f", at, 0)];
        let error = InsideError::OutsideFunction { line: line(at) };
        let expected = if is_inside { Ok(()) } else { Err(error) };
        for (_, steps) in everywhere(|number| InnerStep {
            calls: calls.clone(),
            ..cube(number)
        }) {
            assert_eq!(made(parts(steps)).map(|_| ()), expected, "line {at}");
        }
        let left_out = InsideParts {
            left_out: calls,
            ..parts(vec![cube(1)])
        };
        assert_eq!(made(left_out).map(|_| ()), expected, "line {at}");
    }
    // Of two mistakes in one call, the name comes first.
    let both = InsideParts {
        left_out: vec![call_at("", 9, 0)],
        ..parts(vec![])
    };
    let error = InsideError::EmptyText { line: line(9) };
    assert_eq!(made(both), Err(error));
}

#[test]
fn a_call_in_two_places_is_refused() {
    let with = |number, calls| InnerStep {
        calls,
        ..cube(number)
    };
    let (one, other) = (call_at("f", 20, 4), call_at("f", 20, 9));
    let same_place = call_at("g", 20, 4);
    let below = call_at("f", 21, 4);

    let in_one_step = parts(vec![with(1, vec![one.clone(), same_place.clone()])]);
    let in_two = parts(vec![with(1, vec![one.clone()]), with(2, vec![one.clone()])]);
    let outer = InnerStep {
        inside: vec![with(2, vec![one.clone()])],
        ..with(1, vec![one.clone()])
    };
    let left_out = |steps, left_out| InsideParts {
        left_out,
        ..parts(steps)
    };
    let in_step_and_list = left_out(vec![with(1, vec![one.clone()])], vec![one.clone()]);
    let in_list = left_out(vec![], vec![one.clone(), other.clone(), same_place]);
    for wrong in [
        in_one_step,
        in_two,
        parts(vec![outer]),
        in_step_and_list,
        in_list,
    ] {
        let error = InsideError::CallTwice { place: one.place };
        assert_eq!(made(wrong), Err(error));
    }
    let apart = left_out(vec![with(1, vec![one])], vec![other, below]);
    made(apart).unwrap();
}

#[test]
fn the_calls_left_out_come_by_their_place_and_those_of_a_step_as_they_run() {
    let calls = vec![
        call_at("third", 21, 1),
        call_at("second", 20, 9),
        call_at("first", 20, 4),
    ];
    let names = |calls: &[Call]| -> Vec<String> {
        calls.iter().map(|call| call.name.to_string()).collect()
    };
    let listed = InsideParts {
        left_out: calls.clone(),
        ..parts(vec![])
    };
    let listed = made(listed).unwrap();
    assert_eq!(names(listed.left_out()), ["first", "second", "third"]);

    let step = InnerStep { calls, ..cube(1) };
    let in_step = made(parts(vec![step])).unwrap();
    let calls = &in_step.steps()[0].calls;
    assert_eq!(names(calls), ["third", "second", "first"]);
}

/// Steps on line 50 with these numbers.
fn many(numbers: std::ops::RangeInclusive<u32>) -> Vec<InnerStep> {
    let steps = numbers.map(|number| step(number, Symbol::Cube, "f", 50));
    steps.collect()
}

#[test]
fn two_thousand_steps_are_taken_and_one_more_is_refused() {
    let spread = |last| {
        let ways = vec![way("yes", many(701..=1200)), way("no", many(1201..=1500))];
        let mut steps = vec![InnerStep {
            inside: many(2..=700),
            ways,
            ..step(1, Symbol::Diamond, "a", 50)
        }];
        steps.extend(many(1501..=last));
        steps
    };
    for steps in [many(1..=2000), spread(2000)] {
        let inside = made(parts(steps)).unwrap();
        assert_eq!(inside.in_order().count(), 2000);
    }
    for steps in [many(1..=2001), spread(2001)] {
        assert_eq!(refused(steps), InsideError::TooManySteps);
    }
}

/// 2,000 steps, inside one another and beside each other, that use this many of the `inputs`
/// together: the last one uses what the others leave.
fn using(mut lines: u32, inputs: u32) -> InsideParts {
    let mut steps = vec![InnerStep {
        inside: many(2..=1000),
        ..step(1, Symbol::Cube, "f", 50)
    }];
    steps.extend(many(1001..=2000));
    let (first, others) = steps.split_first_mut().unwrap();
    let all = first.inside.iter_mut().chain(others);
    for step in all {
        let here = if step.number.get() == 2000 { lines } else { 40 };
        step.uses = (1..=here).map(input).collect();
        lines -= here;
    }
    let takes = (0..inputs).map(|_| Input {
        name: text("a"),
        written_type: None,
    });
    InsideParts {
        takes: takes.collect(),
        ..parts(steps)
    }
}

#[test]
fn a_hundred_thousand_lines_of_use_are_taken_and_one_more_is_refused() {
    let inside = made(using(100_000, 30_000)).unwrap();
    let lines = inside.in_order().map(|step| step.uses.len());
    assert_eq!(lines.sum::<usize>(), 100_000);
    let refused = made(using(100_001, 30_000)).unwrap_err();
    assert_eq!(refused, InsideError::TooMuchUsed);
}

/// One step inside the other, or in a way of the other, down to this level. Each is on the line
/// of its level, or on 99.
fn nested(depth: u32, in_ways: bool) -> Vec<InnerStep> {
    let mut below = vec![];
    for number in (1..=depth).rev() {
        let line = (number + 9).min(99);
        let outer = if in_ways {
            InnerStep {
                ways: vec![way("yes", vec![]), way("no", below)],
                ..step(number, Symbol::Diamond, "a", line)
            }
        } else {
            InnerStep {
                inside: below,
                ..step(number, Symbol::Cube, "f", line)
            }
        };
        below = vec![outer];
    }
    below
}

#[test]
fn steps_32_deep_are_taken_and_33_deep_are_refused() {
    for in_ways in [false, true] {
        let inside = made(parts(nested(32, in_ways))).unwrap();
        assert_eq!(inside.in_order().count(), 32);
        let error = InsideError::TooDeep { line: line(42) };
        assert_eq!(refused(nested(33, in_ways)), error);
    }
}

#[test]
fn steps_100_000_deep_are_refused_and_do_not_end_the_app() {
    let too_deep = InsideError::TooDeep { line: line(42) };
    for in_ways in [false, true] {
        assert_eq!(refused(nested(100_000, in_ways)), too_deep);
    }
    let mut deep_way_first = vec![];
    for number in (1..=100_000_u32).rev() {
        let ways = vec![way("yes", deep_way_first), way("no", vec![])];
        deep_way_first = vec![InnerStep {
            ways,
            ..step(number, Symbol::Diamond, "a", (number + 9).min(99))
        }];
    }
    assert_eq!(refused(deep_way_first), too_deep);

    // Refused for something else, before the depth is known.
    let mut nameless = nested(100_000, false);
    nameless[0].name = text("");
    assert_eq!(refused(nameless), InsideError::EmptyText { line: line(10) });
}

#[test]
fn a_chain_of_100_000_calls_that_were_left_out_is_written_down_once() {
    const CALL: &str = " . a ( )";
    let chain = text(&format!("x{}", CALL.repeat(100_000)));
    let left_out = (1..=100_000_u32).map(|number| Call {
        text: chain.part(0..1 + CALL.len() * number as usize).unwrap(),
        ..call_at("a", 50, number)
    });
    let whole = InsideParts {
        left_out: left_out.collect(),
        ..parts(vec![])
    };
    let inside = made(whole).unwrap();
    assert_eq!(inside.left_out().len(), 100_000);
    // Not compared as texts: a failure would print gigabytes.
    let start = chain.as_str().as_ptr();
    let share = |call: &Call| std::ptr::eq(call.text.as_str().as_ptr(), start);
    assert!(inside.left_out().iter().all(share));
    let longest = &inside.left_out()[99_999].text;
    assert!(longest == &chain);
}

#[test]
fn each_refusal_says_where_it_is() {
    let place = call_at("f", 20, 4).place;
    for (error, words) in [
        (
            InsideError::OutsideFunction { line: line(9) },
            "the step or call on line 9 lies outside the Function",
        ),
        (
            InsideError::CallTwice { place },
            "the call on line 20 after 4 bytes is there twice",
        ),
        (InsideError::TooManySteps, "there are more than 2000 steps"),
        (
            InsideError::TooMuchUsed,
            "the steps have more than 100000 lines of what they use",
        ),
        (
            InsideError::TooDeep { line: line(42) },
            "the step on line 42 is more than 32 deep",
        ),
    ] {
        assert_eq!(error.to_string(), words);
    }
}

#[test]
fn a_function_that_is_too_large_says_so_and_a_mistake_of_an_indexer_is_not_understood() {
    let line = line(20);
    let number = InnerNumber::new(1).unwrap();
    let place = call_at("f", 20, 4).place;
    for (error, reason) in [
        (InsideError::TooManySteps, NotOpened::TooManySteps),
        (InsideError::TooDeep { line }, NotOpened::TooDeep),
        (InsideError::TooMuchUsed, NotOpened::TooMuchUsed),
        (InsideError::EmptyText { line }, NotOpened::NotUnderstood),
        (
            InsideError::WaysWithoutDiamond { line },
            NotOpened::NotUnderstood,
        ),
        (
            InsideError::DiamondWithoutWays { line },
            NotOpened::NotUnderstood,
        ),
        (
            InsideError::NumberOutOfOrder {
                line,
                number,
                expected: 2,
            },
            NotOpened::NotUnderstood,
        ),
        (
            InsideError::UsesWhatIsNotAbove {
                line,
                used: from_step(1),
            },
            NotOpened::NotUnderstood,
        ),
        (
            InsideError::NotUsedInAClosure {
                line,
                used: from_step(1),
            },
            NotOpened::NotUnderstood,
        ),
        (
            InsideError::OutsideFunction { line },
            NotOpened::NotUnderstood,
        ),
        (InsideError::CallTwice { place }, NotOpened::NotUnderstood),
        (
            InsideError::WrongAboutCalls { line },
            NotOpened::NotUnderstood,
        ),
    ] {
        assert_eq!(NotOpened::from(error), reason);
    }
}

/// Knows one File, whose text says for each name what comes of opening it.
struct Made;

impl Opener for Made {
    fn open(
        &self,
        path: &RepoPath,
        bytes: &[u8],
        name: &QualifiedName,
    ) -> Option<Result<Inside, NotOpened>> {
        if path.as_str() != "a.rs" {
            return Some(Err(NotOpened::NotUnderstood));
        }
        let text = std::str::from_utf8(bytes).unwrap();
        let mut rows = text.lines().filter_map(|row| row.split_once(' '));
        let steps = match rows.find(|(of, _)| *of == name.as_str()) {
            None => return Some(Err(NotOpened::NoSuchFunction)),
            Some((_, "declared")) => return Some(Err(NotOpened::NoBody)),
            Some((_, "no thread")) => return None,
            Some((_, "deep")) => nested(33, false),
            Some((_, steps)) => many(1..=steps.parse().unwrap()),
        };
        Some(made(parts(steps)).map_err(NotOpened::from))
    }
}

#[test]
fn opening_a_function_gives_its_inside_or_the_reason_there_is_none_or_nothing_without_a_thread() {
    let opener: &dyn Opener = &Made;
    let open = |path: &str, name: &str| {
        let bytes = b"f 3\nlarge 2001\ndeep deep\nT::g declared\nlater no thread\n";
        let (path, name) = (RepoPath::new(path), QualifiedName::new(name));
        let answer = opener.open(&path.unwrap(), bytes, &name.unwrap());
        answer.map(|inside| inside.map(|inside| inside.steps().len()))
    };
    assert_eq!(open("a.rs", "f"), Some(Ok(3)));
    assert_eq!(open("a.rs", "h"), Some(Err(NotOpened::NoSuchFunction)));
    assert_eq!(open("a.rs", "T::g"), Some(Err(NotOpened::NoBody)));
    assert_eq!(open("a.txt", "f"), Some(Err(NotOpened::NotUnderstood)));
    assert_eq!(open("a.rs", "large"), Some(Err(NotOpened::TooManySteps)));
    assert_eq!(open("a.rs", "deep"), Some(Err(NotOpened::TooDeep)));
    assert_eq!(open("a.rs", "later"), None);
}

#[test]
fn each_reason_has_its_words() {
    for (reason, words) in [
        (
            NotOpened::NoSuchFunction,
            "there is no such Function in the File",
        ),
        (NotOpened::NoBody, "the Function has no body"),
        (
            NotOpened::NotUnderstood,
            "the Function's body can't be understood",
        ),
        (
            NotOpened::TooManySteps,
            "the Function has more than 2000 steps",
        ),
        (
            NotOpened::TooDeep,
            "the Function has steps more than 32 deep",
        ),
        (
            NotOpened::TooMuchUsed,
            "the Function's steps use more than can be followed",
        ),
    ] {
        assert_eq!(reason.to_string(), words);
    }
}

/// The numbers in the order D-125 has, worked out the plain way.
fn plain_order(steps: &[InnerStep], numbers: &mut Vec<u32>) {
    for step in steps {
        numbers.push(step.number.get());
        plain_order(&step.inside, numbers);
        for way in &step.ways {
            plain_order(&way.steps, numbers);
        }
    }
}

proptest! {
    #[test]
    fn any_inside_that_is_right_is_taken_and_gives_each_step_once_in_order(parts in any_inside()) {
        let inside = Inside::new(generated_lines(), parts.clone()).unwrap();
        let numbers: Vec<_> = inside.in_order().map(|step| step.number.get()).collect();
        let mut plain = vec![];
        plain_order(&parts.steps, &mut plain);
        prop_assert_eq!(&numbers, &plain);
        prop_assert_eq!(numbers.len(), (1..).zip(&plain).filter(|(at, number)| at == *number).count());
        prop_assert_eq!(inside.steps(), &parts.steps[..]);
        prop_assert_eq!(inside.takes(), &parts.takes[..]);
        prop_assert_eq!(inside.gives(), parts.gives.as_ref());
    }

    #[test]
    fn two_steps_with_their_numbers_swapped_are_refused(parts in any_inside()) {
        prop_assume!(parts.steps.len() > 1);
        let mut parts = parts;
        let (first, second) = (parts.steps[0].number, parts.steps[1].number);
        parts.steps[0].number = second;
        parts.steps[1].number = first;
        let error = InsideError::NumberOutOfOrder {
            line: parts.steps[0].lines.first(),
            number: second,
            expected: 1,
        };
        prop_assert_eq!(Inside::new(generated_lines(), parts), Err(error));
    }
    #[test]
    fn a_call_of_a_step_that_is_also_left_out_is_refused(parts in any_inside(), which in any::<prop::sample::Index>()) {
        let whole = Inside::new(generated_lines(), parts.clone()).unwrap();
        let calls: Vec<_> = whole.in_order().flat_map(|step| &step.calls).collect();
        prop_assume!(!calls.is_empty());
        let twice = which.get(&calls);
        let mut parts = parts;
        parts.left_out.push((*twice).clone());
        let error = InsideError::CallTwice { place: twice.place };
        prop_assert_eq!(Inside::new(generated_lines(), parts), Err(error));
    }
}
