//! Where a step hands work to other code, and in which the call can end (D-184, D-186, D-203).

use core_rules::inside::{
    Called, CanEnd, ComparedStep, Each, InnerStep, InsideParts, Leaves, Symbol, Way,
};
use service::api::inside::OpenedFunction;
use service::world::Place;

use super::in_and_out::claims;
use super::inside::{
    HEXAGON, SYMBOLS, corners, corners_from, from, line_around, made, near, of_kind, outline_of,
    same, solid_at, whole, with,
};
use super::insides::{step, text};
use super::steps::{at, focused, in_step, path, words_below};
use super::told::items;
use super::tree::{self, PUBLISHING, READ_R2};
use super::*;

pub const CUBE: Color32 = Color32::from_rgb(0x68, 0x80, 0xA0);
pub const ELSEWHERE: Color32 = Color32::from_rgb(0x5B, 0x93, 0xE8);
const FUNNEL: Color32 = Color32::from_rgb(0x54, 0xB8, 0xE2);
const RHOMB_TOP: Color32 = Color32::from_rgb(0xD6, 0x6C, 0xA0);
const PALER: Color32 = Color32::from_rgb(0xA9, 0xBB, 0xD1);
const PINK: Color32 = Color32::from_rgb(0xF0, 0xA6, 0xC8);
pub const SIGN: Color32 = Color32::from_rgb(0xE8, 0xEE, 0xF6);
pub const BAR: Color32 = Color32::from_rgb(0x0E, 0x1A, 0x2B);

/// A row of text on the map: its words with the colour of each, and whether they are in the letters
/// of code.
#[derive(Debug, Clone, PartialEq)]
struct Row {
    parts: Vec<(String, Color32)>,
    is_code: bool,
    size: f32,
    at: Rect,
}

impl Row {
    fn text(&self) -> String {
        self.parts.iter().map(|(text, _)| text.as_str()).collect()
    }
}

fn rows(shapes: &[Shape]) -> Vec<Row> {
    let rows = shapes.iter().filter_map(|shape| {
        let Shape::Text(it) = shape else {
            return None;
        };
        let job = &it.galley.job;
        let parts = job.sections.iter().map(|part| {
            let text = &job.text[part.byte_range.start.0..part.byte_range.end.0];
            (text.to_owned(), part.format.color)
        });
        let font = &job.sections[0].format.font_id;
        Some(Row {
            parts: parts.collect(),
            is_code: font.family == egui::FontFamily::Monospace,
            size: font.size,
            at: it.galley.rect.translate(it.pos.to_vec2()),
        })
    });
    rows.collect()
}

/// What is said of calls and ends in this picture. The number of a pin isn't in these letters.
fn said(shapes: &[Shape]) -> Vec<Row> {
    let of_words = |row: &Row| !row.is_code && row.text().parse::<u32>().is_err();
    rows(shapes).into_iter().filter(of_words).collect()
}

fn names(shapes: &[Shape]) -> Vec<Row> {
    rows(shapes).into_iter().filter(|row| row.is_code).collect()
}

fn drawn(opened: &OpenedFunction, side: Side) -> Vec<Shape> {
    shapes(&mut with(opened, side), PANE)
}

/// The sign of an end on the top of this step in front of the Function.
fn sign_on(shapes: &[Shape], place: Place) -> Option<CanEnd> {
    let middle = corners(place, &[[0.5, 0.5]], place.height)[0];
    let is_there = |points: &[Pos2]| near(Rect::from_points(points).center(), middle);
    let filled = |colour: Color32| {
        shapes.iter().any(|shape| {
            matches!(shape, Shape::Path(it) if it.fill == colour && is_there(&it.points))
                || matches!(shape, Shape::Mesh(it) if it.vertices.iter().all(|at| at.color == colour)
                    && is_there(&it.vertices.iter().map(|at| at.pos).collect::<Vec<_>>()))
        })
    };
    let is_line = |width: f32, colour: Color32| {
        shapes.iter().any(|shape| {
            matches!(shape, Shape::Path(it) if it.fill == Color32::TRANSPARENT
                && it.points.len() > 8 && it.stroke.width == width
                && it.stroke.color == egui::epaint::ColorMode::Solid(colour)
                && is_there(&it.points))
        })
    };
    let ring = is_line(1.6, SIGN);
    assert_eq!(is_line(4.0, BAR), ring);
    match (filled(SIGN), filled(BAR), ring) {
        (true, true, false) => Some(CanEnd::Here),
        (false, false, true) => Some(CanEnd::Inside),
        (false, false, false) => None,
        odd => panic!("{odd:?}"),
    }
}

/// The steps on the Function's own floor with their places.
fn steps_of(opened: &OpenedFunction) -> Vec<(&ComparedStep, Place)> {
    let OpenedFunction::Whole(inside) = opened else {
        unreachable!()
    };
    let places = inside.placed.steps.iter().map(|it| it.place);
    inside.list.steps.iter().zip(places).collect()
}

fn top_of(shapes: &[Shape], symbol: Symbol, place: Place) -> Option<Color32> {
    solid_at(shapes, &corners(place, &outline_of(symbol), place.height))
}

