//! Into a step with steps, and out again (D-177).

use std::num::NonZeroU32;

use core_rules::inside::{
    InnerNumber, InnerStep, Inside, InsideParts, NotOpened, Sides, Source, Symbol,
};
use egui::{Event, Key, MouseWheelSource};
use service::api::inside::{InnerPath, OpenedFunction};
use service::world::Place;

use super::below::{SIZE, below};
use super::hand::{Hand, wheel};
use super::in_and_out::{COUNTERPOINT, calls, claims};
use super::inside::{
    HEXAGON, SQUARE, function, in_row, line_around, made, near, opened, outline_of, same, solid_at,
    whole, with, words_on,
};
use super::insides::{from_step, generated_lines, step, text};
use super::selecting::selects;
use super::told::{PAGE, items};
use super::uses::{DECISION, FILTER, middle, parts, used, whole_claims};
use super::way::{asks, buttons, told};
use super::*;

const NOT_CODE: &str =
    "The steps in this version can't be shown. Orrery can't make sense of this function's code.";

/// A step in there, by its numbers.
fn path(numbers: &[u32]) -> InnerPath {
    let numbers = numbers.iter().map(|it| NonZeroU32::new(*it).unwrap());
    InnerPath::new(numbers.collect()).unwrap()
}

/// In front of the floor in this step.
fn in_step(numbers: &[u32]) -> Camera {
    Camera {
        step: Some(path(numbers)),
        ..on(&claims())
    }
}

/// The map with this inside the Function, seen from here.
fn at(camera: Camera, opened: &OpenedFunction, side: Side) -> Zoom {
    let mut zoom = with(opened, side);
    zoom.look_from(camera);
    zoom
}

/// A Function with these steps, numbered as they come, and an output.
fn of(steps: Vec<InnerStep>) -> InsideParts {
    fn number(steps: &mut [InnerStep], next: &mut u32) {
        for step in steps {
            step.number = InnerNumber::new(*next).unwrap();
            *next += 1;
            number(&mut step.inside, next);
            for way in &mut step.ways {
                number(&mut way.steps, next);
            }
        }
    }
    let mut parts = InsideParts {
        steps,
        ..made(0, &[], true)
    };
    number(&mut parts.steps, &mut 1);
    parts
}

fn cube(name: &str) -> InnerStep {
    step(1, Symbol::Cube, name, 1)
}

fn using(name: &str, from: &[Source]) -> InnerStep {
    InnerStep {
        uses: from.iter().copied().collect(),
        ..cube(name)
    }
}

fn holding(name: &str, inside: Vec<InnerStep>) -> InnerStep {
    InnerStep {
        inside,
        ..step(1, HEXAGON, name, 1)
    }
}

/// `first`, then `each` with `a`, `every` and `z` in it, in which are `b` and `c`, and `last`.
fn nested() -> InsideParts {
    let every = holding("every", vec![cube("b"), cube("c")]);
    of(vec![
        cube("first"),
        holding("each", vec![cube("a"), every, cube("z")]),
        cube("last"),
    ])
}

/// Steps in steps, so many floors deep below the Function's own, the last of them with `end` on it.
fn deep(floors: usize) -> OpenedFunction {
    let step = (1..=floors).rev().fold(cube("end"), |inside, floor| {
        holding(&format!("step{floor}"), vec![inside])
    });
    same(of(vec![step]))
}

/// The step at this place in a row of so many, on a floor without sheets.
fn on_step(at: usize, of: usize) -> Place {
    let cell = 100.0 / of.max(3) as f64;
    let width = 0.7 * cell;
    Place {
        x: (at as f64 + 0.5) * cell - width / 2.0,
        y: 30.0 - 0.3 * width,
        width,
        depth: 0.6 * width,
        height: 0.3 * width,
    }
}

/// These places, each on the floor in the one before, as a solid on the System's floor.
fn within(places: &[Place]) -> Solid {
    let (function, _) = function(&on(&claims()));
    places.iter().fold(function, |around, place| {
        by_hand::on_floor_of(&around, *place, &SQUARE)
    })
}

/// Where the parts of the innermost of these are in front of it.
fn there(places: &[Place], part: Place, outline: &[[f64; 2]]) -> Vec<Pos2> {
    let around = within(places);
    let solid = by_hand::on_floor_of(&around, part, outline);
    by_hand::in_front_of(&around, PANE).top(&solid)
}

