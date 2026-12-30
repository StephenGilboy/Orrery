//! Into a decision, whose floor has a band for each way (D-177).

use core_rules::inside::{InnerStep, Inside, InsideParts, Leaves, NotOpened, Sides, Symbol, Way};
use egui::{Event, Key};
use service::api::inside::OpenedFunction;
use service::world::Place;

use super::hand::Hand;
use super::in_and_out::claims;
use super::inside::{
    RHOMB, SQUARE, in_row, line_around, near, opened, same, solid_at, whole, with,
};
use super::insides::{from_step, generated_lines, step, text};
use super::names::rows;
use super::steps::{
    DEEPEST, assert_all_near, at, cube, filled, focused, goes, holding, in_step, middle_of, of,
    there, using, within, words_below,
};
use super::told::{PAGE, bands, items, texts};
use super::uses::{DECISION, middle, parts, used, whole_claims};
use super::way::{asks, told};
use super::*;

const CALL: Option<Leaves> = Some(Leaves::Call);

pub fn way(answer: &str, leaves: Option<Leaves>, steps: Vec<InnerStep>) -> Way {
    Way {
        answer: text(answer),
        leaves,
        steps,
    }
}

fn deciding(asked: Vec<InnerStep>, ways: Vec<Way>) -> InnerStep {
    InnerStep {
        inside: asked,
        ways,
        ..step(1, Symbol::Diamond, "decides", 1)
    }
}

/// `first`, a decision with these ways, and `last`.
fn with_ways(asked: Vec<InnerStep>, ways: Vec<Way>) -> InsideParts {
    of(vec![cube("first"), deciding(asked, ways), cube("last")])
}

/// So many ways, each with one step.
fn many(count: usize) -> Vec<Way> {
    let way = |number| {
        let does = cube(&format!("does{number}"));
        way(&format!("Answer{number}"), None, vec![does])
    };
    (1..=count).map(way).collect()
}

const DECIDES: usize = 1;

fn decision() -> Place {
    in_row(DECIDES, 3, true)
}

/// This band of so many, with what is free around it.
fn band(at: usize, of: usize) -> Place {
    let depth = 60.0 / of as f64;
    Place {
        x: 0.6,
        y: at as f64 * depth + 0.6,
        width: 98.8,
        depth: depth - 1.2,
        height: 0.0,
    }
}

/// The step at this place in a row of so many on this band.
fn on_band((band, bands): (usize, usize), at: usize, of: usize) -> Place {
    let depth = 60.0 / bands as f64;
    let cell = 86.0 / of.max(3) as f64;
    let width = f64::min(0.7 * cell, 0.7 * depth / 0.6);
    Place {
        x: 14.0 + (at as f64 + 0.5) * cell - width / 2.0,
        y: (band as f64 + 0.5) * depth - 0.3 * width,
        width,
        depth: 0.6 * width,
        height: 0.3 * width,
    }
}

/// Its corners on screen, in front of the decision.
fn ground(at: usize, of: usize) -> Vec<Pos2> {
    there(&[decision()], band(at, of), &SQUARE)
}

fn on_ways(opened: &OpenedFunction, side: Side) -> Zoom {
    at(in_step(&[2]), opened, side)
}

/// What each of so many bands says, one row after the other.
fn said(zoom: Zoom, bands: usize) -> Vec<String> {
    let mut zoom = zoom;
    let rows = rows(&shapes(&mut zoom, PANE));
    let on = |at: usize| {
        let corners = ground(at, bands);
        let first = there(&[decision()], on_band((at, bands), 0, 1), &[[0.0, 1.0]])[0];
        let words = rows.iter().filter(|row| {
            let is_within = (corners[0].y..corners[2].y).contains(&row.at.center().y);
            is_within && row.at.min.x >= corners[3].x && row.at.max.x <= first.x.max(corners[2].x)
        });
        let words = words.filter(|row| !row.text.starts_with("does"));
        words.map(|row| row.text.as_str()).collect::<Vec<_>>()
    };
    (0..bands).map(|at| on(at).join("|")).collect()
}

fn heard(zoom: Zoom) -> Vec<String> {
    bands(zoom).into_iter().map(|(words, ..)| words).collect()
}

/// What changed and what didn't, seen from both sides.
fn changing(base: Vec<Way>, head: Vec<Way>) -> OpenedFunction {
    whole(with_ways(vec![], base), with_ways(vec![], head))
}

const LACKING: f32 = 2.0;

