//! Where the steps inside a Function stand: CORE-0012. The places are worked out from the text of
//! D-122, D-137 and D-161, outside this repository.
#![cfg(test)]

#[path = "insides/after_565.rs"]
mod after_565;
mod insides;

use std::collections::{BTreeMap, BTreeSet};
use std::num::NonZeroU32;

use after_565::{FIRST_AFTER, claims_after_565};
use core_rules::inside::{
    Band, BandKind, Change, ComparedInside, ComparedStep, Each, End, Giver, InnerNumber, InnerStep,
    Inside, InsideParts, Leaves, Line, ListedStep, PlacedInside, PlacedStep, Sheet, Sides, Source,
    StepFloor, Symbol, Way, compare, place_inside,
};
use core_rules::map::BlockId;
use core_rules::model::{QualifiedName, RepoPath};
use core_rules::walk::{InnerPath, MapPlace};
use core_rules::world::{Place, Presence, Rectangle};
use insides::{
    FIRST, any_inside, any_leaves, claims_for_routed, from_step, generated_lines, input, lines,
    step, text,
};
use proptest::collection::vec;
use proptest::prelude::*;

fn cube(name: &str) -> InnerStep {
    step(1, Symbol::Cube, name, 1)
}

fn cubes(count: usize) -> Vec<InnerStep> {
    vec![cube("a"); count]
}

/// A cube that uses these.
fn using(name: &str, uses: &[Source]) -> InnerStep {
    InnerStep {
        uses: uses.iter().copied().collect(),
        ..cube(name)
    }
}

fn way(answer: &str, steps: Vec<InnerStep>) -> Way {
    Way {
        answer: text(answer),
        leaves: None,
        steps,
    }
}

fn leaving(way: Way) -> Way {
    Way {
        leaves: Some(Leaves::Call),
        ..way
    }
}

fn diamond(asked: Vec<InnerStep>, ways: Vec<Way>) -> InnerStep {
    InnerStep {
        inside: asked,
        ways,
        ..step(1, Symbol::Diamond, "d", 1)
    }
}

/// Ways called 1, 2 and so on, each with one step of the same name.
fn ways(count: usize) -> Vec<Way> {
    let numbers = (1..=count).map(|number| number.to_string());
    numbers.map(|name| way(&name, vec![cube(&name)])).collect()
}

/// Gives the steps their numbers.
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

/// These steps, with nothing going in or out.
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

fn made(parts: InsideParts) -> Inside {
    Inside::new(generated_lines(), parts).unwrap()
}

fn both_of(base: InsideParts, head: InsideParts) -> ComparedInside {
    compare(Sides::Both {
        base: made(base),
        head: made(head),
    })
}

fn both(base: Vec<InnerStep>, head: Vec<InnerStep>) -> PlacedInside {
    place_inside(&both_of(parts(base), parts(head)))
}

/// Steps that are the same in both Commits.
fn placed(steps: Vec<InnerStep>) -> PlacedInside {
    both(steps.clone(), steps)
}

/// The bands of the first step, which is a diamond.
fn bands(placed: &PlacedInside) -> &[Band] {
    match &placed.steps[0].floor {
        Some(StepFloor::Bands(bands)) => bands,
        other => panic!("{other:?} is no floor of a diamond"),
    }
}

/// The steps on the floor of a step that has no ways.
fn within(step: &PlacedStep) -> &[PlacedStep] {
    match &step.floor {
        Some(StepFloor::Steps(steps)) => steps,
        other => panic!("{other:?} is no floor of steps"),
    }
}

/// What each band is for, with a `*` if it changed.
fn kinds(bands: &[Band]) -> Vec<String> {
    let kind = |band: &Band| match &band.kind {
        BandKind::Asked => "asked".to_owned(),
        BandKind::Way { answer, leaves } if leaves.change() == Change::Same => answer.to_string(),
        BandKind::Way { answer, .. } => format!("{answer}*"),
        BandKind::More { ways, changed } => {
            format!("{ways} more{}", if *changed { "*" } else { "" })
        }
    };
    bands.iter().map(kind).collect()
}

/// Whether two lengths differ by no more than the last digits that a script wrote down.
fn assert_near<const N: usize>(found: [f64; N], expected: [f64; N]) {
    let near = found
        .iter()
        .zip(expected)
        .all(|(a, b)| (a - b).abs() < 1e-5);
    assert!(near, "{found:?} is not {expected:?}");
}

/// x, y, width, depth and height.
fn assert_at(place: Place, expected: [f64; 5]) {
    let Place {
        x,
        y,
        width,
        depth,
        height,
    } = place;
    assert_near([x, y, width, depth, height], expected);
}

fn assert_on(rectangle: Rectangle, expected: [f64; 4]) {
    let Rectangle { x, y, width, depth } = rectangle;
    assert_near([x, y, width, depth], expected);
}

fn path(numbers: &[u32]) -> InnerPath {
    let numbers = numbers.iter().map(|number| NonZeroU32::new(*number));
    InnerPath::new(numbers.collect::<Option<_>>().unwrap()).unwrap()
}

/// One row for each line: which Commit has it, from where and to where. `i` is a parameter and
/// `more` the last band of that diamond.
fn rows(lines: &[Line]) -> Vec<String> {
    let end = |end| match end {
        End::Input(number) => format!("i{number}"),
        End::Step(number) => number.to_string(),
        End::More(diamond) => format!("more {diamond}"),
    };
    let row = |line: &Line| {
        let sign = match line.presence {
            Presence::InBoth => '=',
            Presence::OnlyBase => '-',
            Presence::OnlyHead => '+',
        };
        format!("{sign} {} to {}", end(line.from), end(line.to))
    };
    lines.iter().map(row).collect()
}

mod claims_for_routed_of_565 {
    use super::*;

    fn list() -> ComparedInside {
        let last = FIRST + 30;
        compare(Sides::Both {
            base: Inside::new(lines(FIRST, last), claims_for_routed()).unwrap(),
            head: Inside::new(lines(FIRST_AFTER, last), claims_after_565()).unwrap(),
        })
    }

    #[test]
    fn it_has_three_sheets_then_five_steps_in_one_row_then_one_sheet() {
        let placed = place_inside(&list());
        let same = |sheet: &Sheet| sheet.change == Change::Same;
        assert_eq!(placed.takes.len(), 3);
        assert!(placed.takes.iter().chain(&placed.gives).all(same));
        for (sheet, y) in placed.takes.iter().zip([5.5, 25.5, 45.5]) {
            assert_at(sheet.place, [0.0, y, 12.0, 9.0, 2.0]);
        }
        assert_at(placed.gives.unwrap().place, [88.0, 25.5, 12.0, 9.0, 2.0]);

        let expected = [
            (1, Symbol::Diamond, Change::Same, 16.16, 2.016),
            (3, Symbol::Funnel, Change::OnlyBase, 30.56, 3.024),
            (5, Symbol::Cube, Change::Same, 44.96, 3.024),
            (6, Symbol::Cube, Change::OnlyHead, 59.36, 3.024),
            (7, Symbol::Cube, Change::Changed, 73.76, 3.024),
        ];
        assert_eq!(placed.steps.len(), expected.len());
        for (at, (step, expected)) in (1..).zip(placed.steps.iter().zip(expected)) {
            let (number, symbol, change, x, height) = expected;
            assert_eq!(step.number.get(), number);
            assert_eq!((step.symbol, step.change), (symbol, change));
            assert_eq!(step.id, path(&[at]));
            assert!(!step.changed_inside);
            assert_eq!(step.floor.is_some(), number < 5);
            assert_at(step.place, [x, 26.976, 10.08, 6.048, height]);
        }
    }