fn middle_of(places: &[Place], part: Place) -> Pos2 {
    let top = there(places, part, &SQUARE);
    top[0] + (top[2] - top[0]) / 2.0
}

fn on_nested(side: Side) -> Hand {
    Hand::on(with(&same(nested()), side), PANE)
}

/// The map in front of this with the focus on it and nothing selected.
fn focused(camera: Camera, opened: &OpenedFunction, side: Side) -> Hand {
    let mut hand = Hand::on(with(opened, side), PANE);
    hand.clicks_for_focus(pos2(3.0, 3.0));
    hand.zoom.look_from(camera);
    hand.waits();
    assert_eq!(hand.zoom.selected(), None);
    hand
}

/// Clicks here and is where that leads.
fn goes(hand: &mut Hand, at: Pos2) -> Pressed {
    let pressed = hand.clicks_alone(at);
    assert!(hand.zoom.is_moving());
    hand.arrives();
    pressed
}

fn words_below(hand: &mut Hand) -> String {
    below(&mut hand.zoom, SIZE).words
}

const EACH: usize = 1;

#[test]
fn a_click_goes_into_a_step_with_steps_and_each_of_them_has_its_place() {
    let mut hand = on_nested(Side::Head);
    // The window hears nothing, since you are in the same Function.
    assert_eq!(
        goes(&mut hand, middle(in_row(EACH, 3, false))),
        Pressed::default()
    );
    assert_eq!(*hand.zoom.camera(), in_step(&[2]));
    let each = in_row(EACH, 3, false);
    for (at, symbol) in [Symbol::Cube, HEXAGON, Symbol::Cube]
        .into_iter()
        .enumerate()
    {
        let place = on_step(at, 3);
        let top = there(&[each], place, &outline_of(symbol));
        assert!(solid_at(hand.shapes(), &top).is_some(), "{at}");
    }
    goes(&mut hand, middle_of(&[each], on_step(1, 3)));
    assert_eq!(*hand.zoom.camera(), in_step(&[2, 2]));
    let place = on_step(1, 2);
    let top = there(&[each, on_step(1, 3)], place, &SQUARE);
    assert!(solid_at(hand.shapes(), &top).is_some());
}

/// One without steps is selected instead, and so is a decision, whose ways can't be drawn yet.
#[test]
fn return_goes_into_the_selected_step_if_it_has_steps() {
    let mut hand = on_nested(Side::Head);
    hand.clicks_for_focus(middle(in_row(0, 3, false)));
    assert_eq!(hand.types(Key::Enter), Pressed::default());
    assert!(!hand.zoom.is_moving());
    hand.types(Key::ArrowRight);
    assert_eq!(hand.types(Key::Enter), Pressed::default());
    hand.arrives();
    assert_eq!(*hand.zoom.camera(), in_step(&[2]));
    // The arrows are for the floor you are on.
    hand.types(Key::ArrowRight);
    assert_eq!(words_below(&mut hand), "loop every");

    let mut hand = Hand::on(with(&whole_claims(), Side::Head), PANE);
    hand.clicks_for_focus(middle(parts()[DECISION]));
    assert!(!hand.zoom.is_moving());
    hand.types(Key::Enter);
    assert!(!hand.zoom.is_moving());
}

#[test]
fn escape_goes_out_one_floor_and_selects_what_you_came_out_of() {
    let opened = same(of(vec![holding(
        "one",
        vec![holding("two", vec![holding("three", vec![cube("end")])])],
    )]));
    let mut hand = focused(on(&claims()), &opened, Side::Head);
    hand.zoom.look_from(in_step(&[1, 1, 1]));
    hand.waits();
    assert_eq!(words_below(&mut hand), "loop three");
    for (camera, words) in [
        (in_step(&[1, 1]), "loop three"),
        (in_step(&[1]), "loop two"),
        (on(&claims()), "loop one"),
    ] {
        assert_eq!(hand.types(Key::Escape), Pressed::default());
        hand.arrives();
        assert_eq!(*hand.zoom.camera(), camera);
        assert_eq!(words_below(&mut hand), words);
        // Return goes back.
        hand.types(Key::Enter);
        hand.arrives();
        assert_ne!(*hand.zoom.camera(), camera);
        hand.types(Key::Escape);
        hand.arrives();
        // Nothing is selected before the next one.
        hand.clicks_alone(pos2(3.0, 3.0));
        hand.zoom.look_from(camera);
        hand.waits();
    }
    let pressed = hand.types(Key::Escape);
    assert_eq!(
        (pressed.gone_into, pressed.is_out),
        (Some(id(&calls())), true)
    );
    assert_eq!(pressed.selected, Some(id(&claims())));
}

