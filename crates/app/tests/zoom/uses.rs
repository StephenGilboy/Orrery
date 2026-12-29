//! What a floor of steps says of the changes that are further in and of what is used: the pins, and
//! the lines of the part that is selected or under the pointer (D-138, D-174).

use core_rules::inside::{InnerStep, Inside, InsideParts, NotOpened, Sides, Symbol};
use egui::Event;
use egui::epaint::ColorMode;
use service::api::StepNumber;
use service::api::inside::OpenedFunction;
use service::world::Place;

use super::hand::Hand;
use super::in_and_out::claims;
use super::inside::{
    GIVES, HEXAGON, SYMBOLS, claims_of_565, corners, corners_from, from, in_row, line_around, made,
    near, opened, outline_of, same, takes, whole, with,
};
use super::insides::{from_step, generated_lines, input, step};
use super::pins::{Look, Pin, pins};
use super::selecting::selects;
use super::*;

const WHITE: Color32 = look::SELECTED;
const ORANGE: Color32 = look::CHANGED_EDGE;

/// Where a pin stands on the top of each symbol, by D-174.
fn foot(symbol: Symbol) -> [f64; 2] {
    match symbol {
        Symbol::Diamond => [0.32, 0.72],
        Symbol::Hexagon(_) => [0.24, 0.84],
        _ => [0.13, 0.84],
    }
}

fn top(place: Place, part: [f64; 2]) -> Pos2 {
    corners(place, &[part], place.height)[0]
}

pub fn middle(place: Place) -> Pos2 {
    top(place, [0.5, 0.5])
}

/// The pins without a number, which the Function's own always has.
fn on_parts(shapes: &[Shape]) -> Vec<Pin> {
    let all = pins(shapes).into_iter();
    all.filter(|pin| pin.number.is_empty()).collect()
}

/// These steps in both Commits, of which all use what goes in after the change alone.
pub fn all_use_more() -> OpenedFunction {
    let base = made(1, &SYMBOLS.map(|symbol| (symbol, "a")), true);
    let mut head = base.clone();
    for step in &mut head.steps {
        step.uses = [input(1)].into();
    }
    whole(base, head)
}

fn holding(inner: Vec<InnerStep>) -> InsideParts {
    let mut parts = made(1, &[(Symbol::Cube, "a"), (HEXAGON, "for")], false);
    parts.steps[1].inside = inner;
    parts
}

// The pins.

#[test]
fn a_pin_stands_on_the_top_of_each_symbol() {
    for side in [Side::Base, Side::Head] {
        let shapes = shapes(&mut with(&all_use_more(), side), PANE);
        let pins = on_parts(&shapes);
        assert_eq!(pins.len(), 5, "{side:?}");
        for (at, symbol) in SYMBOLS.into_iter().enumerate() {
            let place = in_row(at, 5, symbol == Symbol::Diamond);
            let pin = &pins[at];
            assert!(near(pin.foot, top(place, foot(symbol))), "{symbol:?}");
            assert_eq!(pin.look, Look::Filled);
            // Of the size that a pin has on a thing of this width (D-147).
            let ends = [[0.0, 0.0], [1.0, 0.0]].map(|part| top(place, part));
            let radius = (0.105 * (ends[1].x - ends[0].x)).clamp(5.0, 12.0);
            assert!((pin.head.height() / 2.0 - radius).abs() < 0.1, "{pin:?}");
            assert!((pin.head.width() - pin.head.height()).abs() < 0.01);
            let high = top(place, [0.0, 1.0]).y - ends[0].y;
            let up = pin.foot.y - pin.head.center().y;
            assert!((up - 0.47 * high).abs() < 0.1, "{up} {high}");
            // It says nothing of the step itself.
            let its = corners(place, &outline_of(symbol), place.height);
            assert!(line_around(&shapes, &its).is_none_or(|(_, colour)| colour != ORANGE));
        }
    }
}

/// The foot is inside the outline of the symbol, or it would stand on the floor.
#[test]
fn a_pin_never_stands_beside_its_symbol() {
    for symbol in SYMBOLS {
        let [x, y] = foot(symbol);
        let outline = outline_of(symbol);
        let ends = outline.iter().zip(outline.iter().cycle().skip(1));
        for ([ax, ay], [bx, by]) in ends {
            let side = (bx - ax) * (y - ay) - (by - ay) * (x - ax);
            assert!(side > 0.0, "{symbol:?}");
        }
    }
}