/// A Function from its written tree, with the answers that the Indexer has for these names.
fn tree_with((takes, rows): (&str, &str), called: impl Fn(&str) -> Option<Called>) -> InsideParts {
    fn answered(steps: &mut [InnerStep], called: &impl Fn(&str) -> Option<Called>) {
        for step in steps {
            step.called = called(step.name.as_str()).filter(|_| step.symbol == Symbol::Cube);
            if step.called.is_some() {
                step.calls = vec![call(step.number.get(), step.name.as_str())];
            }
            answered(&mut step.inside, called);
            for way in &mut step.ways {
                answered(&mut way.steps, called);
            }
        }
    }
    let mut parts = tree::function(takes, rows);
    answered(&mut parts.steps, &called);
    parts
}

pub fn call(number: u32, name: &str) -> core_rules::inside::Call {
    core_rules::inside::Call {
        place: core_rules::inside::Place {
            line: core_rules::model::LineNumber::new(number).unwrap(),
            column: core_rules::inside::Column::new(0),
        },
        name: text(name),
        text: text(name),
        called: Called::NotKnown,
    }
}

pub fn in_file(name: &str) -> Called {
    Called::InFile(core_rules::model::QualifiedName::new(name).unwrap())
}

/// As `page-tools.ts` of #710 has them.
pub fn publishing() -> OpenedFunction {
    same(tree_with(PUBLISHING, |name| match name {
        "ready" | "indexOf" | "bytesFor" | "generationOf" | "signAndSwap" => Some(in_file(name)),
        "publishPageIndex"
        | "nextRefusedAnswer"
        | "pagePublishedAnswer"
        | "nextPageIndexQuestion" => Some(Called::Imported),
        _ => Some(Called::NotKnown),
    }))
}

fn heard(opened: &OpenedFunction, side: Side) -> Vec<String> {
    let items = items(with(opened, side)).into_iter();
    items.map(|(words, ..)| words).collect()
}

// Acceptance 1.

#[test]
fn publishing_says_where_it_hands_work_to_other_code_and_where_it_can_end() {
    let opened = publishing();
    let expected = [
        ("step r = ready", "in this file"),
        ("decision \"result\" in r", "can end here"),
        ("step indexOf", "in this file"),
        ("step text = bytesFor", "in this file"),
        ("decision typeof text !== \"string\"", "can end here"),
        ("step indexOf", "in this file"),
        ("step next = publishPageIndex", "imported"),
        ("decision !next.ok", "can end here"),
        ("decision next.value.status.unchanged", "can end here"),
        ("step nextPageIndexQuestion", "imported"),
        ("step generationOf", "in this file"),
        ("step stop = gate", "a call"),
        ("decision stop !== undefined", "can end here"),
        ("step done = signAndSwap", "in this file"),
        ("decision typeof done !== \"number\"", "can end here"),
        ("step recordListed", "a call"),
        ("step dropDraftIf", "a call"),
        ("step pagePublishedAnswer", "imported"),
    ];
    let words = expected.map(|(step, says)| format!("{step}, {says}"));
    assert_eq!(heard(&opened, Side::Head)[6..24], words);

    let shapes = drawn(&opened, Side::Head);
    for ((step, place), (_, says)) in steps_of(&opened).into_iter().zip(expected) {
        let colour = match says {
            "in this file" => Some(CUBE),
            "imported" | "a call" => Some(ELSEWHERE),
            _ => None,
        };
        if let Some(colour) = colour {
            assert_eq!(top_of(&shapes, step.symbol, place), Some(colour), "{says}");
        }
        let sign = (says == "can end here").then_some(CanEnd::Here);
        assert_eq!(sign_on(&shapes, place), sign, "{:?}", step.number);
    }
    // The rows stand close there. The last of them has the room below it.
    let said = said(&shapes);
    let words: Vec<_> = said.iter().map(Row::text).collect();
    for says in ["in this file", "imported", "a call", "can end here"] {
        assert!(words.iter().any(|it| it == says), "{says}: {words:?}");
    }
    assert_matches_stored(with(&opened, Side::Head), "calls");
}

// Acceptance 2.

/// The `throw` stands two loops further in, and the `continue` ends no call.
#[test]
fn read_r2_can_end_only_inside_its_loop() {
    let of_file = ["meter", "readPointers", "isCopied", "checkPointers"];
    let called = |name: &str| {
        let is_no_call = name.contains([' ', '[']) && name != "new Set";
        let known = of_file.contains(&name).then(|| in_file(name));
        (!is_no_call).then(|| known.unwrap_or(Called::NotKnown))
    };
    let opened = same(tree_with(READ_R2, called));
    let heard = heard(&opened, Side::Head);
    let expected = [
        "step meter, in this file",
        "step readPointers, in this file",
        "loop do … while (cursor !== undefined), can end inside",
        "map step map",
        "step new Set, a call",
        "step checkPointers, in this file",
    ];
    assert_eq!(heard[2..8], expected);
    let shapes = drawn(&opened, Side::Head);
    let signs = steps_of(&opened).into_iter();
    let signs: Vec<_> = signs.map(|(_, place)| sign_on(&shapes, place)).collect();
    assert_matches_stored(with(&opened, Side::Head), "calls-inside");
    let inside = Some(CanEnd::Inside);
    assert_eq!(signs, [None, None, inside, None, None, None]);

    let floor = |way: &[u32]| {
        let camera = in_step(way);
        let items = items(at(camera, &opened, Side::Head)).into_iter();
        items.map(|(words, ..)| words).collect::<Vec<_>>()
    };
    assert_eq!(
        floor(&[3]),
        [
            "decision cursor === undefined",
            "step list, a call",
            "filter step filter",
            "loop for (const o of copied)",
            "loop for (let i = 0; i < copied.length; i += R2_AT_ONCE), can end inside",
            "decision page.truncated",
        ]
    );
    assert_eq!(
        floor(&[3, 5, 3])[..2],
        [
            "decision r === null".to_owned(),
            "step Object.entries, a call".to_owned(),
        ]
    );
    let thrown = "decision http.some(([, v]) => typeof v !== \"string\"), can end here";
    assert!(floor(&[3, 5, 3]).contains(&thrown.to_owned()));
}