#[test]
fn a_decision_has_a_band_for_each_way() {
    assert_matches_stored(at(in_step(&[1]), &whole_claims(), Side::Head), "two-ways");
    let opened = same(with_ways(vec![], many(2)));
    let shapes = shapes(&mut on_ways(&opened, Side::Head), PANE);
    for number in 0..2 {
        let ground = ground(number, 2);
        let white = Color32::from_rgba_unmultiplied_const(0xFF, 0xFF, 0xFF, 0x18);
        assert_eq!(filled(&shapes, &ground), Some(white), "{number}");
        assert_eq!(line_around(&shapes, &ground), None);
        let step = on_band((number, 2), 0, 1);
        assert!(solid_at(&shapes, &there(&[decision()], step, &SQUARE)).is_some());
    }
}

#[test]
fn a_band_says_its_answer_and_whether_it_leaves_or_is_empty() {
    let ways = |third: Option<Leaves>| {
        vec![
            way("yes", CALL, vec![cube("does1")]),
            way("no", None, vec![]),
            way("maybe", third, vec![cube("does2")]),
            way("never", CALL, vec![]),
        ]
    };
    let opened = same(with_ways(vec![], ways(None)));
    for side in [Side::Base, Side::Head] {
        assert_eq!(
            said(on_ways(&opened, side), 4),
            [
                "yes|ends the|call",
                "no|no steps",
                "maybe",
                "never|ends the call"
            ]
        );
        assert_eq!(
            heard(on_ways(&opened, side)),
            [
                "way yes, ends the call",
                "way no, no steps",
                "way maybe",
                "way never, ends the call"
            ]
        );
    }
    // Which way it changed is said where it is so now.
    let three = |third| ways(third)[..3].to_vec();
    for (base, head, before, after) in [
        (None, CALL, "maybe", "maybe, now ends the call"),
        (
            CALL,
            None,
            "maybe, ends the call",
            "maybe, no longer ends the call",
        ),
    ] {
        let opened = changing(three(base), three(head));
        for (side, words) in [(Side::Base, before), (Side::Head, after)] {
            let said = said(on_ways(&opened, side), 3)[2].replace('|', " ");
            assert_eq!(said, words.replace(',', ""));
            let heard = heard(on_ways(&opened, side)).swap_remove(2);
            assert_eq!(heard, format!("way {words}, changed"));
            let shapes = shapes(&mut on_ways(&opened, side), PANE);
            let edge = |at| line_around(&shapes, &ground(at, 3));
            assert_eq!(edge(2), Some((2.0, look::CHANGED_EDGE)));
            assert_eq!([edge(0), edge(1)], [None; 2]);
        }
    }
}

#[test]
fn a_way_that_came_or_went_is_dashed_where_it_is_not() {
    let two = || many(2);
    let three = || many(3);
    for (base, head, there_in, what) in [
        (two(), three(), Side::Head, "new"),
        (three(), two(), Side::Base, "removed"),
    ] {
        let opened = changing(base, head);
        let elsewhere = match there_in {
            Side::Base => Side::Head,
            Side::Head => Side::Base,
        };
        let last = ground(2, 3);
        let in_it = shapes(&mut on_ways(&opened, there_in), PANE);
        assert!(filled(&in_it, &last).is_some());
        assert_eq!(line_around(&in_it, &last), Some((2.0, look::CHANGED_EDGE)));
        assert_eq!(
            heard(on_ways(&opened, there_in)),
            [
                "way Answer1",
                "way Answer2",
                &format!("way Answer3, {what}")
            ]
        );
        let not_in_it = shapes(&mut on_ways(&opened, elsewhere), PANE);
        assert_eq!(filled(&not_in_it, &last), None);
        assert!(has_dashes_at(&not_in_it, &last));
        let widths = not_in_it.iter().filter_map(|shape| match shape {
            Shape::LineSegment { points, stroke } if near(points[0], last[0]) => Some(stroke.width),
            _ => None,
        });
        assert!(widths.into_iter().all(|width| width < LACKING));
        assert_eq!(
            heard(on_ways(&opened, elsewhere))[2],
            format!("way Answer3, {what}, not in this version")
        );
        // Nothing moves, and it still says what it is for.
        assert_eq!(said(on_ways(&opened, elsewhere), 3)[2], "Answer3");
    }
}

/// Of one version alone nobody knows what changed.
#[test]
fn a_decision_that_is_read_in_part_has_no_signs() {
    let ways = vec![way("yes", CALL, vec![]), way("no", None, vec![])];
    let mut all = many(8);
    all.extend(ways);
    let head = Inside::new(generated_lines(), with_ways(vec![], all)).unwrap();
    let opened = OpenedFunction::InPart {
        inside: opened(Sides::Head(head)),
        missing: Side::Base,
        reason: NotOpened::NotUnderstood,
    };
    let shapes = shapes(&mut on_ways(&opened, Side::Head), PANE);
    for number in 0..8 {
        assert_eq!(line_around(&shapes, &ground(number, 8)), None);
    }
    assert_eq!(heard(on_ways(&opened, Side::Head))[7], "3 more ways");
    assert_eq!(said(on_ways(&opened, Side::Head), 8)[7], "3 more");
}