#[test]
fn a_change_further_in_has_a_pin_and_one_of_its_own_an_outline() {
    let place = |at| in_row(at, 2, false);
    let cube = |name| step(3, Symbol::Cube, name, 3);
    let base = holding(vec![cube("b")]);
    let feet = |head: InsideParts| -> Vec<Pos2> {
        let shapes = shapes(&mut with(&whole(base.clone(), head), Side::Head), PANE);
        on_parts(&shapes).iter().map(|pin| pin.foot).collect()
    };
    assert_eq!(feet(base.clone()), []);
    let its = top(place(1), foot(HEXAGON));
    for inner in [
        vec![],
        vec![cube("c")],
        vec![InnerStep {
            uses: [from_step(1)].into(),
            ..cube("b")
        }],
    ] {
        let feet = feet(holding(inner));
        assert!(feet.len() == 1 && near(feet[0], its), "{feet:?} {its}");
    }
    // What one Commit lacks needs none.
    let mut more = base.clone();
    more.steps.push(InnerStep {
        uses: [input(1)].into(),
        ..step(4, Symbol::Cube, "new", 4)
    });
    assert_eq!(feet(more), []);
}

/// It looks like those of the Function, whose Steps are 1 and no other.
#[test]
fn a_pin_looks_as_that_of_its_function() {
    let mut zoom = with(&all_use_more(), Side::Head);
    let mut looks = |step, left_out: &[&str]| -> Vec<Look> {
        zoom.go_to(StepNumber::new(step).unwrap());
        let left_out = left_out.iter().map(|it| id(it)).collect();
        let shapes = shapes_without(&mut zoom, PANE, &left_out);
        on_parts(&shapes).iter().map(|pin| pin.look).collect()
    };
    assert_eq!(looks(1, &[]), [Look::Filled; 5]);
    assert_eq!(looks(2, &[]), [Look::Ring; 5]);
    assert_eq!(looks(1, &[&claims()]), [Look::Grey; 5]);
}

/// If only one Commit can be shown, nothing is known of what changed.
#[test]
fn a_function_read_in_part_has_neither_pins_nor_orange_lines() {
    let mut parts = made(1, &[(Symbol::Cube, "a"), (Symbol::Cube, "b")], false);
    parts.steps[1].uses = [input(1), from_step(1)].into();
    let inside = opened(Sides::Head(Inside::new(generated_lines(), parts).unwrap()));
    let in_part = OpenedFunction::InPart {
        inside,
        missing: Side::Base,
        reason: NotOpened::NotUnderstood,
    };
    let shapes = shapes(&mut with(&in_part, Side::Head), PANE);
    assert_eq!(on_parts(&shapes).len(), 0);
    let mut hand = Hand::on(with(&in_part, Side::Head), PANE);
    hand.clicks(middle(in_row(1, 2, false)));
    hand.waits();
    let lines = used(hand.shapes());
    assert_eq!(lines.len(), 2);
    assert!(lines.iter().all(|line| line.colour == WHITE));
}

// The lines.

/// A line of what is used, from its start to the point of its head.
#[derive(Debug, Clone, Copy)]
pub struct Line {
    pub ends: [Pos2; 2],
    /// Where half of its pieces end.
    middle: Pos2,
    pieces: usize,
    colour: Color32,
}

/// All of them, in the order in which they are drawn. An arrow on the floor is in one piece.
pub fn used(shapes: &[Shape]) -> Vec<Line> {
    let heads = shapes.iter().enumerate().filter_map(|(at, shape)| {
        let Shape::Path(head) = shape else {
            return None;
        };
        let fill = head.fill;
        if head.points.len() != 3 || ![WHITE, ORANGE].contains(&fill) {
            return None;
        }
        assert!(matches!(head.stroke.color, ColorMode::Solid(_)));
        let mut pieces: Vec<[Pos2; 2]> = vec![];
        for shape in shapes[..at].iter().rev() {
            match shape {
                Shape::LineSegment { points, stroke }
                    if stroke.color == fill
                        && stroke.width == 2.0
                        && pieces.last().is_none_or(|next| near(next[0], points[1])) =>
                {
                    pieces.push(*points);
                }
                _ => break,
            }
        }
        // They are here from the last to the first.
        let middle = pieces.get(pieces.len() / 2)?[1];
        Some(Line {
            ends: [pieces.last()?[0], head.points[0]],
            middle,
            pieces: pieces.len(),
            colour: fill,
        })
    });
    heads.collect()
}