fn way(answer: &str, leaves: Option<Leaves>, steps: Vec<InnerStep>) -> Way {
    Way {
        answer: text(answer),
        leaves,
        steps,
    }
}

/// One step of a Function with room around it, and after it nothing.
pub fn alone(step: InnerStep) -> InsideParts {
    InsideParts {
        steps: vec![step],
        ..made(0, &[], false)
    }
}

const ANSWERS: [Option<Called>; 4] = [
    None,
    Some(Called::InFunction),
    Some(Called::Imported),
    Some(Called::NotKnown),
];

fn words_of(called: Option<&Called>) -> Option<(&'static str, Color32)> {
    Some(match called? {
        Called::InFunction => ("in this function", CUBE),
        Called::InFile(_) => ("in this file", CUBE),
        Called::Imported => ("imported", ELSEWHERE),
        Called::NotKnown => ("a call", ELSEWHERE),
    })
}

/// All that a cube can be, in both versions, against the table of D-203.
#[test]
fn a_cube_says_where_its_code_is_and_whether_the_call_can_end_in_the_shown_version() {
    let answers = ANSWERS.into_iter().chain([Some(in_file("get"))]);
    let one = |called: Option<Called>, may_leave, bound: bool| InnerStep {
        calls: called.iter().map(|_| call(1, "get")).collect(),
        called,
        may_leave,
        bound_to: bound.then(|| text("it")),
        ..step(1, Symbol::Cube, "get", 1)
    };
    let leaves = [None, Some(Leaves::Call), Some(Leaves::Callback)];
    let mut both = vec![];
    for called in answers {
        for may_leave in leaves {
            for bound in [false, true] {
                both.push((called.clone(), may_leave, bound));
            }
        }
    }
    // Each stands after each other one, and there is a version without it too.
    let next = |at: usize| both[(at * 7 + 5) % both.len()].clone();
    for (at, head) in both.iter().enumerate() {
        for base in [Some(next(at)), None] {
            let of = |(called, may_leave, bound): &(Option<Called>, _, _)| {
                alone(one(called.clone(), *may_leave, *bound))
            };
            let before = base.as_ref().map_or_else(|| made(0, &[], false), of);
            let opened = whole(before, of(head));
            let place = steps_of(&opened)[0].1;
            for (side, it) in [(Side::Base, base.as_ref()), (Side::Head, Some(head))] {
                let shapes = drawn(&opened, side);
                let words = it.and_then(|(called, ..)| words_of(called.as_ref()));
                let ends = it.is_some_and(|(_, may, _)| *may == Some(Leaves::Call));
                let top = top_of(&shapes, Symbol::Cube, place);
                let expected = it.map(|_| words.map_or(CUBE, |(_, colour)| colour));
                assert_eq!(top, expected, "{side:?} {it:?}");
                let sign = ends.then_some(CanEnd::Here);
                assert_eq!(sign_on(&shapes, place), sign, "{side:?} {it:?}");

                let mut says: Vec<_> = words.iter().map(|(words, _)| *words).collect();
                says.extend(ends.then_some("can end here"));
                let on_map = said(&shapes);
                let of_map: Vec<_> = on_map.iter().map(Row::text).collect();
                assert_eq!(of_map.join(", "), says.join(", "), "{side:?} {it:?}");
                for (words, colour) in on_map.iter().flat_map(|row| &row.parts) {
                    let is_end = words == "can end here";
                    assert_eq!(*colour, if is_end { PINK } else { PALER });
                }
                let heard = heard(&opened, side);
                let ending = if it.is_none() {
                    "new, not in this version".to_owned()
                } else {
                    says.join(", ")
                };
                assert!(heard[0].ends_with(&ending), "{heard:?} {ending}");
                assert_eq!(heard[0].contains("can end"), ends, "{heard:?}");
            }
        }
    }
}

/// What the other kinds call is no matter of the map, and their colour stays.
#[test]
fn the_other_kinds_have_the_sign_and_the_words_of_an_end_and_keep_their_colour() {
    let ending = |number| {
        let mut end = of_kind(number, Symbol::Diamond, "is it so");
        end.ways[0].leaves = Some(Leaves::Call);
        end
    };
    let of_floor = same(made(0, &[(Symbol::Cube, "a")], false));
    let place = steps_of(&of_floor)[0].1;
    for symbol in SYMBOLS {
        let own = InnerStep {
            may_leave: Some(Leaves::Call),
            ..of_kind(1, symbol, "one")
        };
        let around = InnerStep {
            inside: vec![ending(2)],
            ..of_kind(1, symbol, "one")
        };
        let callback = InnerStep {
            may_leave: Some(Leaves::Callback),
            ..of_kind(1, symbol, "one")
        };
        let plain = of_kind(1, symbol, "one");
        let colour = {
            let opened = same(alone(plain.clone()));
            top_of(&drawn(&opened, Side::Head), symbol, steps_of(&opened)[0].1)
        };
        assert!(colour.is_some(), "{symbol:?}");
        for (step, sign, words) in [
            (own, Some(CanEnd::Here), vec!["can end here"]),
            (around, Some(CanEnd::Inside), vec!["can end inside"]),
            (callback, None, vec![]),
            (plain, None, vec![]),
        ] {
            let opened = same(alone(step));
            let place = Place {
                ..steps_of(&opened)[0].1
            };
            let shapes = drawn(&opened, Side::Head);
            assert_eq!(top_of(&shapes, symbol, place), colour, "{symbol:?}");
            assert_eq!(sign_on(&shapes, place), sign, "{symbol:?}");
            let said: Vec<_> = said(&shapes).iter().map(Row::text).collect();
            assert_eq!(said, words, "{symbol:?}");
        }
    }
    assert!(place.width > 0.0);
}