/// Seven and eight have a band each. Of nine, and of eight behind a condition with steps, the last
/// band stands for the rest.
#[test]
fn the_eighth_band_says_how_many_more_ways_there_are() {
    let asked = || vec![cube("does0")];
    for (asked, ways, bands, last) in [
        (vec![], 7, 7, "way Answer7"),
        (vec![], 8, 8, "way Answer8"),
        (vec![], 9, 8, "2 more ways"),
        (vec![], 1_200, 8, "1,193 more ways"),
        (asked(), 7, 8, "way Answer7"),
        (asked(), 8, 8, "2 more ways"),
    ] {
        let has_asked = !asked.is_empty();
        let opened = same(with_ways(asked, many(ways)));
        let heard = heard(on_ways(&opened, Side::Head));
        assert_eq!(heard.len(), bands, "{ways}");
        assert_eq!(heard.last().unwrap(), last);
        if has_asked {
            assert_eq!(heard[0], "first, before it decides");
        }
        let said = said(on_ways(&opened, Side::Head), bands);
        assert_eq!(said[0], if has_asked { "first" } else { "Answer1" });
        let last = last.trim_start_matches("way ").trim_end_matches(" ways");
        assert_eq!(said.last().unwrap(), last);
    }
}

#[test]
fn the_eighth_band_says_that_something_in_them_changed() {
    let mut head = many(9);
    head[8].steps[0].text = text("another");
    head[2].leaves = CALL;
    let opened = changing(many(9), head);
    assert_matches_stored(on_ways(&opened, Side::Head), "nine-ways");
    for side in [Side::Base, Side::Head] {
        let shapes = shapes(&mut on_ways(&opened, side), PANE);
        let edge = line_around(&shapes, &ground(7, 8));
        assert_eq!(edge, Some((2.0, look::CHANGED_EDGE)));
        assert_eq!(
            heard(on_ways(&opened, side))[7],
            "2 more ways, something in them changed"
        );
        assert_eq!(
            said(on_ways(&opened, side), 8)[7],
            "2 more|something in them changed"
        );
    }
}

/// FU-0145: the step in way 9 begins to use the one in way 8, or the one in way 1.
#[test]
fn a_line_of_a_way_without_a_band_is_said_and_not_drawn() {
    let ways = |uses: &[u32], first: &[u32]| {
        let uses: Vec<_> = uses.iter().map(|it| from_step(*it)).collect();
        let first: Vec<_> = first.iter().map(|it| from_step(*it)).collect();
        let mut ways = many(9);
        ways[1].steps[0] = using("does2", &first);
        ways[8].steps[0] = using("does9", &uses);
        ways
    };
    // `first` is 1 and the decision 2, so the step of a way has its number and two.
    for uses in [&[10][..], &[3], &[1]] {
        let opened = changing(ways(&[], &[]), ways(uses, &[]));
        assert_eq!(
            heard(on_ways(&opened, Side::Head))[7],
            "2 more ways, something in them changed"
        );
        let mut hand = focused(in_step(&[2]), &opened, Side::Head);
        hand.clicks(middle_of(&[decision()], on_band((0, 8), 0, 1)));
        hand.waits();
        assert_eq!(words_below(&mut hand), "step does1");
        assert_eq!(used(hand.shapes()).len(), 0);
        // One floor out the decision says so.
        let items = items(with(&opened, Side::Head));
        let words = "decision decides, something in it changed";
        assert!(items.iter().any(|it| it.0 == words), "{items:?}");
    }
    // Between two bands there is a line.
    let opened = changing(ways(&[], &[]), ways(&[], &[3]));
    let mut hand = focused(in_step(&[2]), &opened, Side::Head);
    hand.clicks(middle_of(&[decision()], on_band((1, 8), 0, 1)));
    hand.waits();
    assert_eq!(words_below(&mut hand), "step does2, what it uses changed");
    let ends = [0, 1].map(|way| middle_of(&[decision()], on_band((way, 8), 0, 1)));
    let lines = used(hand.shapes());
    assert_eq!(lines.len(), 1);
    assert!(
        lines[0]
            .ends
            .iter()
            .zip(ends)
            .all(|(one, other)| one.distance(other) < 0.2),
        "{:?} {ends:?}",
        lines[0].ends
    );
}