/// Two quick ones go out two floors, as everywhere.
#[test]
fn a_second_escape_goes_on_from_where_the_first_one_goes() {
    let mut hand = focused(on(&claims()), &deep(3), Side::Head);
    hand.zoom.look_from(in_step(&[1, 1, 1]));
    hand.waits();
    hand.types(Key::Escape);
    hand.types(Key::Escape);
    hand.arrives();
    assert_eq!(*hand.zoom.camera(), in_step(&[1]));
}

/// As with a File beside the one you are in.
#[test]
fn a_click_on_a_part_of_another_floor_goes_to_that_floor() {
    let mut hand = on_nested(Side::Head);
    // So far out that the first step of the Function is in the pane beside the one you are in.
    let camera = Camera {
        size: 0.6,
        ..in_step(&[2])
    };
    hand.zoom.look_from(camera.clone());
    hand.waits();
    let within = within(&[in_row(EACH, 3, false)]);
    let (function, _) = function(&on(&claims()));
    let first = by_hand::on_floor_of(&function, in_row(0, 3, false), &SQUARE);
    let mut screen = by_hand::in_front_of(&within, PANE);
    screen.enlarge(0.6);
    let top = screen.top(&first);
    let at = top[1] + (top[3] - top[1]) * 0.1;
    assert!(Rect::from_min_size(Pos2::ZERO, PANE).contains(at), "{at:?}");
    goes(&mut hand, at);
    assert_eq!(*hand.zoom.camera(), on(&claims()));
}

/// Until it is half open you see its solid, and then its floor, as with a thing (D-150).
#[test]
fn the_wheel_goes_in_and_out_at_half_open() {
    let mut hand = on_nested(Side::Head);
    let at = (PANE / 2.0).to_pos2();
    hand.frame(vec![Event::PointerMoved(at)]);
    let mut size = 0.3 * 72.0 / 3.0 * 0.7 / 30.0;
    let mut was_in = false;
    for _ in 0..80 {
        let roll = egui::vec2(0.0, 10.0);
        hand.frame(vec![wheel(MouseWheelSource::Wheel, roll)]);
        hand.waits();
        let camera = hand.zoom.camera();
        let is_in = camera.step.is_some();
        assert!(is_in || !was_in);
        size = if is_in {
            camera.size
        } else {
            camera.size * 0.168 / 0.97
        };
        assert_eq!(is_in, camera.size > 0.54 && is_in);
        was_in = is_in;
    }
    assert!(was_in, "{size}");
    assert_eq!(hand.zoom.camera().step, Some(path(&[2, 2])));
}

#[test]
fn on_the_way_every_floor_around_opens_before_the_one_in_it() {
    let mut hand = focused(on("system:"), &deep(2), Side::Head);
    let ids = [COUNTERPOINT.to_owned(), calls(), claims()];
    let mut ways = vec![vec![]];
    for thing in ids {
        hand.zoom.go_into(&id(&thing));
        while hand.zoom.is_moving() {
            hand.waits();
        }
    }
    for _ in 0..2 {
        hand.types(Key::ArrowRight);
        hand.types(Key::Enter);
        while hand.zoom.is_moving() {
            hand.waits();
            let camera = hand.zoom.camera();
            let numbers = camera.step.as_ref();
            let numbers = numbers.map_or(vec![], |step| step.numbers().to_vec());
            if ways.last() != Some(&numbers) {
                ways.push(numbers);
            }
        }
    }
    let one = NonZeroU32::MIN;
    assert_eq!(ways, [vec![], vec![one], vec![one, one]]);
}