/// In a way, in the way of a way, in a condition, in a closure in a closure; and not where only a
/// callback, a round or a loop ends.
#[test]
fn an_end_further_in_is_told_from_one_here_however_deep() {
    let ends = |number, leaves| InnerStep {
        ways: vec![way("yes", Some(leaves), vec![]), way("no", None, vec![])],
        ..step(number, Symbol::Diamond, "end", number)
    };
    let holds = |inside: Vec<InnerStep>, ways: Vec<Way>, symbol| InnerStep {
        inside,
        ways,
        ..step(1, symbol, "it", 1)
    };
    let two = |leaves| {
        let within = InnerStep {
            inside: vec![ends(3, leaves)],
            ..step(2, HEXAGON, "each", 2)
        };
        vec![
            holds(
                vec![within.clone()],
                vec![],
                Symbol::Hexagon(Each::ListCall),
            ),
            holds(
                vec![],
                vec![
                    way("yes", None, vec![within.clone()]),
                    way("no", None, vec![]),
                ],
                Symbol::Diamond,
            ),
            holds(
                vec![within],
                vec![way("yes", None, vec![]), way("no", None, vec![])],
                Symbol::Diamond,
            ),
        ]
    };
    for leaves in [
        Leaves::Call,
        Leaves::Callback,
        Leaves::Round,
        Leaves::Loop,
        Leaves::Catch,
    ] {
        for step in two(leaves) {
            let opened = same(alone(step));
            let expected = (leaves == Leaves::Call).then_some(CanEnd::Inside);
            let place = steps_of(&opened)[0].1;
            assert_eq!(sign_on(&drawn(&opened, Side::Head), place), expected);
            let words = &heard(&opened, Side::Head)[0];
            assert_eq!(words.ends_with(", can end inside"), expected.is_some());
            assert!(!words.contains("can end here"));
        }
    }
}

/// A step that opens has the floor of its own top.
#[test]
fn the_floor_in_a_call_to_other_code_is_of_the_new_blue() {
    let calling = |called| {
        alone(InnerStep {
            calls: vec![call(1, "asking")],
            called: Some(called),
            inside: vec![step(2, Symbol::Cube, "b", 2)],
            ..step(1, Symbol::Cube, "asking", 1)
        })
    };
    let opened = whole(calling(in_file("a")), calling(Called::NotKnown));
    for (side, top) in [(Side::Base, CUBE), (Side::Head, ELSEWHERE)] {
        let camera = in_step(&[1]);
        let shapes = shapes(&mut at(camera, &opened, side), PANE);
        let darker = |part: u8| (f32::from(part) * 0.34).round() as u8;
        let floor = Color32::from_rgb(darker(top.r()), darker(top.g()), darker(top.b()));
        let is_floor = |it: &Shape| matches!(it, Shape::Path(path) if path.fill == floor);
        assert!(shapes.iter().any(is_floor), "{top:?}");
    }
}

// Acceptance 3.

/// So many steps with names of several words, each with a call and an end.
fn many(count: usize, says: bool) -> OpenedFunction {
    let names = [
        "std::iter::once",
        "publishPageIndex",
        "get",
        "ScopeClaims::new",
    ];
    let steps: Vec<_> = (0..count)
        .map(|at| (SYMBOLS[(at / 3) % 5], names[at % 4]))
        .collect();
    let mut parts = made(4, &steps, true);
    for (at, step) in parts.steps.iter_mut().enumerate() {
        step.bound_to = (at % 3 > 0).then(|| text("expires_at"));
        step.may_leave = (says && at % 2 == 0).then_some(Leaves::Call);
        if says && step.symbol == Symbol::Cube {
            step.calls = vec![call(at as u32 + 1, "get")];
            step.called = ANSWERS[1 + at % 3].clone();
        }
    }
    same(parts)
}

fn near_and_far() -> impl Iterator<Item = Camera> {
    let sizes = [0.6, 0.8, 1.0, 1.4, 2.0, 3.0, 4.5, 6.0];
    sizes.into_iter().map(|size| Camera {
        x: 40.0,
        y: 25.0,
        size,
        ..on(&claims())
    })
}