    #[test]
    fn its_funnel_has_a_floor_with_one_step_and_its_diamond_one_with_two_bands() {
        let placed = place_inside(&list());
        let [motif] = within(&placed.steps[1]) else {
            panic!("the funnel has one step")
        };
        assert_eq!((motif.number.get(), motif.change), (4, Change::OnlyBase));
        assert_eq!(motif.id, path(&[2, 1]));
        assert_eq!(placed.step_at(&motif.id), Some(motif));
        assert_at(motif.place, [5.0, 23.0, 23.333333, 14.0, 7.0]);

        let [yes, no] = bands(&placed) else {
            panic!("the diamond has two ways")
        };
        assert_eq!(kinds(bands(&placed)), ["yes", "no"]);
        let leaves = |band: &Band| match &band.kind {
            BandKind::Way { leaves, .. } => *leaves.sides().head().unwrap(),
            other => panic!("{other:?} is no way"),
        };
        assert_eq!([leaves(yes), leaves(no)], [Some(Leaves::Call), None]);
        assert_on(yes.rectangle, [0.0, 0.0, 100.0, 30.0]);
        assert_on(yes.answer, [0.0, 0.0, 12.0, 30.0]);
        assert_on(no.rectangle, [0.0, 30.0, 100.0, 30.0]);
        assert_on(no.answer, [0.0, 30.0, 12.0, 30.0]);
        assert_eq!(no.steps, []);
        let [missing] = yes.steps.as_slice() else {
            panic!("yes has one step")
        };
        assert_eq!((missing.number.get(), missing.change), (2, Change::Same));
        assert_eq!(missing.id, path(&[1, 1]));
        assert_at(missing.place, [18.3, 8.98, 20.066667, 12.04, 6.02]);
    }

    #[test]
    fn each_line_of_what_is_used_says_from_where_to_where_and_in_which_commit() {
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
        assert_eq!(rows(&place_inside(&list()).lines), expected);
    }
}

/// How many columns and rows these stand in.
fn grid(steps: &[PlacedStep]) -> (usize, usize) {
    let count = |of: fn(&Place) -> f64| {
        let places = steps.iter().map(|step| of(&step.place).to_bits());
        places.collect::<BTreeSet<_>>().len()
    };
    (count(|place| place.x), count(|place| place.y))
}

/// How many steps, their columns and rows, how wide each is, and the left and back edge of the
/// first and of the last.
type Rows = (usize, (usize, usize), f64, [f64; 2], [f64; 2]);

fn assert_rows(steps: &[PlacedStep], (count, columns_and_rows, width, first, last): Rows) {
    assert_eq!(steps.len(), count);
    assert_eq!(grid(steps), columns_and_rows, "{count}");
    let at = |step: &PlacedStep, [x, y]: [f64; 2]| {
        assert_at(step.place, [x, y, width, 0.6 * width, 0.3 * width]);
    };
    at(&steps[0], first);
    at(&steps[count - 1], last);
}

#[test]
fn up_to_six_steps_are_one_row_of_at_least_three_columns_and_more_are_nearly_square_cells() {
    let expected: [Rows; 10] = [
        (1, (1, 1), 16.8, [17.6, 24.96], [17.6, 24.96]),
        (2, (2, 1), 16.8, [17.6, 24.96], [41.6, 24.96]),
        (3, (3, 1), 16.8, [17.6, 24.96], [65.6, 24.96]),
        (5, (5, 1), 10.08, [16.16, 26.976], [73.76, 26.976]),
        (6, (6, 1), 8.4, [15.8, 27.48], [75.8, 27.48]),
        (7, (3, 3), 16.8, [17.6, 4.96], [17.6, 44.96]),
        (22, (6, 4), 8.4, [15.8, 4.98], [51.8, 49.98]),
        (30, (6, 5), 8.4, [15.8, 3.48], [75.8, 51.48]),
        (31, (7, 5), 7.2, [15.542857, 3.84], [36.114286, 51.84]),
        (
            139,
            (13, 11),
            3.876923,
            [14.830769, 1.564196],
            [59.138462, 56.10965],
        ),
    ];
    for rows in expected {
        assert_rows(&placed(cubes(rows.0)).steps, rows);
    }
    // They are read like text.
    let seven = placed(cubes(7)).steps;
    let edges = |step: &PlacedStep| (step.place.x, step.place.y);
    assert!(edges(&seven[1]).0 > edges(&seven[0]).0);
    assert_eq!(edges(&seven[2]).1, edges(&seven[0]).1);
    assert_eq!(edges(&seven[3]).0, edges(&seven[0]).0);
    assert!(edges(&seven[3]).1 > edges(&seven[2]).1);
}

#[test]
fn the_steps_inside_a_step_without_ways_have_the_whole_floor() {
    let expected: [Rows; 2] = [
        (6, (6, 1), 11.666667, [2.5, 26.5], [85.833333, 26.5]),
        (7, (4, 2), 17.5, [3.75, 9.75], [53.75, 39.75]),
    ];
    for rows in expected {
        let outer = InnerStep {
            inside: cubes(rows.0),
            ..step(1, Symbol::Hexagon(Each::Loop), "for", 1)
        };
        assert_rows(within(&placed(vec![outer]).steps[0]), rows);
    }
}

#[test]
fn the_steps_of_a_band_have_what_its_answer_leaves() {
    let of_first = |ways: Vec<Way>| {
        let placed = placed(vec![diamond(vec![], ways)]);
        bands(&placed)[0].steps.clone()
    };
    let two = |count| of_first(vec![way("yes", cubes(count)), way("no", vec![])]);
    assert_rows(
        &two(6),
        (6, (6, 1), 10.033333, [16.15, 11.99], [87.816667, 11.99]),
    );
    assert_rows(&two(7), (7, (5, 2), 12.04, [16.58, 3.888], [33.78, 18.888]));
    let eight = |count| {
        let mut ways = ways(8);
        ways[0].steps = cubes(count);
        of_first(ways)
    };
    // Here it is the depth of the band that they are as large as fits in.
    let first = [23.958333, 1.125];
    assert_rows(&eight(1), (1, (1, 1), 8.75, first, first));
    let (first, last) = ([15.433333, 1.743333], [72.766667, 1.743333]);
    assert_rows(&eight(7), (7, (7, 1), 6.688889, first, last));
}

#[test]
fn a_diamond_is_a_fifth_of_its_width_high_and_every_other_symbol_three_tenths() {
    let symbols = [
        (Symbol::Diamond, 1.68),
        (Symbol::Funnel, 2.52),
        (Symbol::Hexagon(Each::ListCall), 2.52),
        (Symbol::Hexagon(Each::Loop), 2.52),
        (Symbol::Wedge, 2.52),
        (Symbol::Cube, 2.52),
    ];
    let steps = symbols.map(|(symbol, _)| InnerStep {
        ways: match symbol {
            Symbol::Diamond => vec![way("yes", vec![])],
            _ => vec![],
        },
        ..step(1, symbol, "a", 1)
    });
    let placed = placed(steps.into());
    for (step, (symbol, height)) in placed.steps.iter().zip(symbols) {
        assert_eq!(step.symbol, symbol);
        assert_near([step.place.width, step.place.height], [8.4, height]);
    }
}

mod sheets {
    use super::*;
    use core_rules::inside::Input;

    fn taking(inputs: &[(&str, &str)], gives: Option<&str>) -> InsideParts {
        let input = |(name, written): &(&str, &str)| Input {
            name: text(name),
            written_type: Some(text(written)),
        };
        InsideParts {
            takes: inputs.iter().map(input).collect(),
            gives: gives.map(text),
            ..parts(vec![])
        }
    }

