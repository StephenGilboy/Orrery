//! The model of the inside of a Function: CORE-0010.
#![cfg(test)]

mod insides;

use core_rules::inside::{
    Call, CodeText, Column, Each, InnerNumber, InnerStep, Input, InputNumber, Inside, InsideError,
    InsideParts, Place, Symbol, Way,
};
use core_rules::model::LineNumber;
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
        leaves: false,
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
            if step.may_leave { " ?" } else { "" },
            calls.join(" "),
            step.lines.first().get(),
            step.lines.last().get(),
        ));
        self::rows(&step.inside, indent + 4, rows);
        for way in &step.ways {
            let leaves = if way.leaves { " leaves" } else { "" };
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
    let call = |name: &str, at: u32| Call {
        place: Place {
            line: line(at),
            column: Column::new(4),
        },
        name: text(name),
        text: text("f ( )"),
    };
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
}