#[test]
fn the_words_never_cost_a_part_its_name_and_never_stand_on_another() {
    let mut with_room = 0;
    for count in [1, 3, 6, 7, 14, 24, 40] {
        let [silent, says] = [false, true].map(|says| many(count, says));
        for camera in near_and_far() {
            let of = |opened| shapes(&mut from(camera.clone(), opened, Side::Head), PANE);
            let (before, after) = (of(&silent), of(&says));
            let letters = |shapes: &[Shape]| {
                let all = names(shapes).into_iter();
                let mut all: Vec<_> = all
                    .flat_map(|row| row.parts)
                    .filter(|(_, colour)| *colour != PALER)
                    .flat_map(|(text, _)| text.chars().collect::<Vec<_>>())
                    .collect();
                all.sort_unstable();
                all
            };
            assert_eq!(letters(&before), letters(&after), "{count} {camera:?}");
            let all = rows(&after);
            for (at, row) in all.iter().enumerate() {
                let own = row.at.shrink(0.01);
                assert!(Rect::from_min_size(Pos2::ZERO, PANE).contains_rect(own));
                for other in &all[at + 1..] {
                    // The letters of code and of text differ in height by less than this.
                    let is_on = own
                        .shrink2(vec2(0.0, 1.5))
                        .intersects(other.at.shrink2(vec2(0.0, 1.5)));
                    assert!(!is_on, "{row:?} {other:?}");
                }
            }
            with_room += said(&after).len();
        }
    }
    assert!(with_room > 100, "{with_room}");
}

/// Seen from so far away that a row of words is wider than its step has room for.
#[test]
fn the_words_of_two_steps_side_by_side_never_meet() {
    let mut with_room = BTreeSet::new();
    for names in [
        ["a", "b", "c"],
        ["get_it_all", "b", "c"],
        ["a", "get_it_all", "c"],
        ["get_it_all", "get_it_all", "c"],
        ["get_them_or_not", "b", "get_it_all"],
    ] {
        let mut parts = made(0, &names.map(|name| (Symbol::Cube, name)), false);
        for (at, step) in parts.steps.iter_mut().enumerate() {
            step.may_leave = Some(Leaves::Call);
            step.calls = vec![call(at as u32 + 1, "get")];
            step.called = Some(Called::Imported);
        }
        let opened = same(parts);
        for hundredth in 20..140 {
            let camera = Camera {
                size: f64::from(hundredth) / 100.0,
                ..on(&claims())
            };
            let shapes = shapes(&mut from(camera, &opened, Side::Head), PANE);
            let all = rows(&shapes);
            for (at, row) in all.iter().enumerate() {
                for other in &all[at + 1..] {
                    let [one, other] = [row, other].map(|it| it.at.shrink2(vec2(0.1, 1.5)));
                    assert!(!one.intersects(other), "{hundredth} {names:?} {all:?}");
                }
            }
            with_room.insert(said(&shapes).len());
        }
    }
    // Some of the steps have room for theirs and some don't.
    assert!(with_room.len() > 3, "{with_room:?}");
}

/// Both on one row if that is no wider than the name may be, and else on two.
#[test]
fn both_are_on_one_row_where_it_is_wide_enough() {
    let opened = same(alone(InnerStep {
        may_leave: Some(Leaves::Call),
        called: Some(Called::Imported),
        calls: vec![call(1, "get")],
        ..step(1, Symbol::Cube, "get", 1)
    }));
    let at_size = |size| {
        let camera = Camera {
            size,
            ..on(&claims())
        };
        let shapes = shapes(&mut from(camera, &opened, Side::Head), PANE);
        let words = said(&shapes).into_iter().map(|row| row.text());
        // Another floor in the pane says this.
        let words = words.filter(|it| it != "Nothing here yet");
        words.collect::<Vec<_>>()
    };
    assert_eq!(at_size(0.6), ["imported", "can end here"]);
    assert_eq!(at_size(1.4), ["imported, can end here"]);
}

/// The words are a part of the name for a click too.
#[test]
fn a_click_on_the_words_selects_their_step() {
    let mut parts = made(1, &[(Symbol::Cube, "get")], false);
    parts.steps[0].may_leave = Some(Leaves::Call);
    parts.steps[0].calls = vec![call(1, "get")];
    parts.steps[0].called = Some(Called::Imported);
    let opened = same(parts);
    let camera = Camera {
        size: 0.8,
        ..on(&claims())
    };
    for words in ["imported", "can end here"] {
        let mut hand = focused(camera.clone(), &opened, Side::Head);
        assert!(!words_below(&mut hand).contains("get"));
        let rows = said(hand.shapes()).into_iter();
        let mut rows = rows.filter(|row| row.text() == words);
        let at = rows.next().unwrap().at.center();
        hand.clicks(at);
        assert_eq!(words_below(&mut hand), "step get, imported, can end here");
    }
}

/// One step with everything to say goes down to the edge of the pane.
#[test]
fn what_gives_way_is_the_size_then_the_bound_name_then_the_call_then_the_end() {
    let opened = same(alone(InnerStep {
        bound_to: Some(text("a_long_name_for_it")),
        may_leave: Some(Leaves::Call),
        called: Some(Called::Imported),
        calls: vec![call(1, "get")],
        ..step(1, Symbol::Cube, "get", 1)
    }));
    let mut seen = vec![];
    // The step goes down out of the pane, so there is less and less room below it.
    for tenth in 0..=1600 {
        let camera = Camera {
            y: 24.0 - f64::from(tenth) * 0.05,
            size: 0.8,
            ..on(&claims())
        };
        let shapes = shapes(&mut from(camera, &opened, Side::Head), PANE);
        let rows = rows(&shapes);
        let names: Vec<_> = rows.iter().filter(|row| row.is_code).collect();
        let bound = names.iter().find(|row| row.parts[0].1 == PALER);
        let bound = bound.map(|row| row.text().ends_with('…'));
        let on_map = said(&shapes);
        let words = on_map.iter().map(Row::text);
        let words: Vec<_> = words.filter(|it| it != "Nothing here yet").collect();
        let size = names
            .iter()
            .find(|row| row.parts[0].1 != PALER)
            .map(|row| row.size);
        let it = (size, bound, words.join("|"));
        if seen.last() != Some(&it) {
            seen.push(it);
        }
    }
    let sizes = [13.0, 12.0, 11.0, 10.0];
    let gives_way = [
        (Some(true), "imported|can end here"),
        (None, "imported|can end here"),
        (None, "can end here"),
    ];
    let expected = gives_way.into_iter().flat_map(|(bound, words)| {
        let words = words.to_owned();
        sizes.map(|size| (Some(size), bound, words.clone()))
    });
    let expected: Vec<_> = expected
        .chain([(Some(13.0), None, String::new())])
        .collect();
    assert_eq!(seen, expected);
}