    #[test]
    fn a_function_without_steps_has_its_sheets_and_an_empty_floor() {
        let whole = taking(&[("a", "T")], Some("U"));
        let placed = place_inside(&both_of(whole.clone(), whole));
        assert_at(placed.takes[0].place, [0.0, 25.5, 12.0, 9.0, 2.0]);
        assert_at(placed.gives.unwrap().place, [88.0, 25.5, 12.0, 9.0, 2.0]);
        assert_eq!((placed.steps, placed.lines), (vec![], vec![]));

        let nothing = both(vec![], vec![]);
        assert_eq!((nothing.takes, nothing.gives), (vec![], None));
        assert!(nothing.steps.is_empty() && !nothing.something_else);
    }

    #[test]
    fn each_takes_the_middle_of_its_share_and_is_less_than_9_deep_if_there_are_many() {
        for (count, first, last, depth) in [
            (2, 10.5, 40.5, 9.0),
            (3, 5.5, 45.5, 9.0),
            (4, 3.6, 48.6, 7.8),
            (10, 1.44, 55.44, 3.12),
        ] {
            let inputs = vec![("a", "T"); count];
            let whole = taking(&inputs, None);
            let placed = place_inside(&both_of(whole.clone(), whole));
            assert_eq!((placed.takes.len(), placed.gives), (count, None));
            assert_at(placed.takes[0].place, [0.0, first, 12.0, depth, 2.0]);
            let end = placed.takes[count - 1].place;
            assert_at(end, [0.0, last, 12.0, depth, 2.0]);
        }
    }

    #[test]
    fn each_says_what_became_of_it() {
        let base = taking(&[("a", "T"), ("b", "T"), ("c", "T")], Some("U"));
        let head = taking(&[("a", "T"), ("b", "V"), ("d", "T")], None);
        let placed = place_inside(&both_of(base, head));
        let changes: Vec<_> = placed.takes.iter().map(|sheet| sheet.change).collect();
        use Change::{Changed, OnlyBase, OnlyHead, Same};
        assert_eq!(changes, [Same, Changed, OnlyBase, OnlyHead]);
        assert_eq!(placed.gives.unwrap().change, OnlyBase);
    }
}

#[test]
fn it_says_whether_something_else_changed() {
    let base = parts(cubes(1));
    let head = InsideParts {
        text: text("{ 1 }"),
        ..base.clone()
    };
    assert!(place_inside(&both_of(base.clone(), head)).something_else);
    assert!(!place_inside(&both_of(base.clone(), base)).something_else);
}

mod bands {
    use super::*;

    fn of(asked: usize, count: usize) -> Vec<Band> {
        let placed = placed(vec![diamond(cubes(asked), ways(count))]);
        bands(&placed).to_vec()
    }

    #[test]
    fn a_diamond_has_one_for_each_way_and_never_more_than_eight() {
        let mut expected = vec!["1", "2", "3", "4", "5", "6", "7", "8"];
        assert_eq!(kinds(&of(0, 1)), ["1"]);
        assert_eq!(kinds(&of(0, 8)), expected);
        expected[7] = "2 more";
        assert_eq!(kinds(&of(0, 9)), expected);
        expected[7] = "5 more";
        assert_eq!(kinds(&of(0, 12)), expected);
    }

    #[test]
    fn the_steps_of_its_condition_have_one_of_them_before_the_others() {
        let mut expected = vec!["asked", "1", "2", "3", "4", "5", "6", "7"];
        assert_eq!(kinds(&of(2, 1)), ["asked", "1"]);
        assert_eq!(kinds(&of(1, 7)), expected);
        expected[7] = "2 more";
        assert_eq!(kinds(&of(1, 8)), expected);
        assert_eq!(of(2, 1)[0].steps.len(), 2);
    }

    #[test]
    fn they_are_equally_deep_from_the_back_to_the_front() {
        let nine = of(0, 9);
        for (band, y) in nine
            .iter()
            .zip([0.0, 7.5, 15.0, 22.5, 30.0, 37.5, 45.0, 52.5])
        {
            assert_on(band.rectangle, [0.0, y, 100.0, 7.5]);
            assert_on(band.answer, [0.0, y, 12.0, 7.5]);
        }
        let counts: Vec<_> = nine.iter().map(|band| band.steps.len()).collect();
        assert_eq!(counts, [1, 1, 1, 1, 1, 1, 1, 0]);
        assert_near([nine[6].steps[0].place.y], [46.125]);
    }

    #[test]
    fn a_way_says_whether_it_now_leaves() {
        let base = vec![diamond(vec![], ways(2))];
        let mut head = ways(2);
        head[1] = leaving(head[1].clone());
        let placed = both(base, vec![diamond(vec![], head)]);
        assert_eq!(kinds(bands(&placed)), ["1", "2*"]);
        assert_eq!(placed.steps[0].change, Change::Same);
        assert!(placed.steps[0].changed_inside);
    }

    /// What the last band says of nine ways that became these.
    fn last(base: Vec<Way>, head: Vec<Way>) -> String {
        let placed = both(vec![diamond(vec![], base)], vec![diamond(vec![], head)]);
        kinds(bands(&placed)).pop().unwrap()
    }

    #[test]
    fn the_last_one_says_whether_a_way_that_it_stands_for_changed() {
        assert_eq!(last(ways(9), ways(9)), "2 more");
        for at in 0..9 {
            let more = if at < 7 { "2 more" } else { "2 more*" };
            let mut head = ways(9);
            head[at] = leaving(head[at].clone());
            assert_eq!(last(ways(9), head), more, "{at} leaves");
            let mut head = ways(9);
            head[at].steps = cubes(1);
            assert_eq!(last(ways(9), head), more, "{at} has another step");
        }
        assert_eq!(last(ways(9), ways(10)), "3 more*");
        assert_eq!(last(ways(10), ways(9)), "3 more*");
    }

    #[test]
    fn the_last_one_says_so_too_of_a_step_deep_in_such_a_way() {
        let deep = |name| {
            let mut nine = ways(9);
            let inner = InnerStep {
                inside: vec![cube(name)],
                ..cube("8")
            };
            nine[7].steps = vec![diamond(vec![], vec![way("yes", vec![inner])])];
            nine
        };
        assert_eq!(last(deep("a"), deep("a")), "2 more");
        assert_eq!(last(deep("a"), deep("b")), "2 more*");
    }

    #[test]
    fn in_a_diamond_that_only_one_commit_has_all_of_them_say_so() {
        let ten = vec![diamond(vec![], ways(9))];
        for placed in [both(ten.clone(), vec![]), both(vec![], ten.clone())] {
            let kinds = kinds(bands(&placed));
            assert_eq!(kinds[..2], ["1*", "2*"]);
            assert_eq!(kinds[7], "2 more*");
        }
    }
}

#[test]
fn a_step_without_a_step_in_it_has_no_floor() {
    let empty = |answers: &[&str]| {
        let ways = answers.iter().map(|answer| way(answer, vec![]));
        diamond(vec![], ways.collect())
    };
    let reworded = InnerStep {
        name: text("e"),
        text: text("e"),
        ..empty(&["yes", "no"])
    };
    let has_floor = |base: Vec<InnerStep>, head: Vec<InnerStep>| {
        let [step] = &both(base, head).steps[..] else {
            panic!("one step")
        };
        step.floor.is_some()
    };
    let same = vec![empty(&["yes", "no"])];
    assert!(!has_floor(vec![cube("a")], vec![cube("a")]));
    assert!(!has_floor(same.clone(), same.clone()));
    assert!(!has_floor(same.clone(), vec![reworded]));
    assert!(!has_floor(same.clone(), vec![]));
    assert!(!has_floor(vec![], same));
    // One with a step only in its condition, and one with a step only on its last way.
    let asked = vec![diamond(cubes(1), vec![way("yes", vec![])])];
    assert!(has_floor(asked.clone(), asked));
    let ways = vec![way("yes", vec![]), way("no", cubes(1))];
    let on_no = vec![diamond(vec![], ways)];
    assert!(has_floor(on_no.clone(), on_no));
}