/// Each way is a row of its own, so nothing leads from one to the next.
#[test]
fn arrows_stay_on_their_band() {
    let ways = vec![
        way("yes", None, vec![cube("a"), cube("b")]),
        way("no", None, vec![]),
        way("maybe", None, vec![cube("c")]),
        way("never", None, vec![cube("d"), cube("e"), cube("f")]),
    ];
    let opened = same(with_ways(vec![cube("asks"), cube("then")], ways));
    let shapes = shapes(&mut on_ways(&opened, Side::Head), PANE);
    let rows = shapes.windows(2).filter_map(|pair| {
        let [Shape::LineSegment { points, stroke }, Shape::Path(head)] = pair else {
            return None;
        };
        (head.points.len() == 3 && head.fill == stroke.color).then(|| points[0])
    });
    let on: Vec<_> = rows
        .filter_map(|at| {
            (0..5).find(|band| {
                let corners = ground(*band, 5);
                (corners[0].y..corners[2].y).contains(&at.y)
                    && (corners[3].x..corners[1].x).contains(&at.x)
            })
        })
        .collect();
    assert_eq!(on, [0, 1, 4, 4]);
}

// Going in and out.

#[test]
fn a_click_and_return_go_into_a_decision_and_escape_comes_out() {
    let mut hand = Hand::on(with(&whole_claims(), Side::Head), PANE);
    goes(&mut hand, middle(parts()[DECISION]));
    assert_eq!(*hand.zoom.camera(), in_step(&[1]));
    let words = "decision !ctx.token_scopes.allows(required), can end here";
    assert_eq!(words_below(&mut hand), words);
    hand.types(Key::Escape);
    hand.arrives();
    assert_eq!(*hand.zoom.camera(), on(&claims()));
    assert_eq!(words_below(&mut hand), words);
    hand.types(Key::Enter);
    hand.arrives();
    assert_eq!(*hand.zoom.camera(), in_step(&[1]));
}

/// By D-161 one without steps opens only if one of its ways changed.
#[test]
fn a_decision_without_anything_to_see_in_it_is_selected() {
    let ways = |leaves| vec![way("yes", CALL, vec![]), way("no", leaves, vec![])];
    let mut hand = focused(
        on(&claims()),
        &same(with_ways(vec![], ways(None))),
        Side::Head,
    );
    let decides = there(&[], decision(), &RHOMB);
    let middle = decides[0] + (decides[2] - decides[0]) / 2.0;
    hand.clicks(middle);
    assert!(!hand.zoom.is_moving());
    assert_eq!(words_below(&mut hand), "decision decides, can end here");
    let opened = changing(ways(None), ways(CALL));
    let mut hand = focused(on(&claims()), &opened, Side::Head);
    goes(&mut hand, middle);
    assert_eq!(
        said(hand.zoom, 2),
        ["yes|ends the call", "no|now ends the call"]
    );
}

/// The steps of all bands are numbered one after the other, those before the decision first.
#[test]
fn a_step_on_a_band_is_gone_into_as_any_other() {
    let ways = vec![
        way("yes", None, vec![cube("a")]),
        way(
            "no",
            None,
            vec![cube("b"), holding("each", vec![cube("c")])],
        ),
    ];
    let opened = same(with_ways(vec![cube("asks")], ways));
    let mut hand = focused(in_step(&[2]), &opened, Side::Head);
    let each = on_band((2, 3), 1, 2);
    goes(&mut hand, middle_of(&[decision()], each));
    assert_eq!(*hand.zoom.camera(), in_step(&[2, 4]));
    assert!(told(&hand).0.ends_with(" › decides › each"));
    let c = Place {
        x: 100.0 / 6.0 - 0.35 * 100.0 / 3.0,
        y: 30.0 - 0.21 * 100.0 / 3.0,
        width: 70.0 / 3.0,
        depth: 14.0,
        height: 7.0,
    };
    let top = there(&[decision(), each], c, &SQUARE);
    assert!(solid_at(hand.shapes(), &top).is_some());
    // Nothing of the bands reaches there.
    assert_eq!(told(&hand).1.len(), 1);
    let words = rows(hand.shapes()).into_iter().map(|row| row.text);
    assert_eq!(words.collect::<Vec<_>>(), ["c"]);
    hand.types(Key::Escape);
    hand.arrives();
    assert_eq!(*hand.zoom.camera(), in_step(&[2]));
    assert_eq!(words_below(&mut hand), "loop each");
}