/// The selected step has them below its whole name.
#[test]
fn the_selected_step_says_it_too_and_costs_no_other_its_name() {
    let opened = publishing();
    let steps = steps_of(&opened);
    let unselected = names(&drawn(&opened, Side::Head)).len();
    assert!(unselected > 20);
    let mut with_words = 0;
    for size in [0.5, 0.6, 0.7, 0.85, 1.0] {
        let camera = Camera {
            size,
            ..on(&claims())
        };
        for (at, (step, _)) in steps.iter().enumerate() {
            let mut zoom = from(camera.clone(), &opened, Side::Head);
            zoom.select_step(&id(&claims()), Some(&path(&[at as u32 + 1])));
            let shapes = shapes(&mut zoom, PANE);
            with_words += usize::from(heard_selected(&shapes, step));
            let all = rows(&shapes);
            for (at, row) in all.iter().enumerate() {
                for other in &all[at + 1..] {
                    let [one, other] = [row, other].map(|it| it.at.shrink2(vec2(0.1, 1.5)));
                    assert!(!one.intersects(other), "{size} {row:?} {other:?}");
                }
            }
        }
    }
    assert!(with_words >= 40, "{with_words}");
}

/// A pane that has no room for the row below it has the name alone.
#[test]
fn the_words_of_the_selected_step_stay_in_a_low_pane() {
    let opened = same(alone(InnerStep {
        may_leave: Some(Leaves::Call),
        ..step(1, Symbol::Cube, "get", 1)
    }));
    let mut seen = BTreeSet::new();
    for height in 26..60 {
        let pane = vec2(400.0, height as f32);
        // As near as in a high one.
        let camera = Camera {
            size: 400.0 / f64::from(height),
            ..on(&claims())
        };
        let mut zoom = from(camera, &opened, Side::Head);
        zoom.select_step(&id(&claims()), Some(&path(&[1])));
        let rows = rows(&shapes(&mut zoom, pane));
        let own = rows.iter().filter(|row| row.size == 13.0);
        let own: Vec<_> = own.filter(|row| row.text() != "Nothing here yet").collect();
        for row in &own {
            let is_in = row.at.min.y >= -0.1 && row.at.max.y <= pane.y + 0.1;
            assert!(is_in, "{height} {row:?}");
        }
        seen.insert(own.len());
    }
    // In the lowest not even the name has room.
    assert!(seen.contains(&1) && seen.contains(&2), "{seen:?}");
}

/// Whether one of the words stands right below the whole name in letters of the largest size.
fn heard_selected(shapes: &[Shape], step: &ComparedStep) -> bool {
    let name = step.step.sides().on(Side::Head).unwrap().name.as_str();
    let rows = rows(shapes);
    let whole = rows
        .iter()
        .rfind(|row| row.is_code && row.text().ends_with(name));
    let whole = whole.unwrap_or_else(|| panic!("{name}: {rows:?}"));
    let below = |row: &&Row| {
        !row.is_code && row.size == 13.0 && (row.at.min.y - whole.at.max.y).abs() < 3.0
    };
    rows.iter()
        .any(|row| below(&row) && (row.at.center().x - whole.at.center().x).abs() < 1.0)
}

// Acceptance 4.

fn brightness(colour: Color32) -> f64 {
    let part = |part: u8| {
        let part = f64::from(part) / 255.0;
        if part <= 0.03928 {
            part / 12.92
        } else {
            ((part + 0.055) / 1.055).powf(2.4)
        }
    };
    0.2126 * part(colour.r()) + 0.7152 * part(colour.g()) + 0.0722 * part(colour.b())
}

/// By WCAG 2.
fn contrast(one: Color32, other: Color32) -> f64 {
    let [one, other] = [one, other].map(|it| brightness(it) + 0.05);
    one.max(other) / one.min(other)
}

#[test]
fn the_new_blue_and_the_words_can_be_seen_on_the_floor_of_a_function() {
    let floor = Color32::from_rgb(0x12, 0x38, 0x3C);
    let old = contrast(CUBE, floor);
    assert!(contrast(ELSEWHERE, floor) > old && old > 3.0);
    assert!(contrast(ELSEWHERE, CUBE) > 1.3);
    for words in [PALER, PINK, SIGN] {
        assert!(contrast(words, floor) > 4.5, "{words:?}");
    }
    assert!(contrast(SIGN, BAR) > 4.5);
    // The dark in the disc and beside the ring tells both from every top that they lie on.
    for top in [CUBE, ELSEWHERE, FUNNEL, RHOMB_TOP] {
        assert!(contrast(BAR, top) > 3.0, "{top:?}");
    }
}