#[test]
fn a_diamond_without_a_step_has_a_floor_if_one_of_its_ways_came_went_or_leaves_in_one_commit() {
    let of = |ways: Vec<Way>| vec![diamond(vec![], ways)];
    let (yes, no) = (way("yes", vec![]), way("no", vec![]));
    let one = of(vec![yes.clone()]);
    let two = of(vec![yes.clone(), no.clone()]);
    let leaves = of(vec![leaving(yes), no]);
    for (base, head, expected) in [
        (one.clone(), two.clone(), ["yes", "no*"]),
        (two.clone(), one, ["yes", "no*"]),
        (two.clone(), leaves.clone(), ["yes*", "no"]),
        (leaves, two, ["yes*", "no"]),
    ] {
        let placed = both(base, head);
        assert_eq!(kinds(bands(&placed)), expected);
    }
}

mod lines_without_a_place {
    use super::*;

    /// A diamond that is step 1 with nine ways, of which way *n* has step *n* + 1, and behind it
    /// step 11. The steps in ways 8 and 9 and the one behind use these.
    fn nine(eighth: &[Source], ninth: &[Source], behind: &[Source]) -> InsideParts {
        let mut nine = ways(9);
        nine[7].steps = vec![using("8", eighth)];
        nine[8].steps = vec![using("9", ninth)];
        let inputs = claims_for_routed().takes;
        InsideParts {
            takes: inputs,
            ..parts(vec![diamond(vec![], nine), using("behind", behind)])
        }
    }

    /// The lines, and what the last band says.
    fn of(base: InsideParts, head: InsideParts) -> (Vec<String>, String) {
        let list = both_of(base, head);
        assert!(!list.something_else);
        let placed = place_inside(&list);
        let last = kinds(bands(&placed)).pop().unwrap();
        (rows(&placed.lines), last)
    }

    #[test]
    fn a_line_from_or_to_a_step_without_a_place_leads_from_or_to_the_band_that_stands_for_it() {
        let whole = nine(&[input(1)], &[from_step(2)], &[from_step(8), from_step(9)]);
        let (lines, last) = of(whole.clone(), whole);
        let expected = [
            "= 8 to 11",
            "= more 1 to 11",
            "= i1 to more 1",
            "= 2 to more 1",
        ];
        assert_eq!(lines, expected);
        assert_eq!(last, "2 more");
    }

    #[test]
    fn lines_that_became_one_are_in_both_commits_if_they_were_in_different_ones() {
        let from = |step| nine(&[], &[], &[from_step(step)]);
        let both = nine(&[], &[], &[from_step(9), from_step(10)]);
        let one = |sign: &str| vec![format!("{sign} more 1 to 11")];
        assert_eq!(of(both.clone(), both.clone()).0, one("="));
        assert_eq!(of(nine(&[], &[], &[]), both.clone()).0, one("+"));
        assert_eq!(of(both.clone(), nine(&[], &[], &[])).0, one("-"));
        assert_eq!(of(from(9), from(10)).0, one("="));
        assert_eq!(of(from(9), both).0, one("="));
    }

    #[test]
    fn the_band_says_that_something_changed_if_only_a_line_of_a_step_in_there_did() {
        let changed = |base, head| of(base, head).1 == "2 more*";
        let none = || nine(&[], &[], &[]);
        // Within the band, so there is no line to see.
        let within = nine(&[], &[from_step(9)], &[]);
        assert_eq!(of(none(), within.clone()).0, [""; 0]);
        assert!(changed(none(), within.clone()) && changed(within, none()));
        // Two that became one, which is in both.
        let (one, other) = (
            nine(&[], &[], &[from_step(9)]),
            nine(&[], &[], &[from_step(10)]),
        );
        assert!(changed(one, other));
        assert!(changed(none(), nine(&[input(1)], &[], &[])));
        assert!(!changed(
            none(),
            nine(&[], &[], &[input(1), from_step(1), from_step(8)])
        ));
    }

    #[test]
    fn the_outermost_band_stands_for_all_that_is_in_it() {
        // Way 9 of step 1 has a diamond, step 10, with nine ways of its own, steps 11 to 19.
        let mut outer = ways(9);
        let mut inner = ways(9);
        inner[8].steps = vec![using("9", &[from_step(18)])];
        outer[8].steps = vec![diamond(cubes(0), inner)];
        let behind = using("behind", &[from_step(10), from_step(11), from_step(19)]);
        let whole = parts(vec![diamond(vec![], outer), behind]);
        let (lines, last) = of(whole.clone(), whole);
        assert_eq!(lines, ["= more 1 to 20"]);
        assert_eq!(last, "2 more");
    }

    #[test]
    fn a_band_deeper_in_stands_for_its_own() {
        // Way 1 of step 1 has a diamond, step 2, with nine ways of its own, steps 3 to 11.
        let outer = way("yes", vec![diamond(cubes(0), ways(9))]);
        let behind = using("behind", &[from_step(3), from_step(11)]);
        let whole = parts(vec![diamond(vec![], vec![outer]), behind]);
        let placed = place_inside(&both_of(whole.clone(), whole));
        assert_eq!(rows(&placed.lines), ["= 3 to 12", "= more 2 to 12"]);

        // The same in the condition of step 1.
        let outer = diamond(vec![diamond(vec![], ways(9))], vec![way("yes", vec![])]);
        let behind = using("behind", &[from_step(3), from_step(11)]);
        let whole = parts(vec![outer, behind]);
        let placed = place_inside(&both_of(whole.clone(), whole));
        assert_eq!(rows(&placed.lines), ["= 3 to 12", "= more 2 to 12"]);
    }

    #[test]
    fn a_step_in_the_closure_of_one_without_a_place_has_none_either() {
        let mut nine = ways(9);
        nine[8].steps[0].inside = cubes(1);
        let whole = parts(vec![
            diamond(vec![], nine),
            using("behind", &[from_step(11)]),
        ]);
        assert_eq!(of(whole.clone(), whole).0, ["= more 1 to 12"]);
    }

    #[test]
    fn only_the_band_that_a_changed_line_leads_to_says_so() {
        // Steps 1 and 11 have nine ways each, and step 10 is on the last way of step 1.
        let two = |uses: &[Source]| {
            let nine = || diamond(vec![], ways(9));
            parts(vec![nine(), nine(), using("behind", uses)])
        };
        let placed = place_inside(&both_of(two(&[]), two(&[from_step(10)])));
        let last = placed.steps[..2].iter().map(|step| match &step.floor {
            Some(StepFloor::Bands(bands)) => kinds(bands).pop().unwrap(),
            other => panic!("{other:?} is no floor of a diamond"),
        });
        assert_eq!(last.collect::<Vec<_>>(), ["2 more*", "2 more"]);
    }
}

/// The lines on the Function's own floor.
fn on_its_floor(placed: &PlacedInside) -> Vec<Line> {
    placed.lines_by_floor().remove(&None).unwrap_or_default()
}

/// What each floor says of a change that is further in or in what is used.
mod signs_on_the_floor {
    use super::*;

    /// The steps with a sign for a change within them, and those with one for what they use.
    fn of(base: InsideParts, head: InsideParts) -> (Vec<u32>, Vec<u32>) {
        let list = both_of(base, head);
        let placed = place_inside(&list);
        let numbers = |steps: BTreeSet<ListedStep>| steps.iter().map(|it| it.get()).collect();
        (
            numbers(placed.changed_within(&list)),
            numbers(placed.changed_in_use(&list)),
        )
    }

    /// These steps, with three things going in.
    fn taking(steps: Vec<InnerStep>) -> InsideParts {
        InsideParts {
            takes: claims_for_routed().takes,
            ..parts(steps)
        }
    }