/// As the ground of a Package does (D-150).
#[test]
fn a_band_is_paler_beside_a_step_that_opens() {
    let ways = vec![
        way("yes", None, vec![holding("each", vec![cube("c")])]),
        way("no", None, vec![cube("b")]),
    ];
    let opened = same(with_ways(vec![], ways));
    let each = on_band((0, 2), 0, 1);
    let around = within(&[decision(), each]);
    let of_decision = within(&[decision()]);
    let white = Color32::from_rgba_unmultiplied_const(0xFF, 0xFF, 0xFF, 0x18);
    let cube = Color32::from_rgb(0x68, 0x80, 0xA0);
    // By how much `each` is open then, and what that takes from what is beside it.
    for (size, open) in [(0.3, 0.0), (0.5, 0.352)] {
        let camera = Camera {
            size,
            ..in_step(&[2, 1])
        };
        let shapes = shapes(&mut at(camera, &opened, Side::Head), PANE);
        let mut screen = by_hand::in_front_of(&around, PANE);
        screen.enlarge(size);
        let b = by_hand::on_floor_of(&of_decision, on_band((1, 2), 0, 1), &SQUARE);
        let there = 1.0 - 0.7 * open;
        assert_eq!(
            solid_at(&shapes, &screen.top(&b)),
            Some(cube.gamma_multiply(there))
        );
        // The pane cuts both bands.
        let ground = white.gamma_multiply(there);
        let grounds = shapes
            .iter()
            .filter(|shape| matches!(shape, Shape::Path(path) if path.fill == ground));
        assert_eq!(grounds.count(), 2, "{size}");
        // Its words stay in the part of it that is seen, and are as pale.
        let answer = rows(&shapes).into_iter().find(|row| row.text == "yes");
        let answer = answer.unwrap();
        assert_eq!(answer.alpha, (255.0 * there).round() as u8, "{size}");
    }
}

/// The band goes out of the pane at each side, and its words stay in what is left of it.
#[test]
fn the_words_of_a_cut_band_stand_in_the_part_that_you_see() {
    let ways = vec![
        way("yes", CALL, vec![cube("does1")]),
        way("no", None, vec![cube("does2")]),
    ];
    let opened = same(with_ways(vec![], ways));
    let mut cut = 0;
    for x in [50.0, 40.0, 30.0, 20.0] {
        for y in [30.0, 20.0, 10.0] {
            let camera = Camera {
                x,
                y,
                size: 2.0,
                ..in_step(&[2])
            };
            let mut zoom = at(camera, &opened, Side::Head);
            let drawn = shapes(&mut zoom, PANE);
            let pane = Rect::from_min_size(Pos2::ZERO, PANE);
            let white = Color32::from_rgba_unmultiplied_const(0xFF, 0xFF, 0xFF, 0x18);
            let grounds = drawn.iter().filter_map(|shape| match shape {
                Shape::Path(path) if path.fill == white => Some(Rect::from_points(&path.points)),
                _ => None,
            });
            let grounds: Vec<_> = grounds.collect();
            for row in rows(&drawn) {
                if !["yes", "no"].contains(&row.text.as_str()) {
                    continue;
                }
                let seen = grounds.iter().map(|it| it.intersect(pane));
                let mut of_row = seen.filter(|it| it.contains_rect(row.at));
                assert!(of_row.next().is_some(), "{x} {y} {grounds:?} {}", row.at);
                cut += usize::from(grounds.iter().any(|it| !pane.contains_rect(*it)));
            }
        }
    }
    assert!(cut > 3, "{cut}");
}

// What is said.

#[test]
fn a_reader_hears_each_band_before_its_parts_and_the_arrows_pass_over_it() {
    let ways = vec![
        way("yes", CALL, vec![cube("a"), cube("b")]),
        way("no", None, vec![]),
        way("maybe", None, vec![cube("c")]),
    ];
    let opened = same(with_ways(vec![cube("asks")], ways));
    let all = bands(on_ways(&opened, Side::Head));
    let words: Vec<_> = all
        .iter()
        .map(|(words, _, before)| (words.as_str(), *before))
        .collect();
    assert_eq!(
        words,
        [
            ("first, before it decides", 0),
            ("way yes, ends the call", 1),
            ("way no, no steps", 3),
            ("way maybe", 3),
        ]
    );
    // Each is where it is drawn, with what is free around it.
    for (number, (_, place, _)) in all.iter().enumerate() {
        let drawn = Rect::from_points(&ground(number, 4));
        assert!(place.contains_rect(drawn) && place.expand(-8.0).width() < drawn.width());
    }
    let items = items(on_ways(&opened, Side::Head)).into_iter();
    let items: Vec<_> = items.map(|(words, ..)| words).collect();
    assert_eq!(items, ["step asks", "step a", "step b", "step c"]);
    let mut hand = focused(in_step(&[2]), &opened, Side::Head);
    hand.clicks(middle_of(&[decision()], on_band((0, 4), 0, 1)));
    for (key, words) in [
        (Key::ArrowDown, "step a"),
        (Key::ArrowRight, "step b"),
        (Key::ArrowDown, "step c"),
        (Key::ArrowUp, "step a"),
    ] {
        hand.types(key);
        assert_eq!(words_below(&mut hand), words);
    }
    let (_, pressable) = told(&hand);
    let a = pressable.iter().find(|it| it.1 == "step a").unwrap();
    let press = asks(a.0, egui::accesskit::Action::Click);
    hand.frame(vec![press]);
    hand.waits();
    assert_eq!(words_below(&mut hand), "step a");
}