/// Without a call or an end there is nothing of all this.
#[test]
fn a_function_that_calls_nothing_looks_as_before() {
    let opened = same(made(2, &SYMBOLS.map(|it| (it, "plain")), true));
    let shapes = drawn(&opened, Side::Head);
    assert_eq!(said(&shapes), []);
    for (step, place) in steps_of(&opened) {
        assert_eq!(sign_on(&shapes, place), None);
        assert_ne!(top_of(&shapes, step.symbol, place), Some(ELSEWHERE));
    }
}

/// Too small a step has no sign, and a sign grows with it.
#[test]
fn the_sign_lies_on_the_top_and_goes_with_its_size() {
    let opened = same(alone(InnerStep {
        may_leave: Some(Leaves::Call),
        ..step(1, Symbol::Cube, "get", 1)
    }));
    let place = steps_of(&opened)[0].1;
    let mut widths = vec![];
    for size in [0.4, 0.5, 0.7, 1.0, 1.5] {
        let camera = Camera {
            size,
            ..on(&claims())
        };
        let shapes = shapes(&mut from(camera.clone(), &opened, Side::Head), PANE);
        let top = corners_from(&camera, place, &outline_of(Symbol::Cube), place.height);
        let around = Rect::from_points(&top);
        let discs = shapes.iter().filter_map(|shape| match shape {
            Shape::Path(it) if it.fill == BAR || it.fill == SIGN => {
                Some(Rect::from_points(&it.points))
            }
            _ => None,
        });
        let discs: Vec<_> = discs.collect();
        assert!(discs.iter().all(|it| around.contains_rect(*it)));
        widths.push(discs.first().map_or(0.0, |it| it.width() / around.width()));
        assert!(line_around(&shapes, &top).is_some() || size < 1.0);
    }
    assert!(
        widths[3] > 0.1 && (widths[3] - widths[4]).abs() < 0.01,
        "{widths:?}"
    );
}

/// It is 5 points wide at least, and the step is there before it is.
#[test]
fn a_step_too_small_for_a_sign_has_none() {
    for is_ring in [false, true] {
        let mut parts = made(0, &[(Symbol::Cube, "get"); 200], false);
        for (it, number) in parts.steps.iter_mut().zip((1..).step_by(2)) {
            let end = Some(Leaves::Call);
            if is_ring {
                let within = InnerStep {
                    may_leave: end,
                    ..step(number + 1, Symbol::Cube, "b", 1)
                };
                it.number = step(number, Symbol::Cube, "a", 1).number;
                it.inside = vec![within];
            } else {
                it.may_leave = end;
            }
        }
        let opened = same(parts);
        let place = steps_of(&opened)[0].1;
        let (mut without, mut with_one) = (0, 0);
        for hundredth in (40..200).step_by(4) {
            let camera = Camera {
                size: f64::from(hundredth) / 100.0,
                ..on(&claims())
            };
            let shapes = shapes(&mut from(camera.clone(), &opened, Side::Head), PANE);
            let middle = corners_from(&camera, place, &[[0.5, 0.5]], place.height)[0];
            let discs = shapes.iter().filter_map(|shape| match shape {
                Shape::Path(it) if it.points.len() == 24 => Some(Rect::from_points(&it.points)),
                // It lets the floor through as long as the Function opens.
                Shape::Mesh(it) if it.vertices.len() == 24 => {
                    let points: Vec<_> = it.vertices.iter().map(|at| at.pos).collect();
                    Some(Rect::from_points(&points))
                }
                _ => None,
            });
            let mut discs = discs.filter(|it| near(it.center(), middle));
            let top = corners_from(&camera, place, &outline_of(Symbol::Cube), place.height);
            match discs.next() {
                Some(disc) => {
                    assert!(disc.width() >= 4.95, "{hundredth} {disc}");
                    with_one += 1;
                }
                None if solid_at(&shapes, &top).is_some() => {
                    let ends =
                        corners_from(&camera, place, &[[0.0, 0.5], [1.0, 0.5]], place.height);
                    let wide = (ends[1].x - ends[0].x) * (0.54 * place.depth / place.width) as f32;
                    assert!(wide < 5.05, "{hundredth} {wide}");
                    without += 1;
                }
                None => {}
            }
        }
        assert!(
            without > 0 && with_one > 0,
            "{is_ring} {without} {with_one}"
        );
    }
}