    /// The same whichever of the two is the base.
    fn both_ways(one: &InsideParts, other: &InsideParts) -> (Vec<u32>, Vec<u32>) {
        let signs = of(one.clone(), other.clone());
        assert_eq!(of(other.clone(), one.clone()), signs);
        signs
    }

    fn holding(inside: Vec<InnerStep>) -> InnerStep {
        InnerStep {
            inside,
            ..step(1, Symbol::Hexagon(Each::Loop), "for", 1)
        }
    }

    #[test]
    fn what_uses_something_else_has_one_and_what_gives_it_has_none() {
        let from = |uses: &[Source]| taking(vec![cube("a"), cube("b"), using("c", uses)]);
        let none = from(&[]);
        for other in [
            from(&[from_step(1)]),
            from(&[from_step(2)]),
            from(&[input(1)]),
        ] {
            assert_eq!(both_ways(&none, &other), (vec![], vec![3]));
        }
        let (one, other) = (from(&[from_step(1)]), from(&[from_step(2)]));
        assert_eq!(both_ways(&one, &other), (vec![], vec![3]));
        assert_eq!(both_ways(&one, &one), (vec![], vec![]));
    }

    #[test]
    fn a_step_that_changed_itself_has_none_for_what_it_uses() {
        let base = taking(vec![cube("a"), cube("b")]);
        let mut changed = using("b", &[from_step(1)]);
        changed.text = text("other");
        assert_eq!(
            both_ways(&base, &taking(vec![cube("a"), changed])),
            (vec![], vec![])
        );
        // One that is new needs none, and nobody has another giver.
        let new = taking(vec![cube("a"), cube("b"), using("c", &[from_step(1)])]);
        assert_eq!(both_ways(&base, &new), (vec![], vec![]));
    }

    #[test]
    fn what_changed_within_a_step_is_seen_on_all_that_hold_it() {
        let deep = |inner: Vec<InnerStep>| {
            let way = way("yes", vec![holding(inner)]);
            taking(vec![cube("a"), diamond(vec![], vec![way])])
        };
        let none = deep(vec![cube("b")]);
        assert_eq!(both_ways(&none, &none), (vec![], vec![]));
        assert_eq!(both_ways(&none, &deep(cubes(0))), (vec![2, 3], vec![]));
        assert_eq!(
            both_ways(&none, &deep(vec![cube("c")])),
            (vec![2, 3], vec![])
        );
        // Only what that step uses, from outside, from the way beside it or from what it is in.
        for giver in [input(2), from_step(1), from_step(3)] {
            let other = deep(vec![using("b", &[giver])]);
            assert_eq!(both_ways(&none, &other), (vec![2, 3], vec![4]));
        }
    }

    #[test]
    fn a_step_can_have_both_or_an_inner_one_beside_its_own_change() {
        let base = taking(vec![cube("a"), holding(vec![cube("b")])]);
        let mut head = holding(vec![cube("c")]);
        head.uses = [from_step(1)].into();
        let both = taking(vec![cube("a"), head.clone()]);
        assert_eq!(both_ways(&base, &both), (vec![2], vec![2]));
        head.text = text("other");
        let changed = taking(vec![cube("a"), head]);
        assert_eq!(both_ways(&base, &changed), (vec![2], vec![]));
    }

    #[test]
    fn a_way_that_came_or_leaves_now_is_seen_on_its_diamond() {
        let of = |ways| taking(vec![diamond(vec![], ways)]);
        let base = of(vec![way("a", vec![]), way("b", vec![])]);
        for ways in [
            vec![way("a", vec![])],
            vec![way("a", vec![]), leaving(way("b", vec![]))],
        ] {
            assert_eq!(both_ways(&base, &of(ways)), (vec![1], vec![]));
        }
    }

    /// So also the one that gives, if its step has no place (D-161).
    #[test]
    fn a_diamond_whose_last_band_says_so_has_one() {
        let of = |ninth: &[Source], behind: &[Source]| {
            let mut nine = ways(9);
            nine[8].steps = vec![using("9", ninth)];
            let outer = holding(vec![diamond(vec![], nine)]);
            taking(vec![outer, using("behind", behind)])
        };
        let none = of(&[], &[]);
        // Way 9 has step 11, and way 7 step 9.
        assert_eq!(
            both_ways(&none, &of(&[from_step(3)], &[])),
            (vec![1, 2], vec![])
        );
        assert_eq!(
            both_ways(&none, &of(&[], &[from_step(11)])),
            (vec![1, 2], vec![12])
        );
        assert_eq!(
            both_ways(&none, &of(&[], &[from_step(9)])),
            (vec![], vec![12])
        );

        // And within a way of another one, where the numbers are the same.
        let of = |behind: &[Source]| {
            let inner = diamond(vec![], ways(9));
            let outer = diamond(vec![], vec![way("yes", vec![inner])]);
            taking(vec![outer, using("behind", behind)])
        };
        let none = of(&[]);
        assert_eq!(
            both_ways(&none, &of(&[from_step(11)])),
            (vec![1, 2], vec![12])
        );
        assert_eq!(both_ways(&none, &of(&[from_step(9)])), (vec![], vec![12]));
    }

    #[test]
    fn the_lines_on_the_floor_lead_between_what_holds_their_ends() {
        let nine = diamond(vec![cube("asked")], ways(9));
        let users = [input(3), from_step(2), from_step(11), from_step(12)];
        let user = holding(vec![using("a", &users), using("b", &[from_step(12)])]);
        let whole = taking(vec![nine, user]);
        let placed = place_inside(&both_of(whole.clone(), whole.clone()));
        assert_eq!(rows(&on_its_floor(&placed)), ["= i3 to 12", "= 1 to 12"]);

        // One line in each Commit between the same two, but from different steps in there.
        let from = |giver| taking(vec![holding(cubes(2)), using("c", &[from_step(giver)])]);
        let lines = |base, head| rows(&on_its_floor(&place_inside(&both_of(base, head))));
        assert_eq!(lines(from(2), from(3)), ["= 1 to 4"]);
        assert_eq!(lines(from(2), from(2)), ["= 1 to 4"]);
        let without = taking(vec![holding(cubes(2)), cube("c")]);
        assert_eq!(lines(from(2), without.clone()), ["- 1 to 4"]);
        assert_eq!(lines(without, from(2)), ["+ 1 to 4"]);
    }

    /// Way 9 has a step with two in it, and begins to use the step in way 1.
    #[test]
    fn each_floor_has_the_lines_between_what_stands_on_it() {
        let of = |ninth: &[Source]| {
            let mut nine = ways(9);
            nine[0].steps = vec![
                cube("first"),
                holding(vec![cube("a"), using("b", &[from_step(6)])]),
            ];
            nine[1].steps = vec![using("second", &[from_step(3), from_step(5), input(1)])];
            nine[8].steps = vec![using("ninth", ninth)];
            taking(vec![cube("before"), diamond(vec![cube("asked")], nine)])
        };
        let list = both_of(of(&[]), of(&[from_step(4)]));
        let placed = place_inside(&list);
        let lines = placed.lines_by_floor();
        let lines: Vec<_> = lines
            .iter()
            .map(|(floor, lines)| (floor.map(ListedStep::get), rows(lines)))
            .collect();
        let expected = [
            (None, vec!["= i1 to 2"]),
            // The step that is asked is 3, those of way 1 are 4 and 5, with 6 and 7 inside it, and
            // that of way 2 is 8.
            (Some(2), vec!["= 3 to 8", "= 5 to 8", "+ 4 to more 2"]),
            (Some(5), vec!["= 6 to 7"]),
        ];
        let expected = expected.map(|(floor, rows)| {
            (
                floor,
                rows.into_iter().map(str::to_owned).collect::<Vec<_>>(),
            )
        });
        assert_eq!(lines, expected);
    }