/// The arrows and what else stands on the floor get out of the way of what opens.
#[test]
fn what_stands_beside_an_open_step_is_paler() {
    let beside = |size: f64| {
        let camera = Camera {
            size,
            ..in_step(&[2])
        };
        let mut zoom = at(camera, &same(nested()), Side::Head);
        let shapes = shapes(&mut zoom, PANE);
        let around = within(&[in_row(EACH, 3, false)]);
        let (function, _) = function(&on(&claims()));
        let first = by_hand::on_floor_of(&function, in_row(0, 3, false), &SQUARE);
        let mut screen = by_hand::in_front_of(&around, PANE);
        screen.enlarge(size);
        solid_at(&shapes, &screen.top(&first))
    };
    let whole = Color32::from_rgb(0x68, 0x80, 0xA0);
    assert_eq!(beside(0.3), Some(whole));
    // Then it is open by 0.352, and what is beside it loses 0.7 of that.
    assert_eq!(beside(0.5), Some(whole.gamma_multiply(1.0 - 0.7 * 0.352)));
}

/// `last` uses what `b` gives, two floors in, and `c` what `first` gives.
#[test]
fn a_line_from_outside_the_floor_is_said_and_not_drawn() {
    let of = |uses: &[Source], last: &[Source]| {
        let each = holding(
            "each",
            vec![cube("a"), using("b", &[from_step(3)]), using("c", uses)],
        );
        of(vec![cube("first"), each, using("last", last)])
    };
    let opened = whole(of(&[], &[]), of(&[from_step(1)], &[from_step(4)]));
    let mut hand = Hand::on(at(in_step(&[2]), &opened, Side::Head), PANE);
    let each = in_row(EACH, 3, false);
    hand.clicks(middle_of(&[each], on_step(2, 3)));
    hand.waits();
    assert_eq!(words_below(&mut hand), "step c, what it uses changed");
    assert_eq!(used(hand.shapes()).len(), 0);
    // Between two parts of the floor there is one.
    hand.clicks(middle_of(&[each], on_step(1, 3)));
    hand.waits();
    let lines = used(hand.shapes());
    let ends = [on_step(0, 3), on_step(1, 3)].map(|it| middle_of(&[each], it));
    assert_eq!(lines.len(), 1);
    // They start and end at the middle of the tops.
    let is_it = lines[0]
        .ends
        .iter()
        .zip(ends)
        .all(|(one, other)| near(*one, other) || (one.x - other.x).abs() < 0.1);
    assert!(is_it, "{:?} {ends:?}", lines[0].ends);
}

#[test]
fn a_change_deep_inside_is_seen_on_each_floor_down_to_it() {
    let mut head = nested();
    head.steps[1].inside[1].inside[0].text = text("another");
    let opened = whole(nested(), head);
    let heard = |camera: Camera| {
        let items = items(at(camera, &opened, Side::Head)).into_iter();
        items.map(|(words, ..)| words).collect::<Vec<_>>()
    };
    let on_function = heard(on(&claims()));
    assert_eq!(
        on_function[..3],
        [
            "step first",
            "loop each, something in it changed",
            "step last"
        ]
    );
    let in_each = heard(in_step(&[2]));
    assert_eq!(
        in_each,
        ["step a", "loop every, something in it changed", "step z"]
    );
    assert_eq!(heard(in_step(&[2, 2])), ["step b, changed", "step c"]);
}

// Where you are.

#[test]
fn the_row_the_reader_and_the_words_below_say_which_step_you_are_in() {
    let mut inside = nested();
    inside.steps[1].bound_to = Some(text("all"));
    let zoom = at(in_step(&[2, 2]), &same(inside), Side::Head);
    let mut hand = Hand::on(zoom, vec2(900.0, 600.0));
    hand.has_way = true;
    hand.waits();
    let names: Vec<_> = buttons(&hand).into_iter().map(|(name, ..)| name).collect();
    let way = [
        "Polyphony",
        "Counterpoint",
        "calls.rs",
        "claims_for_routed",
        "all = each",
        "every",
    ];
    assert_eq!(names[..6], way);
    assert_eq!(told(&hand).0, format!("You are in {}", way.join(" › ")));
    assert_eq!(words_below(&mut hand), "loop every");
    for (at, camera) in [(4, in_step(&[2])), (3, on(&claims()))] {
        hand.zoom.look_from(in_step(&[2, 2]));
        hand.waits();
        let place = buttons(&hand)[at].1;
        assert_eq!(goes(&mut hand, place.center()), Pressed::default());
        assert_eq!(*hand.zoom.camera(), camera);
    }
}