/// Text from code is shown as it is written, and cut (D-95, D-120).
#[test]
fn a_long_answer_is_cut_and_marks_that_turn_text_are_named() {
    let long = "Some(value) if ".repeat(100);
    let ways = vec![
        way(&long, CALL, vec![cube("does1")]),
        way("a\u{202E}b", None, vec![]),
    ];
    let opened = same(with_ways(vec![], ways));
    let zoom = on_ways(&opened, Side::Head);
    let said = said(zoom, 2);
    assert!(
        said[0].replace('|', "").starts_with("Some(value) if Some("),
        "{said:?}"
    );
    assert!(said[0].ends_with("…|ends|the|call"), "{said:?}");
    assert!(
        !said[1].contains('\u{202E}') && said[1].contains("202E"),
        "{said:?}"
    );
    let heard = heard(on_ways(&opened, Side::Head));
    assert!(
        heard[0].chars().count() < 250 && heard[0].ends_with("…, ends the call"),
        "{heard:?}"
    );
    assert!(!heard[1].contains('\u{202E}'));
}

/// As the name of a step does.
#[test]
fn a_row_of_an_answer_ends_where_code_has_a_word_end() {
    let ways = vec![
        way("Closed::ByReviewerOrAuthor", None, vec![cube("does1")]),
        way("Open(Reviewed)", None, vec![cube("does2")]),
    ];
    let opened = same(with_ways(vec![], ways));
    let rows = said(on_ways(&opened, Side::Head), 2);
    assert_eq!(rows, ["Closed::By|ReviewerOr|Author", "Open(|Reviewed)"]);
}

/// In a small pane the answer stays longest, and nothing is written over a step.
#[test]
fn what_a_band_is_for_goes_before_what_else_it_says() {
    let ways = |leaves| {
        let mut ways = many(8);
        ways[2].leaves = leaves;
        ways
    };
    let opened = changing(ways(None), ways(CALL));
    let all = said(on_ways(&opened, Side::Head), 8);
    let expected: Vec<_> = (1..=8).map(|it| format!("Answer{it}")).collect();
    assert_eq!(all, expected);
    // Nearer there is room for both.
    let camera = Camera {
        size: 1.8,
        x: 20.0,
        y: 18.0,
        ..in_step(&[2])
    };
    let shapes = shapes(&mut at(camera, &opened, Side::Head), PANE);
    let words: Vec<_> = rows(&shapes).into_iter().map(|it| it.text).collect();
    assert!(words.contains(&"now ends the call".to_owned()), "{words:?}");
}

/// It is in smaller letters or not there at all before a word is broken.
#[test]
fn what_else_a_band_says_has_whole_words() {
    let opened = same(with_ways(
        vec![],
        vec![way("yes", CALL, vec![cube("does1")])],
    ));
    let mut seen = BTreeSet::new();
    for width in 300..500 {
        let pane = vec2(width as f32, 600.0);
        let shapes = shapes(&mut on_ways(&opened, Side::Head), pane);
        let rows = rows(&shapes).into_iter().map(|row| row.text);
        let is_said = |it: &String| it.trim() != "yes" && !it.starts_with("does");
        let rows: Vec<_> = rows.filter(is_said).collect();
        for word in rows.iter().flat_map(|row| row.split_whitespace()) {
            assert!(["ends", "the", "call"].contains(&word), "{width}: {rows:?}");
        }
        seen.insert(rows.len());
    }
    assert_eq!(seen, [0, 3].into());
}

#[test]
fn the_design_page_has_the_words_of_the_bands() {
    for words in [
        "`first`",
        "`ends the call`",
        "`now ends the call`",
        "`no longer ends the call`",
        "`no steps`",
        "`3 more`",
        "`something in them changed`",
        "`way yes, ends the call`",
        "`first, before it decides`",
    ] {
        assert!(PAGE.contains(words), "{words}");
    }
}