    #[test]
    fn claims_for_routed_has_the_lines_of_its_five_steps() {
        let list = both_of(claims_for_routed(), claims_after_565());
        let placed = place_inside(&list);
        let expected = [
            "= i1 to 1",
            "= i2 to 1",
            "- i1 to 3",
            "- i2 to 3",
            "= i3 to 5",
            "+ i2 to 6",
            "= i1 to 7",
            "= i2 to 7",
            "= i3 to 7",
            "- 3 to 7",
            "= 5 to 7",
            "+ 6 to 7",
        ];
        assert_eq!(rows(&on_its_floor(&placed)), expected);
        assert_eq!(
            of(claims_for_routed(), claims_after_565()),
            (vec![], vec![])
        );
    }
}

/// Where more goes in than could ever be seen on one floor (D-174).
mod too_many_inputs {
    use super::*;
    use core_rules::inside::Input;

    /// So many of them. The one of this number has this Type, or isn't there.
    fn taking(count: usize, other: Option<(usize, Option<&str>)>) -> InsideParts {
        let inputs = (1..=count).filter_map(|number| {
            let written = match other {
                Some((at, written)) if at == number => written?,
                _ => "T",
            };
            Some(Input {
                name: text(&format!("a{number}")),
                written_type: Some(text(written)),
            })
        });
        InsideParts {
            takes: inputs.collect(),
            ..parts(vec![cube("f")])
        }
    }

    #[test]
    fn the_first_500_share_the_side_of_the_floor() {
        for (count, placed) in [(499, 499), (500, 500), (501, 500), (65_600, 500)] {
            let whole = taking(count, None);
            let sheets = place_inside(&both_of(whole.clone(), whole)).takes;
            assert_eq!(sheets.len(), placed);
            let share = 60.0 / placed as f64;
            let depth = 0.52 * share;
            let last = 60.0 - share / 2.0 - depth / 2.0;
            assert_at(sheets[placed - 1].place, [0.0, last, 12.0, depth, 2.0]);
        }
    }

    /// Its place, in the list of both Commits, is the 501st.
    #[test]
    fn a_change_in_one_without_a_place_is_told() {
        let says = |base, head| {
            let list = both_of(base, head);
            let placed = place_inside(&list);
            let shown = placed.takes.iter().any(|it| it.change != Change::Same);
            (shown, placed.hides_a_changed_input(&list))
        };
        for written in [Some("U"), None] {
            for (number, expected) in [(501, (false, true)), (500, (true, false))] {
                let (one, other) = (taking(501, None), taking(501, Some((number, written))));
                assert_eq!(
                    says(one.clone(), other.clone()),
                    expected,
                    "{number} {written:?}"
                );
                assert_eq!(says(other, one), expected, "{number} {written:?}");
            }
        }
        assert_eq!(says(taking(600, None), taking(600, None)), (false, false));
    }

    #[test]
    fn a_line_from_one_without_a_place_is_seen_on_the_step_that_uses_it() {
        let using = |number| InsideParts {
            takes: taking(501, None).takes,
            ..parts(vec![using("f", &[input(number)])])
        };
        let list = both_of(using(500), using(501));
        let placed = place_inside(&list);
        assert_eq!(rows(&placed.lines), ["- i500 to 1"]);
        assert_eq!(rows(&on_its_floor(&placed)), ["- i500 to 1"]);
        let list = both_of(taking(501, None), using(501));
        let placed = place_inside(&list);
        assert_eq!(
            (placed.lines.len(), placed.changed_in_use(&list).len()),
            (0, 1)
        );
    }

    /// Each leads to the step on the Function's own floor, and two of one input there are one.
    #[test]
    fn the_lines_from_those_without_a_place_are_known_apart() {
        let from = |outer: &[u32], inner: &[&[u32]]| {
            let using = |name, uses: &[u32]| {
                let uses: Vec<_> = uses.iter().map(|number| input(*number)).collect();
                super::using(name, &uses)
            };
            let holding = InnerStep {
                inside: inner.iter().map(|uses| using("g", uses)).collect(),
                ..step(1, Symbol::Hexagon(Each::Loop), "for", 1)
            };
            InsideParts {
                takes: taking(503, None).takes,
                ..parts(vec![using("f", outer), holding])
            }
        };
        let hidden = |base, head| {
            let list = both_of(base, head);
            rows(&place_inside(&list).lines_from_hidden_inputs(&list))
        };
        let one = from(&[1, 500, 501, 503], &[&[501, 502]]);
        assert_eq!(
            hidden(one.clone(), one.clone()),
            ["= i501 to 1", "= i503 to 1", "= i501 to 2", "= i502 to 2"]
        );
        let other = from(&[1, 500, 501], &[&[501, 502, 503]]);
        assert_eq!(
            hidden(one, other),
            [
                "= i501 to 1",
                "- i503 to 1",
                "= i501 to 2",
                "= i502 to 2",
                "+ i503 to 2"
            ]
        );
        assert_eq!(
            hidden(from(&[1, 500], &[&[]]), from(&[2], &[&[3]])),
            [""; 0]
        );

        // Two steps inside one that use the same input, together and one in each Commit.
        let twice = |first: &[u32], second: &[u32]| from(&[], &[first, second]);
        let both = twice(&[501], &[501]);
        assert_eq!(hidden(both.clone(), both), ["= i501 to 2"]);
        let moved = hidden(twice(&[501], &[]), twice(&[], &[501]));
        assert_eq!(moved, ["= i501 to 2"]);
    }
}

mod ids {
    use super::*;

    /// Step 2 has one step in its condition, step 3, and nine ways with steps 4 to 12.
    fn list() -> ComparedInside {
        let whole = parts(vec![cube("first"), diamond(cubes(1), ways(9))]);
        both_of(whole.clone(), whole)
    }

    #[test]
    fn an_id_counts_from_the_condition_through_the_ways() {
        let placed = place_inside(&list());
        let Some(StepFloor::Bands(bands)) = &placed.steps[1].floor else {
            panic!("a diamond")
        };
        let ids = bands.iter().flat_map(|band| &band.steps);
        let ids: Vec<_> = ids.map(|step| step.id.to_string()).collect();
        assert_eq!(ids, ["2.1", "2.2", "2.3", "2.4", "2.5", "2.6", "2.7"]);
    }

    #[test]
    fn an_id_leads_to_its_step_in_the_list_and_to_its_place_if_it_has_one() {
        let list = list();
        let placed = place_inside(&list);
        let found = |numbers: &[u32]| {
            let id = path(numbers);
            let listed = list.step_at(&id).map(|step| step.number.get());
            let placed = placed.step_at(&id).map(|step| step.number.get());
            (listed, placed)
        };
        assert_eq!(found(&[1]), (Some(1), Some(1)));
        assert_eq!(found(&[2]), (Some(2), Some(2)));
        assert_eq!(found(&[2, 1]), (Some(3), Some(3)));
        assert_eq!(found(&[2, 7]), (Some(9), Some(9)));
        assert_eq!(found(&[2, 8]), (Some(10), None));
        assert_eq!(found(&[2, 10]), (Some(12), None));
        for nowhere in [&[3][..], &[2, 11], &[1, 1], &[2, 1, 1], &[u32::MAX]] {
            assert_eq!(found(nowhere), (None, None), "{nowhere:?}");
        }
    }

    #[test]
    fn an_id_is_the_way_to_a_place_that_a_view_can_name() {
        let placed = place_inside(&list());
        let Some(StepFloor::Bands(bands)) = &placed.steps[1].floor else {
            panic!("a diamond")
        };
        let file = RepoPath::new("src/calls.rs").unwrap();
        let function = BlockId::function(&file, &QualifiedName::new("claims").unwrap());
        let id = bands[1].steps[0].id.clone();
        let place = MapPlace::step(function, id.clone()).unwrap();
        assert_eq!(place.to_string(), "step:2.2:function:src/calls.rs//claims");
        let read = MapPlace::parse(&place.to_string()).unwrap();
        assert_eq!(read.inner(), Some(&id));
    }
}