/// Both versions have the same floors, and what one lacks is dashed there.
#[test]
fn in_a_step_that_a_version_lacks_nothing_moves() {
    let without = of(vec![cube("first"), cube("last")]);
    let mut hand = focused(in_step(&[2, 2]), &whole(without, nested()), Side::Head);
    let top = there(
        &[in_row(EACH, 3, false), on_step(1, 3)],
        on_step(0, 2),
        &SQUARE,
    );
    assert!(solid_at(hand.shapes(), &top).is_some());
    assert!(!told(&hand).0.contains("not in this version"));
    hand.types(Key::B);
    hand.waits();
    assert_eq!(*hand.zoom.camera(), in_step(&[2, 2]));
    assert_eq!(solid_at(hand.shapes(), &top), None);
    assert!(has_dashes_at(hand.shapes(), &top));
    assert!(
        told(&hand)
            .0
            .ends_with(" › each › every, not in this version")
    );
}

/// There is no floor of a step then, so you are in the Function at once.
#[test]
fn before_a_version_that_cannot_be_shown_you_are_in_front_of_the_function() {
    let base = NotOpened::NotUnderstood;
    let head = Inside::new(generated_lines(), nested()).unwrap();
    let opened = OpenedFunction::InPart {
        inside: opened(Sides::Head(head)),
        missing: Side::Base,
        reason: base,
    };
    // In a step, with something selected there, and on the way from one floor to another.
    for is_under_way in [false, true] {
        let mut hand = focused(in_step(&[2, 2]), &opened, Side::Head);
        if is_under_way {
            hand.types(Key::Escape);
            hand.waits();
            assert!(hand.zoom.is_moving());
        }
        hand.types(Key::B);
        assert_eq!(*hand.zoom.camera(), on(&claims()));
        assert!(!hand.zoom.is_moving());
        hand.waits();
        assert!(told(&hand).0.ends_with(" › claims_for_routed"));
        assert!(told(&hand).1.is_empty());
        let words = empty::lines(hand.shapes()).into_iter().map(|it| it.text);
        assert_eq!(words.collect::<Vec<_>>(), [NOT_CODE]);
        // And there you still are with the version that has them.
        hand.types(Key::B);
        hand.waits();
        assert_eq!(*hand.zoom.camera(), on(&claims()));
        assert_eq!(told(&hand).1.len(), 4);
        hand.types(Key::B);
        let pressed = hand.types(Key::Escape);
        assert_eq!(pressed.gone_into, Some(id(&calls())));
    }
    // On the way out of the Function you go on from there.
    let mut hand = Hand::on(at(in_step(&[2, 2]), &opened, Side::Head), PANE);
    hand.zoom.go_into(&id(&calls()));
    hand.waits();
    hand.zoom.show_side(Side::Base);
    assert_eq!(*hand.zoom.camera(), on(&claims()));
    assert!(hand.zoom.is_moving());
    while hand.zoom.is_moving() {
        hand.waits();
        assert_eq!(hand.zoom.camera().step, None);
    }
    assert_eq!(*hand.zoom.camera(), on(&calls()));
}

/// The answer can change while you are in there, as when the same Function is read again.
#[test]
fn if_the_step_you_are_in_is_gone_you_are_in_front_of_the_function() {
    let mut zoom = at(in_step(&[2, 2]), &same(nested()), Side::Head);
    zoom.show_inside(read(&id(&claims()), &same(nested())));
    assert_eq!(*zoom.camera(), in_step(&[2, 2]));
    zoom.show_inside(read(&id(&claims()), &same(of(vec![cube("first")]))));
    assert_eq!(*zoom.camera(), on(&claims()));
}

/// What the World or the Function lacks, and what has nothing in it.
#[test]
fn a_step_without_a_floor_is_not_looked_into() {
    let mut zoom = at(on(&claims()), &same(nested()), Side::Head);
    for numbers in [&[1][..], &[4], &[2, 1], &[2, 2, 1]] {
        zoom.look_from(in_step(numbers));
        assert_eq!(*zoom.camera(), on(&claims()), "{numbers:?}");
    }
    zoom.look_from(Camera {
        step: Some(path(&[1])),
        ..on(&calls())
    });
    assert_eq!(*zoom.camera(), on(&claims()));
}

// Deep floors.

const DEEPEST: usize = 31;

fn at_the_end() -> Camera {
    in_step(&[1; DEEPEST])
}