/// By D-184, for both versions if they are the same, and for the one that is shown if not.
#[test]
fn a_way_says_what_it_leaves() {
    let all = [
        (Leaves::Call, "ends the call"),
        (Leaves::Callback, "ends this callback"),
        (Leaves::Round, "goes on with the next round"),
        (Leaves::Loop, "leaves the loop"),
        (Leaves::Switch, "leaves the switch"),
        (Leaves::Block, "leaves this block"),
        (Leaves::Catch, "goes to the catch"),
    ];
    let ways = |leaves| vec![way("yes", leaves, vec![]), way("no", None, vec![])];
    let hears = |base, head, side| {
        let opened = changing(ways(base), ways(head));
        heard(on_ways(&opened, side)).swap_remove(0)
    };
    for (at, (leaves, words)) in all.into_iter().enumerate() {
        assert!(PAGE.contains(&format!("`{words}`")), "{words}");
        let (other, others) = all[(at + 1) % all.len()];
        let (it, other) = (Some(leaves), Some(other));
        for (base, head, before, after) in [
            (
                it,
                other,
                format!("{words}, changed"),
                format!("now {others}, changed"),
            ),
            (
                it,
                None,
                format!("{words}, changed"),
                format!("no longer {words}, changed"),
            ),
            (
                None,
                it,
                "no steps, changed".to_owned(),
                format!("now {words}, changed"),
            ),
        ] {
            assert_eq!(hears(base, head, Side::Base), format!("way yes, {before}"));
            assert_eq!(hears(base, head, Side::Head), format!("way yes, {after}"));
        }
        // Another way changed, so that the decision opens.
        let two = || with_ways(vec![], vec![way("yes", it, vec![cube("does1")])]);
        let opened = same(two());
        for side in [Side::Base, Side::Head] {
            assert_eq!(
                heard(on_ways(&opened, side))[0],
                format!("way yes, {words}")
            );
        }
        // One that only one version has says it in the other too.
        let without = vec![way("no", None, vec![])];
        let went = changing(ways(it), without.clone());
        let came = changing(without, ways(it));
        for (opened, ends) in [(went, "removed"), (came, "new")] {
            for side in [Side::Base, Side::Head] {
                let told = heard(on_ways(&opened, side));
                let told = told.iter().find(|it| it.starts_with("way yes")).unwrap();
                let words = format!("way yes, {words}, {ends}");
                assert!(told.starts_with(&words), "{told}");
            }
        }
    }
}

/// The pointer over a band is over the floor.
#[test]
fn a_click_on_a_band_selects_nothing() {
    let opened = same(with_ways(vec![], many(2)));
    let mut hand = focused(in_step(&[2]), &opened, Side::Head);
    let corners = ground(1, 2);
    let at = corners[2] - egui::vec2(30.0, 10.0);
    hand.frame(vec![Event::PointerMoved(at)]);
    hand.clicks(at);
    assert!(!hand.zoom.is_moving());
    assert_eq!(words_below(&mut hand), "decision decides");
}

/// Eight steps in one of four bands, in two rows. The last stands in front of the first, which is
/// this one, and reaches over its front.
fn behind_another(step: InnerStep) -> InnerStep {
    let mut ways = many(4);
    let mut row = vec![step];
    row.extend((1..=6).map(|number| cube(&format!("beside{number}"))));
    row.push(cube("in front"));
    ways[1].steps = row;
    deciding(vec![], ways)
}

/// Where these two stand.
const TWO_ROWS: [Place; 2] = {
    let width = 0.7 * 86.0 / 7.0;
    let depth = 0.6 * width;
    let x = 14.0 + 43.0 / 7.0 - width / 2.0;
    [
        Place {
            x,
            y: 18.75 - depth / 2.0,
            width,
            depth,
            height: 0.3 * width,
        },
        Place {
            x,
            y: 26.25 - depth / 2.0,
            width,
            depth,
            height: 0.3 * width,
        },
    ]
};

/// A step in front of the one you are in would lie over what you see there.
#[test]
fn what_stands_in_front_of_the_step_you_are_in_does_not_cover_it() {
    let opened = same(of(vec![
        cube("first"),
        behind_another(holding("each", vec![cube("c")])),
        cube("last"),
    ]));
    let [each, front] = TWO_ROWS;
    let around = within(&[decision(), each]);
    let front = by_hand::on_floor_of(&within(&[decision()]), front, &SQUARE);
    for (size, is_seen) in [(1.0, true), (4.0, false)] {
        // Towards the front of the floor in it. At the larger size that floor fills the pane.
        let camera = Camera {
            size,
            y: 40.0,
            ..in_step(&[2, 2])
        };
        let shapes = shapes(&mut at(camera, &opened, Side::Head), PANE);
        let mut screen = by_hand::in_front_of(&around, PANE);
        screen.enlarge(size);
        // That is 10 units of it in front of its middle.
        let front_by = 10.0 * 0.97 * 0.94 * PANE.x / 112.0 * size as f32;
        let mut top = screen.top(&front);
        for corner in &mut top {
            *corner += vec2(0.2 * front_by, -0.8 * front_by);
        }
        let is_in_pane = Rect::from_points(&top).intersects(Rect::from_min_size(Pos2::ZERO, PANE));
        assert!(is_in_pane);
        assert_eq!(solid_at(&shapes, &top).is_some(), is_seen, "{size}");
    }
}