/// How many steps all of these are.
fn count(steps: &[InnerStep]) -> u32 {
    let within = |step: &InnerStep| {
        let ways = step.ways.iter().map(|way| count(&way.steps));
        1 + count(&step.inside) + ways.sum::<u32>()
    };
    steps.iter().map(within).sum()
}

/// Makes all steps use the same ones when so many stand before them, and no more inputs than
/// there are. Their calls would be in two places, and nothing here looks at them.
fn moved(steps: &mut [InnerStep], by: u32, inputs: usize) {
    for step in steps {
        let uses = step.uses.iter().filter_map(|source| match source {
            Source::Input(input) => {
                (input.get() as usize <= inputs).then_some(Source::Input(*input))
            }
            Source::Step(step) => Some(from_step(step.get() + by)),
        });
        step.uses = uses.collect();
        step.only_in_closures = [].into();
        step.calls = vec![];
        step.called = None;
        moved(&mut step.inside, by, inputs);
        for way in &mut step.ways {
            moved(&mut way.steps, by, inputs);
        }
    }
}

/// Generated insides joined to one, with their steps on one long level, or each on a way of one
/// diamond, with or without one of them in its condition. One more step uses the last of them.
fn any_joined() -> impl Strategy<Value = InsideParts> {
    let insides = vec(any_inside(), 1..12);
    (insides, 0..3_usize, any_leaves()).prop_map(|(insides, form, leaves)| {
        let first = insides[0].clone();
        // The diamond itself is number 1.
        let mut before = u32::from(form > 0);
        let mut levels = vec![];
        for mut inside in insides {
            let steps = count(&inside.steps);
            if before + steps > 1_900 {
                break;
            }
            moved(&mut inside.steps, before, first.takes.len());
            before += steps;
            levels.push(inside.steps);
        }
        let mut steps = match form {
            0 => levels.concat(),
            _ => {
                let asked = if form == 2 { levels.remove(0) } else { vec![] };
                let mut ways: Vec<_> = levels
                    .into_iter()
                    .map(|steps| way("Some(x)", steps))
                    .collect();
                ways.push(Way {
                    leaves,
                    ..way("last", vec![])
                });
                vec![diamond(asked, ways)]
            }
        };
        let uses: Vec<_> = (1..=before).rev().step_by(3).map(from_step).collect();
        steps.push(using("behind", &uses));
        InsideParts {
            takes: first.takes,
            gives: first.gives,
            ..parts(steps)
        }
    })
}

/// The left, back, right and front edge of something.
type Edges = [f64; 4];

fn edges(place: Place) -> Edges {
    let Place {
        x, y, width, depth, ..
    } = place;
    [x, y, x + width, y + depth]
}

fn edges_of(rectangle: Rectangle) -> Edges {
    let Rectangle { x, y, width, depth } = rectangle;
    [x, y, x + width, y + depth]
}

const FLOOR: Edges = [0.0, 0.0, 100.0, 60.0];
/// Less than anything here is wide, and more than what is lost in counting.
const NOTHING: f64 = 1e-9;

fn refuse_overlaps(things: &[Edges], on: Edges) {
    for (at, one) in things.iter().enumerate() {
        let [left, back, right, front] = *one;
        assert!(right > left && front > back, "{one:?} is nothing");
        let fits = left > on[0] - NOTHING
            && back > on[1] - NOTHING
            && right < on[2] + NOTHING
            && front < on[3] + NOTHING;
        assert!(fits, "{one:?} reaches past {on:?}");
        for other in &things[..at] {
            let apart = right < other[0] + NOTHING
                || other[2] < left + NOTHING
                || front < other[1] + NOTHING
                || other[3] < back + NOTHING;
            assert!(apart, "{one:?} is on {other:?}");
        }
    }
}

/// Goes through all floors, and gives all steps that have a place.
fn check_floors<'a>(steps: &'a [PlacedStep], placed: &mut Vec<&'a PlacedStep>) {
    for step in steps {
        placed.push(step);
        match &step.floor {
            None => {}
            Some(StepFloor::Steps(steps)) => {
                let things: Vec<_> = steps.iter().map(|step| edges(step.place)).collect();
                refuse_overlaps(&things, FLOOR);
                check_floors(steps, placed);
            }
            Some(StepFloor::Bands(bands)) => {
                assert!(bands.len() <= 8);
                let all: Vec<_> = bands.iter().map(|band| edges_of(band.rectangle)).collect();
                refuse_overlaps(&all, FLOOR);
                for band in bands {
                    let steps = band.steps.iter().map(|step| edges(step.place));
                    let things: Vec<_> = steps.chain([edges_of(band.answer)]).collect();
                    refuse_overlaps(&things, edges_of(band.rectangle));
                    check_floors(&band.steps, placed);
                }
            }
        }
    }
}

/// What the text of D-122 and D-161 says of the steps of a list, worked out the slow way.
#[derive(Default)]
struct Expected<'a> {
    /// Each step with its path, and the diamond whose last band stands for it, if one does.
    steps: Vec<(Vec<u32>, &'a ComparedStep, Option<ListedStep>)>,
    /// How many ways the last band of a diamond stands for, and whether one of them or a step in
    /// one changed.
    more: BTreeMap<ListedStep, (usize, bool)>,
}

impl<'a> Expected<'a> {
    fn add(&mut self, step: &'a ComparedStep, path: Vec<u32>, hidden: Option<ListedStep>) {
        if let Some(diamond) = hidden
            && step.step.change() != Change::Same
        {
            self.more.get_mut(&diamond).unwrap().1 = true;
        }
        self.steps.push((path.clone(), step, hidden));
        let mut numbers = 1..;
        let mut path = || {
            let mut path = path.clone();
            path.extend(numbers.next());
            path
        };
        for inner in &step.inside {
            self.add(inner, path(), hidden);
        }
        let asked = usize::from(!step.inside.is_empty());
        let shown = match asked + step.ways.len() {
            9.. => 7 - asked,
            _ => 8,
        };
        for (at, way) in step.ways.iter().enumerate() {
            let here = hidden.or((at >= shown).then_some(step.number));
            if let Some(diamond) = here {
                let entry = self.more.entry(diamond).or_default();
                entry.0 += usize::from(diamond == step.number);
                entry.1 |= way.leaves.change() != Change::Same;
            }
            for inner in &way.steps {
                self.add(inner, path(), here);
            }
        }
    }
}