/// All numbers that are drawn or told.
fn assert_all_near(hand: &Hand) {
    let pane = Rect::from_min_size(Pos2::ZERO, hand.pane).expand(2_000.0);
    let mut points = vec![];
    for shape in hand.shapes() {
        match shape {
            Shape::Mesh(mesh) => points.extend(mesh.vertices.iter().map(|it| it.pos)),
            Shape::Path(path) => points.extend(&path.points),
            Shape::LineSegment { points: ends, .. } => points.extend(ends),
            _ => {
                let rect = shape.visual_bounding_rect();
                if rect.is_positive() {
                    points.extend([rect.min, rect.max]);
                }
            }
        }
    }
    for point in points {
        assert!(pane.contains(point), "{point:?}");
    }
}

#[test]
fn the_deepest_floor_is_exact_and_nothing_far_away_is_drawn() {
    let opened = deep(DEEPEST);
    let hand = Hand::on(at(at_the_end(), &opened, Side::Head), PANE);
    assert_all_near(&hand);
    // As in the first step: its floor, and what stands on it.
    let first = in_row(0, 1, false);
    let end = there(&[first], on_step(0, 1), &SQUARE);
    assert!(solid_at(hand.shapes(), &end).is_some());
    let around = within(&[first]);
    let ground: Vec<_> = around.with_all_corners().outline;
    let screen = by_hand::in_front_of(&around, PANE);
    let ground: Vec<_> = ground
        .iter()
        .map(|corner| screen.at(*corner, 0.0))
        .collect();
    assert!(line_around(hand.shapes(), &ground).is_some());
}

#[test]
fn you_can_go_to_the_deepest_floor_and_out_again() {
    let mut hand = focused(on(&claims()), &deep(DEEPEST), Side::Head);
    hand.zoom.reduce_motion(true);
    for floor in 1..=DEEPEST {
        hand.types(Key::ArrowRight);
        assert_eq!(words_below(&mut hand), format!("loop step{floor}"));
        hand.types(Key::Enter);
        hand.arrives();
        assert_eq!(*hand.zoom.camera(), in_step(&vec![1; floor]));
        assert_all_near(&hand);
    }
    for floor in (1..DEEPEST).rev() {
        hand.types(Key::Escape);
        hand.arrives();
        assert_eq!(*hand.zoom.camera(), in_step(&vec![1; floor]));
    }
}

/// Out to the System and in again in one move each, at every moment of which something is there.
#[test]
fn one_move_leads_from_the_deepest_floor_to_the_system() {
    let mut hand = focused(at_the_end(), &deep(DEEPEST), Side::Head);
    assert_eq!(hand.types(Key::Num0).gone_into, Some(BlockId::system()));
    while hand.zoom.is_moving() {
        hand.waits();
        assert_all_near(&hand);
        assert!(meshes(hand.shapes()).count() > 0);
    }
    assert_eq!(*hand.zoom.camera(), on("system:"));
}

/// A drag and the wheel leave you on a floor that you see.
#[test]
fn the_hand_moves_the_deepest_floor_as_any_other() {
    let mut hand = Hand::on(at(at_the_end(), &deep(DEEPEST), Side::Head), PANE);
    let at = (PANE / 2.0).to_pos2();
    hand.presses(at);
    hand.frame(vec![Event::PointerMoved(at + egui::vec2(30.0, 10.0))]);
    let camera = hand.zoom.camera().clone();
    assert_eq!(camera.step, at_the_end().step);
    // The floor goes with the pointer: 0.97 of 526.3 points are 100 of its units wide.
    let unit = 0.97 * 0.94 * f64::from(PANE.x) / 112.0;
    let (front, right) = (10.0 / 0.8, 30.0);
    let expected = [50.0 - (right + 0.2 * front) / unit, 30.0 - front / unit];
    assert!(
        (camera.x - expected[0]).abs() < 0.01,
        "{camera:?} {expected:?}"
    );
    assert!(
        (camera.y - expected[1]).abs() < 0.01,
        "{camera:?} {expected:?}"
    );
}