/// As far down as steps go, by way of such a band each time.
#[test]
fn nothing_far_away_is_drawn_deep_in_bands() {
    let step = (2..=DEEPEST).fold(cube("end"), |inside, _| behind_another(inside));
    let opened = same(of(vec![cube("first"), behind_another(step), cube("last")]));
    let end = in_step(&[2; DEEPEST]);
    for (x, y, size) in [
        (50.0, 30.0, 1.0),
        (50.0, 59.0, 1.2),
        (3.0, 59.0, 3.0),
        (97.0, 1.0, 3.0),
    ] {
        let camera = Camera {
            x,
            y,
            size,
            ..end.clone()
        };
        assert_all_near(&focused(camera, &opened, Side::Head));
    }
    let mut hand = focused(end, &opened, Side::Head);
    hand.types(Key::Num0);
    while hand.zoom.is_moving() {
        hand.waits();
        assert_all_near(&hand);
    }
}

/// The first ways have no steps, and the only step is on one that has no band of its own.
#[test]
fn bands_without_a_step_still_say_what_they_are_for() {
    let mut ways: Vec<_> = (1..=8).map(|_| way("no", None, vec![])).collect();
    ways.push(way("yes", None, vec![cube("does")]));
    let opened = same(with_ways(vec![], ways));
    let mut expected = vec!["way no, no steps"; 7];
    expected.push("2 more ways");
    assert_eq!(heard(on_ways(&opened, Side::Head)), expected);
    // Nor is it said or written over them that nothing is there.
    assert_eq!(texts(on_ways(&opened, Side::Head)).len(), 1);
    let rows = rows(&shapes(&mut on_ways(&opened, Side::Head), PANE))
        .into_iter()
        .map(|row| row.text);
    let others: Vec<_> = rows
        .filter(|it| !["no", "no steps", "2 more"].contains(&it.as_str()))
        .collect();
    assert_eq!(others, [""; 0]);
}

/// With ever less room: the name at the ends of its words, then without what else is said, and then
/// cut.
#[test]
fn an_answer_has_less_and_less_said_where_there_is_less_room() {
    for (count, width, expected) in [
        (4, 980, "Closed::ByReviewer|OrAuthor|ends the call"),
        (6, 580, "Closed::ByRevi…|ends the call"),
        (4, 560, "Closed::By|ReviewerOr|Author"),
        (8, 500, "Closed::By…"),
    ] {
        let mut ways = many(count);
        ways[0] = way("Closed::ByReviewerOrAuthor", CALL, vec![cube("does1")]);
        let opened = same(with_ways(vec![], ways));
        let height = if width == 980 { 440.0 } else { 300.0 };
        let shapes = shapes(
            &mut on_ways(&opened, Side::Head),
            vec2(width as f32, height),
        );
        let rows = rows(&shapes).into_iter().map(|row| row.text);
        let of_first = rows.filter(|it| !it.starts_with("does") && !it.starts_with("Ans"));
        let of_first: Vec<_> = of_first.collect();
        assert_eq!(of_first.join("|"), expected, "{count} {width}");
    }
}

/// A decision that begins to open has no words on its bands yet. A name behind it that may stand
/// over it, since it has nothing to do with the followed value, keeps all of its rows.
#[test]
fn words_of_a_band_that_are_not_there_yet_take_no_room() {
    let long = "a name that goes on and on over all of its rows, and then still further than \
                anybody would ever want to read in one go on a map, because it was written by a \
                machine that had no reason at all to stop";
    let behind = InnerStep {
        bound_to: Some(text("something")),
        may_leave: CALL,
        ..cube(long)
    };
    let ways = vec![
        way("Answer0", None, vec![]),
        way("Answer1", None, vec![cube("z")]),
    ];
    let outer = vec![
        way("way0", None, vec![behind]),
        way("way1", None, vec![deciding(vec![], ways)]),
        way("way2", None, vec![cube("last")]),
    ];
    let camera = Camera {
        x: 24.0,
        y: 12.0,
        size: 2.3,
        ..in_step(&[2])
    };
    let mut zoom = at(camera, &same(with_ways(vec![], outer)), Side::Head);
    zoom.follow(super::followed::following(&[&[2, 2]]));
    let rows = rows(&shapes(&mut zoom, PANE));
    assert!(rows.iter().any(|row| row.text == "something"));
}