/// The parts of `claims_for_routed` in both Commits: three that go in, five steps, and what comes
/// out.
pub fn parts() -> Vec<Place> {
    let steps = (0..5).map(|at| in_row(at, 5, at == 0));
    let sheets = (0..3).map(|at| takes(at, 3));
    sheets.chain(steps).chain([GIVES]).collect()
}

/// The lines as pairs of parts, each with whether it is orange.
fn pairs(shapes: &[Shape]) -> Vec<(usize, usize, bool)> {
    let parts = parts();
    let part = |at: Pos2| parts.iter().position(|it| near(middle(*it), at)).unwrap();
    let lines = used(shapes).into_iter();
    lines
        .map(|line| {
            let [from, to] = line.ends.map(part);
            (from, to, line.colour == ORANGE)
        })
        .collect()
}

// The parts by their numbers.
const CTX: usize = 0;
const SPEC: usize = 1;
const NOW: usize = 2;
pub const DECISION: usize = 3;
pub const FILTER: usize = 4;
pub const CHECKED: usize = 5;
pub const ONCE: usize = 6;
pub const NEW: usize = 7;
const OUT: usize = 8;

/// The lines of each part of `claims_for_routed`, read off its code.
fn lines_of(part: usize, side: Side) -> Vec<(usize, usize, bool)> {
    let both = [
        (CTX, DECISION),
        (SPEC, DECISION),
        (NOW, CHECKED),
        (CTX, NEW),
        (SPEC, NEW),
        (NOW, NEW),
        (CHECKED, NEW),
    ];
    let one: &[_] = match side {
        Side::Base => &[(CTX, FILTER), (SPEC, FILTER), (FILTER, NEW)],
        Side::Head => &[(SPEC, ONCE), (ONCE, NEW)],
    };
    let both = both.iter().map(|(from, to)| (*from, *to, false));
    let one = one.iter().map(|(from, to)| (*from, *to, true));
    let mut all: Vec<_> = both.chain(one).collect();
    all.retain(|(from, to, _)| *from == part || *to == part);
    // By their ends, as the Core gives them.
    all.sort_by_key(|(from, to, _)| (*to, *from));
    all
}

pub fn whole_claims() -> OpenedFunction {
    OpenedFunction::Whole(claims_of_565())
}

#[test]
fn a_selected_part_has_the_lines_to_and_from_it_and_nothing_else_has_any() {
    let parts = parts();
    for side in [Side::Base, Side::Head] {
        for (number, part) in parts.iter().enumerate() {
            let mut hand = Hand::on(with(&whole_claims(), side), PANE);
            assert_eq!(pairs(hand.shapes()), []);
            selects(&mut hand, *part);
            // Beside everything, so that nothing is under it.
            hand.frame(vec![Event::PointerMoved(pos2(1.0, 1.0))]);
            hand.waits();
            assert_eq!(pairs(hand.shapes()), lines_of(number, side), "{number}");
        }
    }
    assert_eq!(lines_of(OUT, Side::Head), []);
}

#[test]
fn a_part_under_the_pointer_has_its_lines_too_and_none_is_drawn_twice() {
    let parts = parts();
    let mut hand = Hand::on(with(&whole_claims(), Side::Head), PANE);
    hand.frame(vec![Event::PointerMoved(middle(parts[CHECKED]))]);
    hand.waits();
    assert_eq!(
        pairs(hand.shapes()),
        [(NOW, CHECKED, false), (CHECKED, NEW, false)]
    );
    // The selected one first.
    hand.clicks(middle(parts[NEW]));
    hand.frame(vec![Event::PointerMoved(middle(parts[CHECKED]))]);
    hand.waits();
    let mut both = lines_of(NEW, Side::Head);
    both.push((NOW, CHECKED, false));
    assert_eq!(pairs(hand.shapes()), both);
    // And while the button is down on the way elsewhere, only those.
    hand.presses(middle(parts[CHECKED]));
    hand.frame(vec![Event::PointerMoved(
        middle(parts[CHECKED]) + vec2(9.0, 0.0),
    )]);
    assert_eq!(used(hand.shapes()).len(), 5);
}