/// The System's name stays and those nearest to you; the others are behind one button.
#[test]
fn the_row_leaves_out_what_is_far_from_you_if_there_is_no_room() {
    let opened = deep(DEEPEST);
    let mut left = vec![];
    for width in [900.0, 580.0, 300.0] {
        let mut hand = Hand::on(at(at_the_end(), &opened, Side::Head), vec2(width, 600.0));
        hand.has_way = true;
        hand.waits();
        let all = buttons(&hand);
        let names: Vec<_> = all.iter().map(|it| it.0.as_str()).collect();
        assert_eq!(names[0], "Polyphony");
        let after = names.len() - 4;
        // Of 35 parts without the System's.
        let gone = 34 - after;
        assert_eq!(names[1], format!("{gone} more, up to step{}", gone - 3));
        let expected: Vec<_> = (gone - 2..=DEEPEST).map(|it| format!("step{it}")).collect();
        assert_eq!(names[2..names.len() - 2], expected, "{width}");
        for (name, place, _) in &all {
            assert!(
                place.right() <= width - 8.0 + 0.01 && place.width() > 16.0,
                "{name}"
            );
        }
        left.push(after);
        let place = all[1].1;
        goes(&mut hand, place.center());
        assert_eq!(*hand.zoom.camera(), in_step(&vec![1; gone - 3]));
    }
    assert!(left.is_sorted_by(|wide, narrow| wide > narrow), "{left:?}");
    // One less, and there would have been room for a narrow name more.
    assert!(left[2] >= 1);
}

// What else there is on it.

#[test]
fn a_reader_goes_into_a_step_by_a_press_and_hears_what_is_there() {
    let mut hand = on_nested(Side::Head);
    let item = |hand: &Hand, words: &str| {
        let (_, items) = told(hand);
        items.iter().find(|it| it.1 == words).unwrap().0
    };
    let press = asks(item(&hand, "loop each"), egui::accesskit::Action::Click);
    assert_eq!(hand.frame(vec![press]), Pressed::default());
    let (way, items) = told(&hand);
    assert!(way.ends_with(" › claims_for_routed › each"));
    let words: BTreeSet<_> = items.iter().map(|it| it.1.as_str()).collect();
    assert_eq!(words, ["loop every", "step a", "step z"].into());
    hand.arrives();
    let press = asks(item(&hand, "step z"), egui::accesskit::Action::Click);
    hand.frame(vec![press]);
    assert!(!hand.zoom.is_moving());
    assert_eq!(words_below(&mut hand), "step z");
}

#[test]
fn space_in_a_step_is_for_its_function() {
    let mut hand = on_nested(Side::Head);
    hand.zoom.look_from(in_step(&[2]));
    hand.clicks_for_focus(middle_of(&[in_row(EACH, 3, false)], on_step(0, 3)));
    assert_eq!(hand.types(Key::Space).switched, [id(&claims())]);
}

#[test]
fn a_step_that_changed_has_a_floor_that_says_so() {
    let mut head = nested();
    head.steps[1].text = text("another");
    let without = of(vec![cube("first"), cube("last")]);
    let around = within(&[in_row(EACH, 3, false)]);
    let screen = by_hand::in_front_of(&around, PANE);
    let ground = around.with_all_corners().outline;
    let ground: Vec<_> = ground
        .iter()
        .map(|corner| screen.at(*corner, 0.0))
        .collect();
    let floor = |base: InsideParts, head: InsideParts, side: Side| {
        shapes(&mut at(in_step(&[2]), &whole(base, head), side), PANE)
    };
    let line = |base, head| line_around(&floor(base, head, Side::Head), &ground);
    assert_eq!(line(nested(), head), Some((2.0, look::CHANGED_EDGE)));
    assert_eq!(line(nested(), nested()), Some((1.2, look::SHEET_EDGE)));
    let gone = floor(nested(), without, Side::Head);
    assert!(has_dashes_at(&gone, &ground));
}

#[test]
fn the_filter_of_565_is_a_floor_with_its_test() {
    let mut hand = Hand::on(with(&whole_claims(), Side::Base), PANE);
    goes(&mut hand, middle(parts()[FILTER]));
    assert_eq!(*hand.zoom.camera(), in_step(&[2]));
    assert_eq!(words_on(with(&whole_claims(), Side::Base)), [""; 0]);
    let camera = in_step(&[2]);
    assert_matches_stored(at(camera, &whole_claims(), Side::Base), "in-the-filter");
}

#[test]
fn a_selected_step_with_a_floor_has_its_line_around_the_solid() {
    let mut hand = on_nested(Side::Head);
    selects(&mut hand, in_row(EACH, 3, false));
    assert_eq!(words_below(&mut hand), "loop each");
    assert_eq!(*hand.zoom.camera(), on(&claims()));
}

#[test]
fn the_design_page_says_where_you_are_in_a_step() {
    for words in ["more, up to", "…"] {
        assert!(PAGE.contains(words), "{words}");
    }
}