fn check(list: &ComparedInside) {
    let placed = place_inside(list);
    let mut expected = Expected::default();
    for (number, step) in (1..).zip(&list.steps) {
        expected.add(step, vec![number], None);
    }
    let hidden: BTreeMap<_, _> = expected
        .steps
        .iter()
        .filter_map(|(_, step, hidden)| Some((step.number, (*hidden)?)))
        .collect();

    // Nothing overlaps or reaches past its floor.
    let sheets = placed.takes.iter().chain(&placed.gives);
    let sheets = sheets.map(|sheet| sheet.place);
    let steps = placed.steps.iter().map(|step| step.place);
    refuse_overlaps(&sheets.chain(steps).map(edges).collect::<Vec<_>>(), FLOOR);
    let mut with_place = vec![];
    check_floors(&placed.steps, &mut with_place);

    // Every step is there once, or in a way without a band, and its id leads to it.
    let numbers: Vec<_> = with_place.iter().map(|step| step.number).collect();
    let in_order = expected.steps.iter().filter(|step| step.2.is_none());
    let in_order: Vec<_> = in_order.map(|step| step.1.number).collect();
    assert_eq!(numbers, in_order);
    for (numbers, step, hidden) in &expected.steps {
        let id = path(numbers);
        assert_eq!(list.step_at(&id), Some(*step));
        let Some(placed) = placed.step_at(&id) else {
            assert!(hidden.is_some());
            continue;
        };
        assert_eq!((hidden, &placed.id), (&None, &id));
        assert_eq!((placed.number, placed.symbol), (step.number, step.symbol));
        assert_eq!(placed.change, step.step.change());
        assert_eq!(placed.changed_inside, step.changed_inside);
    }

    // Every line is there, from and to something with a place, or within a band.
    let end = |step| match hidden.get(&step) {
        Some(diamond) => End::More(*diamond),
        None => End::Step(step),
    };
    let mut lines: BTreeMap<_, Vec<_>> = BTreeMap::new();
    for used in &list.uses {
        let from = match used.giver {
            Giver::Input(input) => End::Input(input),
            Giver::Step(step) => end(step),
        };
        let to = end(used.user);
        if used.presence != Presence::InBoth {
            for end in [from, to] {
                if let End::More(diamond) = end {
                    expected.more.get_mut(&diamond).unwrap().1 = true;
                }
            }
        }
        if from != to {
            lines.entry((to, from)).or_default().push(used.presence);
        }
    }
    let lines = lines.into_iter().map(|((to, from), presences)| {
        let all_in = |one| presences.iter().all(|presence| *presence == one);
        let presence = match (all_in(Presence::OnlyBase), all_in(Presence::OnlyHead)) {
            (true, _) => Presence::OnlyBase,
            (_, true) => Presence::OnlyHead,
            _ => Presence::InBoth,
        };
        Line { from, to, presence }
    });
    assert_eq!(placed.lines, lines.collect::<Vec<_>>());

    // The last band of a diamond says how many ways it stands for, and what became of them.
    let mut more = BTreeMap::new();
    for step in with_place {
        if let Some(StepFloor::Bands(bands)) = &step.floor
            && let BandKind::More { ways, changed } = bands[bands.len() - 1].kind
        {
            more.insert(step.number, (ways.get() as usize, changed));
        }
    }
    assert_eq!(more, expected.more);
    check_signs(list, &placed, &hidden);
}

/// The table of D-174, read slowly for each step with a place and each floor.
fn check_signs(
    list: &ComparedInside,
    placed: &PlacedInside,
    hidden: &BTreeMap<ListedStep, ListedStep>,
) {
    fn all_in<'a>(step: &'a ComparedStep, all: &mut Vec<&'a ComparedStep>) {
        for inner in inside(step) {
            all.push(inner);
            all_in(inner, all);
        }
    }
    let changed = list.uses.iter();
    let changed: Vec<_> = changed
        .filter(|it| it.presence != Presence::InBoth)
        .collect();
    let (mut within, mut in_use) = (BTreeSet::new(), BTreeSet::new());
    let mut lines = BTreeMap::new();
    let own: Vec<_> = list.steps.iter().collect();
    add_lines(list, hidden, None, &own, &mut lines);
    let mut all = own.clone();
    own.iter().for_each(|step| all_in(step, &mut all));
    for step in all {
        if hidden.contains_key(&step.number) {
            continue;
        }
        add_lines(list, hidden, Some(step.number), &inside(step), &mut lines);
        let mut inner = vec![];
        all_in(step, &mut inner);
        let numbers: BTreeSet<_> = inner.iter().map(|it| it.number).collect();
        let change = step.step.change();
        if matches!(change, Change::OnlyBase | Change::OnlyHead) {
            continue;
        }
        let steps = inner.iter().any(|it| it.step.change() != Change::Same);
        let ways = inner.iter().copied().chain([step]).flat_map(|it| &it.ways);
        let ways = ways
            .into_iter()
            .any(|way| way.leaves.change() != Change::Same);
        let uses = changed.iter().any(|it| numbers.contains(&it.user));
        let gives = changed.iter().any(|it| match it.giver {
            Giver::Step(step) => numbers.contains(&step) && hidden.contains_key(&step),
            Giver::Input(_) => false,
        });
        if steps || ways || uses || gives {
            within.insert(step.number);
        }
        if change == Change::Same && changed.iter().any(|it| it.user == step.number) {
            in_use.insert(step.number);
        }
    }
    assert_eq!(placed.changed_within(list), within);
    assert_eq!(placed.changed_in_use(list), in_use);
    assert_eq!(placed.lines_by_floor(), lines);
}

fn inside(step: &ComparedStep) -> Vec<&ComparedStep> {
    let of_ways = step.ways.iter().flat_map(|way| &way.steps);
    step.inside.iter().chain(of_ways).collect()
}

/// Reads the lines on the floor in this step, or on the Function's own, on which these steps are.
fn add_lines(
    list: &ComparedInside,
    hidden: &BTreeMap<ListedStep, ListedStep>,
    floor: Option<ListedStep>,
    on_it: &[&ComparedStep],
    all: &mut BTreeMap<Option<ListedStep>, Vec<Line>>,
) {
    fn hold(step: &ComparedStep, end: End, held: &mut BTreeMap<ListedStep, End>) {
        held.insert(step.number, end);
        for inner in inside(step) {
            hold(inner, end, held);
        }
    }
    let mut held = BTreeMap::new();
    for step in on_it {
        let end = match hidden.get(&step.number) {
            Some(diamond) => End::More(*diamond),
            None => End::Step(step.number),
        };
        hold(step, end, &mut held);
    }
    let mut lines: BTreeMap<_, BTreeSet<_>> = BTreeMap::new();
    for used in &list.uses {
        let from = match used.giver {
            Giver::Input(input) => floor.is_none().then_some(End::Input(input)),
            Giver::Step(step) => held.get(&step).copied(),
        };
        let (Some(from), Some(to)) = (from, held.get(&used.user).copied()) else {
            continue;
        };
        if from != to {
            let presence = match used.presence {
                Presence::InBoth => vec![0, 1],
                Presence::OnlyBase => vec![0],
                Presence::OnlyHead => vec![1],
            };
            lines.entry((to, from)).or_default().extend(presence);
        }
    }
    let lines = lines.into_iter().map(|((to, from), commits)| Line {
        from,
        to,
        presence: match (commits.contains(&0), commits.contains(&1)) {
            (true, true) => Presence::InBoth,
            (true, false) => Presence::OnlyBase,
            _ => Presence::OnlyHead,
        },
    });
    let lines: Vec<_> = lines.collect();
    if !lines.is_empty() {
        all.insert(floor, lines);
    }
}

proptest! {
    #[test]
    fn nothing_overlaps_and_everything_is_there_once_or_behind_a_band_that_says_so(
        base in any_joined(),
        head in any_joined(),
    ) {
        check(&compare(Sides::Base(made(base.clone()))));
        check(&both_of(base.clone(), base.clone()));
        check(&both_of(base, head));
    }

    /// Only what is used differs, so that no step or way does.
    #[test]
    fn a_function_in_which_only_lines_differ_says_so_wherever_they_lead(
        base in any_joined(),
        drop in vec(any::<bool>(), 1..9),
    ) {
        let mut head = base.clone();
        let mut drops = drop.into_iter().cycle();
        let mut waiting: Vec<&mut InnerStep> = head.steps.iter_mut().collect();
        while let Some(step) = waiting.pop() {
            step.uses.retain(|_| drops.next().unwrap());
            step.only_in_closures.retain(|source| step.uses.contains(source));
            waiting.extend(&mut step.inside);
            waiting.extend(step.ways.iter_mut().flat_map(|way| &mut way.steps));
        }
        check(&both_of(base, head));
    }
}