/// From the middle of the one to that of the other, up in between, and over all that stands there.
#[test]
fn a_line_goes_up_between_its_ends_and_over_everything() {
    let parts = parts();
    let mut hand = Hand::on(with(&whole_claims(), Side::Head), PANE);
    hand.clicks(middle(parts[NEW]));
    hand.waits();
    let shapes = hand.shapes();
    let lines = used(shapes);
    assert_eq!(lines.len(), 5);
    for line in &lines {
        let [from, to] = line.ends;
        assert_eq!(line.pieces, 24);
        // Its ends count an eighth each and the two points above them three eighths (Bézier). Those
        // are 0.4 of the way up, and it ends where the head begins, 9 points above the end.
        let up = 0.75 * 0.4 * from.distance(to) + 9.0 / 8.0;
        let expected = from + (to - from) / 2.0 - vec2(0.0, up);
        assert!(near(line.middle, expected), "{line:?} {expected}");
    }
    let last_solid = shapes.iter().rposition(|it| matches!(it, Shape::Mesh(_)));
    let first = shapes.iter().position(
        |shape| matches!(shape, Shape::LineSegment { stroke, .. } if stroke.color == WHITE),
    );
    assert!(first > last_solid);
    // The head comes from above.
    let heads = shapes.iter().filter_map(|shape| match shape {
        Shape::Path(head) if head.points.len() == 3 && head.fill != Color32::TRANSPARENT => {
            [WHITE, ORANGE].contains(&head.fill).then_some(&head.points)
        }
        _ => None,
    });
    for head in heads {
        let [to, right, left] = head[..] else {
            panic!("{head:?}")
        };
        assert!(near(right, to + vec2(4.0, -9.0)) || near(left, to + vec2(4.0, -9.0)));
        assert!(near(right, to + vec2(-4.0, -9.0)) || near(left, to + vec2(-4.0, -9.0)));
    }
}

/// So many inputs that one step uses, or steps that use one input.
fn many(count: usize) -> InsideParts {
    let mut parts = made(1, &[], false);
    parts.steps = (1..=count as u32)
        .map(|number| InnerStep {
            uses: [input(1)].into(),
            ..step(number, Symbol::Cube, "a", number)
        })
        .collect();
    parts
}

#[test]
fn no_more_than_500_lines_are_drawn_at_once() {
    for (count, drawn) in [(499, 499), (500, 500), (501, 500)] {
        let mut hand = Hand::on(with(&same(many(count)), Side::Head), PANE);
        hand.clicks(middle(takes(0, 1)));
        hand.frame(vec![Event::PointerMoved(pos2(1.0, 1.0))]);
        hand.waits();
        assert_eq!(used(hand.shapes()).len(), drawn, "{count}");
    }
}

/// Not even one of whose ends is outside.
#[test]
fn nothing_of_a_line_is_drawn_outside_the_pane() {
    let camera = Camera {
        size: 3.0,
        ..on(&claims())
    };
    let mut hand = Hand::on(from(camera.clone(), &whole_claims(), Side::Head), PANE);
    let checked = parts()[CHECKED];
    let at = corners_from(&camera, checked, &[[0.5, 0.5]], checked.height)[0];
    hand.clicks(at);
    hand.waits();
    let pane = Rect::from_min_size(Pos2::ZERO, PANE).expand(8.0);
    let pieces = hand.shapes().iter().filter_map(|shape| match shape {
        Shape::LineSegment { points, stroke } if stroke.color == WHITE => Some(*points),
        _ => None,
    });
    let pieces: Vec<_> = pieces.collect();
    assert!(!pieces.is_empty() && pieces.len() < 48, "{}", pieces.len());
    for piece in pieces {
        assert!(piece.iter().all(|at| pane.contains(*at)), "{piece:?}");
    }
}

#[test]
fn a_selected_step_is_drawn_with_its_lines() {
    let mut zoom = with(&whole_claims(), Side::Head);
    zoom = {
        let mut hand = Hand::on(zoom, PANE);
        hand.clicks(middle(parts()[NEW]));
        hand.zoom
    };
    assert_matches_stored(zoom, "inside-selected");
}