/// Beside a step that opens a sign gets as pale as the step under it, and the ring is thicker than
/// the edge of a top.
#[test]
fn a_sign_goes_with_its_step_when_another_one_opens() {
    let holding = InnerStep {
        inside: vec![step(2, Symbol::Cube, "b", 2)],
        ..step(1, Symbol::Funnel, "each", 1)
    };
    let ends = (3..9).map(|number| InnerStep {
        may_leave: Some(Leaves::Call),
        ..step(number, Symbol::Cube, "get", number)
    });
    let opened = same(InsideParts {
        steps: [holding].into_iter().chain(ends).collect(),
        ..made(0, &[], false)
    });
    let mut paler_words = 0;
    for hundredth in 28..60 {
        let camera = Camera {
            size: f64::from(hundredth) / 100.0,
            ..in_step(&[1])
        };
        let shapes = shapes(&mut at(camera, &opened, Side::Head), PANE);
        // The name of a step is as pale as that.
        let names = names(&shapes).into_iter().flat_map(|row| row.parts);
        let get = names.filter(|(text, _)| text == "get").map(|it| it.1.a());
        let Some(there) = get.min() else {
            continue;
        };
        let pale = |colour: Color32| colour.gamma_multiply(f32::from(there) / 255.0);
        let is_near = |one: Color32, other: Color32| {
            let pairs = one.to_array().into_iter().zip(other.to_array());
            pairs
                .into_iter()
                .all(|(one, other)| one.abs_diff(other) <= 1)
        };
        for colour in [SIGN, BAR] {
            let is_there = shapes.iter().any(|shape| match shape {
                Shape::Path(it) => is_near(it.fill, pale(colour)),
                // What lets the floor through is drawn as one.
                Shape::Mesh(it) => is_near(it.vertices[0].color, pale(colour)),
                _ => false,
            });
            assert!(is_there, "{hundredth} {there} {colour:?}");
        }
        for (words, colour) in said(&shapes).into_iter().flat_map(|row| row.parts) {
            assert!(
                is_near(colour, pale(PINK)),
                "{hundredth} {words} {colour:?}"
            );
            paler_words += usize::from(there < 230);
        }
    }
    assert!(paler_words > 0);
}

/// The colours of the lines of all rings, the dark one of each first.
fn lines_of_rings(shapes: &[Shape]) -> Vec<Color32> {
    let lines = shapes.iter().filter_map(|shape| match shape {
        Shape::Path(it) if it.points.len() == 24 && it.fill == Color32::TRANSPARENT => {
            match it.stroke.color {
                egui::epaint::ColorMode::Solid(colour) => Some(colour),
                egui::epaint::ColorMode::UV(_) => None,
            }
        }
        _ => None,
    });
    lines.collect()
}

/// A step with a ring opens itself, since it has steps in it. The ring goes as its solid goes, and so
/// half as fast as the name.
#[test]
fn a_ring_goes_when_its_step_opens() {
    let opened = same(InsideParts {
        steps: vec![InnerStep {
            inside: vec![InnerStep {
                may_leave: Some(Leaves::Call),
                ..step(2, Symbol::Cube, "b", 2)
            }],
            ..step(1, Symbol::Funnel, "each", 1)
        }],
        ..made(0, &[], false)
    });
    let (mut before, mut with_name, mut was_whole) = (255, 0, false);
    let mut seen = vec![];
    for hundredth in 10..90 {
        let camera = Camera {
            size: f64::from(hundredth) / 100.0,
            ..in_step(&[1])
        };
        let shapes = shapes(&mut at(camera, &opened, Side::Head), PANE);
        let lines = lines_of_rings(&shapes);
        let Some(first) = lines.first() else {
            continue;
        };
        assert_eq!(lines.len(), 2);
        assert!(lines[1].a().abs_diff(first.a()) <= 1, "{lines:?}");
        assert!(first.a() <= before, "{hundredth} {} {before}", first.a());
        before = first.a();
        let mut names = names(&shapes).into_iter().flat_map(|row| row.parts);
        let name = names.find(|(text, _)| text == "each");
        let Some((_, name)) = name.filter(|(_, name)| was_whole || name.a() == 255) else {
            seen.push(before);
            continue;
        };
        // From here on the Function is open, and the name goes only with its step.
        was_whole = true;
        let half = (255 + u16::from(name.a())) / 2;
        assert!(
            half.abs_diff(before.into()) <= 2,
            "{hundredth} {name:?} {before}"
        );
        with_name += usize::from(before < 230);
        seen.push(before);
    }
    assert!(seen[0] == 255 && before < 60 && with_name > 0, "{seen:?}");
}

/// A loop with this one step in it, in which the call can end.
fn ends_inside(number: u32) -> InnerStep {
    InnerStep {
        inside: vec![InnerStep {
            may_leave: Some(Leaves::Call),
            ..step(number + 1, Symbol::Cube, "b", number)
        }],
        ..step(number, Symbol::Funnel, "get", number)
    }
}

/// Also where the step has nothing to do with the value that is followed.
#[test]
fn a_ring_is_as_faint_as_its_step() {
    let opened = same(InsideParts {
        steps: vec![ends_inside(1), ends_inside(3)],
        ..made(0, &[], false)
    });
    let mut zoom = with(&opened, Side::Head);
    zoom.follow(super::followed::following(&[&[2]]));
    let lines = lines_of_rings(&shapes(&mut zoom, PANE));
    assert_eq!(lines[..2], [BAR, SIGN]);
    assert!(super::followed::is_part_of(lines[2], BAR), "{lines:?}");
    assert!(super::followed::is_part_of(lines[3], SIGN), "{lines:?}");
    assert_eq!(lines.len(), 4);
}

mod security {
    use super::*;

    /// Names are the Repository's, and stand in the letters of code.
    #[test]
    fn a_name_cannot_pass_for_what_orrery_says() {
        for name in [
            "can end here",
            "imported",
            "in this file",
            "a\ncan end here",
        ] {
            let mut parts = alone(step(1, Symbol::Cube, name, 1));
            parts.steps[0].bound_to = Some(text("a call"));
            let opened = same(parts);
            let shapes = drawn(&opened, Side::Head);
            assert_eq!(said(&shapes), [], "{name}");
            assert!(!names(&shapes).is_empty());
            assert_eq!(sign_on(&shapes, steps_of(&opened)[0].1), None);
        }
    }
}
