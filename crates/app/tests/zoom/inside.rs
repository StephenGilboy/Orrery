//! What stands on the floor in a Function: the six symbols, the arrows, and what each Commit has of
//! them (D-137, D-138, D-174).

use core_rules::inside::{Each, InnerStep, Input, Inside, InsideParts, NotOpened, Sides, Symbol};
use core_rules::inside::{Way, compare, place_inside};
use egui::Stroke;
use service::api::inside::{InsideInPlace, OpenFunctionError, OpenedFunction};
use service::world::Place;

use super::in_and_out::claims;
use super::insides::{any_inside, claims_for_routed, generated_lines, lines};
use super::insides::{step, text};
use super::*;
use crate::after_565::{CLAIMS_AFTER_565, FIRST_AFTER, claims_after_565};
use crate::insides::{CLAIMS_FOR_ROUTED, FIRST};

const SHEET: Color32 = Color32::from_rgb(0x9B, 0x82, 0xDC);
const CUBE: Color32 = Color32::from_rgb(0x68, 0x80, 0xA0);
const DIAMOND: Color32 = Color32::from_rgb(0xD6, 0x6C, 0xA0);
const ON_MANY: Color32 = Color32::from_rgb(0x54, 0xB8, 0xE2);
const ARROW: Color32 = Color32::from_rgb(0x7F, 0x9C, 0xC2);

pub const SQUARE: [[f64; 2]; 4] = [[0.0, 0.0], [1.0, 0.0], [1.0, 1.0], [0.0, 1.0]];
pub const SLANTED: [[f64; 2]; 4] = [[0.14, 0.0], [1.0, 0.0], [0.86, 1.0], [0.0, 1.0]];
pub const RHOMB: [[f64; 2]; 4] = [[0.5, 0.0], [1.0, 0.5], [0.5, 1.0], [0.0, 0.5]];
const SIX_SIDED: [[f64; 2]; 6] = [
    [0.2, 0.0],
    [0.8, 0.0],
    [1.0, 0.5],
    [0.8, 1.0],
    [0.2, 1.0],
    [0.0, 0.5],
];
const POINTED: [[f64; 2]; 4] = [[0.0, 0.0], [1.0, 0.36], [1.0, 0.64], [0.0, 1.0]];
/// The foot of a funnel, and the opening in its top.
const FOOT: [[f64; 2]; 4] = [[0.3, 0.3], [0.7, 0.3], [0.7, 0.7], [0.3, 0.7]];
const OPENING: [[f64; 2]; 4] = [[0.16, 0.16], [0.84, 0.16], [0.84, 0.84], [0.16, 0.84]];

pub const HEXAGON: Symbol = Symbol::Hexagon(Each::Loop);
/// The five kinds of steps.
pub const SYMBOLS: [Symbol; 5] = [
    Symbol::Cube,
    Symbol::Diamond,
    Symbol::Funnel,
    HEXAGON,
    Symbol::Wedge,
];

/// These insides of a Function in the base and in the head, as the service hands them out.
pub fn opened(sides: Sides<Inside>) -> InsideInPlace {
    let list = compare(sides);
    let placed = place_inside(&list);
    InsideInPlace { list, placed }
}

pub fn whole(base: InsideParts, head: InsideParts) -> OpenedFunction {
    let [base, head] = [base, head].map(|it| Inside::new(generated_lines(), it).unwrap());
    OpenedFunction::Whole(opened(Sides::Both { base, head }))
}

/// `claims_for_routed` before and after #565.
pub fn claims_of_565() -> InsideInPlace {
    let inside = |first: u32, source: &str, parts| {
        let last = first + source.lines().count() as u32 - 1;
        Inside::new(lines(first, last), parts).unwrap()
    };
    opened(Sides::Both {
        base: inside(FIRST, CLAIMS_FOR_ROUTED, claims_for_routed()),
        head: inside(FIRST_AFTER, CLAIMS_AFTER_565, claims_after_565()),
    })
}

/// A Function with these steps, one after the other, and with so many inputs and an output or none.
pub fn made(takes: usize, steps: &[(Symbol, &str)], gives: bool) -> InsideParts {
    let steps = steps.iter().enumerate();
    let steps = steps.map(|(at, (symbol, name))| of_kind(at as u32 + 1, *symbol, name));
    InsideParts {
        takes: (1..=takes)
            .map(|at| input_of(&format!("a{at}"), "T"))
            .collect(),
        gives: gives.then(|| text("R")),
        steps: steps.collect(),
        left_out: vec![],
        text: text("{ }"),
    }
}

pub fn of_kind(number: u32, symbol: Symbol, name: &str) -> InnerStep {
    let way = |answer| Way {
        answer: text(answer),
        leaves: None,
        steps: vec![],
    };
    let ways = if symbol == Symbol::Diamond {
        ["yes", "no"].map(way).into()
    } else {
        vec![]
    };
    InnerStep {
        ways,
        ..step(number, symbol, name, number)
    }
}

fn input_of(name: &str, written: &str) -> Input {
    Input {
        name: text(name),
        written_type: Some(text(written)),
    }
}

pub fn same(parts: InsideParts) -> OpenedFunction {
    whole(parts.clone(), parts)
}

/// The map in front of `claims_for_routed`, with this on its floor.
pub fn with(opened: &OpenedFunction, side: Side) -> Zoom {
    from(on(&claims()), opened, side)
}

pub fn from(camera: Camera, opened: &OpenedFunction, side: Side) -> Zoom {
    let mut zoom = zoom(&OF_565, camera, side);
    zoom.show_inside(read(&id(&claims()), opened));
    zoom
}

/// The Function on the System's floor, and the screen for this camera.
pub fn function(camera: &Camera) -> (Solid, by_hand::Screen) {
    let (all, screen) = solids(&OF_565, camera, PANE);
    let its = id(&claims());
    (all.into_iter().find(|it| it.id == its).unwrap(), screen)
}

/// Where these corners at this place in the Function are in front of it, so far up.
pub fn corners(place: Place, outline: &[[f64; 2]], up: f64) -> Vec<Pos2> {
    corners_from(&on(&claims()), place, outline, up)
}

pub fn corners_from(camera: &Camera, place: Place, outline: &[[f64; 2]], up: f64) -> Vec<Pos2> {
    let (function, screen) = function(camera);
    let solid = by_hand::on_floor_of(
        &function,
        Place {
            height: up,
            ..place
        },
        outline,
    );
    screen.top(&solid)
}

/// What goes in, by D-137: `at` of `of` along the left side.
pub fn takes(at: usize, of: usize) -> Place {
    let share = 60.0 / of as f64;
    let depth = f64::min(9.0, 0.52 * share);
    Place {
        x: 0.0,
        y: (at as f64 + 0.5) * share - depth / 2.0,
        width: 12.0,
        depth,
        height: 2.0,
    }
}

/// And what comes out.
pub const GIVES: Place = Place {
    x: 88.0,
    y: 25.5,
    width: 12.0,
    depth: 9.0,
    height: 2.0,
};

/// The step at this place in a row of so many, of no more than six.
pub fn in_row(at: usize, of: usize, is_diamond: bool) -> Place {
    let cell = 72.0 / of.max(3) as f64;
    let width = 0.7 * cell;
    Place {
        x: 14.0 + (at as f64 + 0.5) * cell - width / 2.0,
        y: 30.0 - 0.3 * width,
        width,
        depth: 0.6 * width,
        height: if is_diamond { 0.2 } else { 0.3 } * width,
    }
}

/// The outline of a symbol's top.
pub fn outline_of(symbol: Symbol) -> Vec<[f64; 2]> {
    match symbol {
        Symbol::Cube | Symbol::Funnel => SQUARE.into(),
        Symbol::Diamond => RHOMB.into(),
        Symbol::Hexagon(_) => SIX_SIDED.into(),
        Symbol::Wedge => POINTED.into(),
    }
}

/// The colour of the solid with this top, if there is one.
pub fn solid_at(shapes: &[Shape], top: &[Pos2]) -> Option<Color32> {
    let colour = |mesh: &Mesh| {
        let corner = mesh.vertices.iter().filter(|it| near(it.pos, top[0]));
        // The brightest is the top's.
        corner.map(|it| it.color).max_by_key(|it| it.g())
    };
    let mesh = meshes(shapes).find(|mesh| has_corners(mesh, top))?;
    colour(mesh)
}

pub fn near(one: Pos2, other: Pos2) -> bool {
    one.distance(other) < 0.1
}

/// The line around exactly these corners.
pub fn line_around(shapes: &[Shape], outline: &[Pos2]) -> Option<(f32, Color32)> {
    let mut lines = shapes.iter().filter_map(|shape| match shape {
        Shape::Path(PathShape {
            points,
            stroke,
            fill,
            ..
        }) if *fill == Color32::TRANSPARENT && points.len() == outline.len() => {
            let is_it = points.iter().zip(outline).all(|(a, b)| near(*a, *b));
            match stroke.color {
                ColorMode::Solid(colour) if is_it => Some((stroke.width, colour)),
                _ => None,
            }
        }
        _ => None,
    });
    lines.next()
}

/// The colour of the dashes that begin at all of these corners.
fn dashes_at(shapes: &[Shape], outline: &[Pos2]) -> Option<Color32> {
    let first = shapes.iter().find_map(|shape| match shape {
        Shape::LineSegment { points, stroke } if near(points[0], outline[0]) => Some(stroke.color),
        _ => None,
    });
    first.filter(|_| has_dashes_at(shapes, outline))
}

/// The arrows, each from where its line starts to the point of its head.
fn arrows(shapes: &[Shape]) -> Vec<[Pos2; 2]> {
    let all = arrows_with_colours(shapes).into_iter();
    all.map(|(ends, ..)| ends).collect()
}

pub fn arrows_with_colours(shapes: &[Shape]) -> Vec<([Pos2; 2], Stroke)> {
    let pairs = shapes.windows(2).filter_map(|pair| {
        let [Shape::LineSegment { points, stroke }, Shape::Path(head)] = pair else {
            return None;
        };
        let is_head = head.points.len() == 3 && head.fill == stroke.color;
        is_head.then(|| ([points[0], head.points[0]], *stroke))
    });
    pairs.collect()
}

/// From the right side of one to just before the left side of the next, by parts of their sides.
fn arrow(from: (Place, f64), to: (Place, f64)) -> [Pos2; 2] {
    let start = corners(from.0, &[[from.1, 0.5]], 0.0)[0];
    let before = Place {
        x: to.0.x - 0.12 * to.0.depth - 0.3,
        ..to.0
    };
    [start, corners(before, &[[to.1, 0.5]], 0.0)[0]]
}

fn assert_arrows(shapes: &[Shape], expected: &[[Pos2; 2]]) {
    let drawn = arrows(shapes);
    let is_same =
        |one: &[Pos2; 2], other: &[Pos2; 2]| near(one[0], other[0]) && near(one[1], other[1]);
    let all = drawn
        .iter()
        .zip(expected)
        .all(|(one, other)| is_same(one, other));
    assert!(
        all && drawn.len() == expected.len(),
        "{drawn:?} and not {expected:?}"
    );
}

/// The words on the floor of the Function.
pub fn words_on(zoom: Zoom) -> Vec<String> {
    let mut zoom = zoom;
    let all = shapes(&mut zoom, PANE);
    empty::lines(&all).into_iter().map(|it| it.text).collect()
}

const CANT_BE_SHOWN: &str =
    "The steps in this version can't be shown. Orrery can't make sense of this function's code.";
const NO_STEPS: &str = "No steps to show here";
const NOTHING_YET: &str = "Nothing here yet";

// Acceptance 1.

#[test]
fn claims_for_routed_is_drawn_with_its_sheets_symbols_and_arrows() {
    let inside = OpenedFunction::Whole(claims_of_565());
    for (side, when) in [(Side::Base, "before"), (Side::Head, "after")] {
        assert_matches_stored(with(&inside, side), &format!("inside-{when}"));
    }
}

#[test]
fn arrows_lead_from_each_step_to_the_next_one_that_is_there() {
    let inside = OpenedFunction::Whole(claims_of_565());
    // The decision, the filter that went, `checked_add`, `once` that came, and `new`.
    let at = |at: usize| in_row(at, 5, at == 0);
    let out = (GIVES, 0.07);
    for (side, there) in [(Side::Base, [0, 1, 2, 4]), (Side::Head, [0, 2, 3, 4])] {
        let shapes = shapes(&mut with(&inside, side), PANE);
        let ends = |number: usize| {
            // The foot of a funnel begins further in.
            (at(number), if number == 1 { 0.7 } else { 1.0 })
        };
        let mut expected: Vec<_> = there
            .windows(2)
            .map(|pair| arrow(ends(pair[0]), (at(pair[1]), 0.0)))
            .collect();
        expected.push(arrow(ends(4), out));
        assert_arrows(&shapes, &expected);
        // 0.65 of a unit of the floor wide.
        let (_, stroke) = arrows_with_colours(&shapes)[0];
        let unit = corners(GIVES, &[[0.0, 0.0], [1.0, 0.0]], 0.0);
        let unit = (unit[1].x - unit[0].x) / 12.0;
        assert_eq!(stroke.color, ARROW);
        assert!(
            (stroke.width - 0.65 * unit).abs() < 0.01,
            "{stroke:?} {unit}"
        );
    }
}

#[test]
fn an_arrow_to_the_next_row_leads_from_the_front_to_the_back_and_is_fainter() {
    // By D-122: 7 on 72 by 60 are three columns in three rows.
    let steps: Vec<_> = (0..7).map(|_| (Symbol::Cube, "f")).collect();
    let shapes = shapes(&mut with(&same(made(0, &steps, true)), Side::Head), PANE);
    let width = 0.7 * 24.0;
    let at = |number: usize| Place {
        x: 14.0 + (number % 3) as f64 * 24.0 + (24.0 - width) / 2.0,
        y: (number / 3) as f64 * 20.0 + (20.0 - 0.6 * width) / 2.0,
        width,
        depth: 0.6 * width,
        height: 0.3 * width,
    };
    let down = |from: usize| {
        let ends = [(from, [0.5, 1.0]), (from + 1, [0.5, 0.0])];
        ends.map(|(number, part)| corners(at(number), &[part], 0.0)[0])
    };
    let right = |from: usize| arrow((at(from), 1.0), (at(from + 1), 0.0));
    let last = arrow((at(6), 1.0), (GIVES, 0.07));
    assert_arrows(
        &shapes,
        &[
            right(0),
            right(1),
            down(2),
            right(3),
            right(4),
            down(5),
            last,
        ],
    );
    let colours = arrows_with_colours(&shapes).into_iter();
    let colours: Vec<_> = colours.map(|(_, stroke)| stroke.color).collect();
    let faint = ARROW.gamma_multiply(0.45);
    assert_eq!(colours, [ARROW, ARROW, faint, ARROW, ARROW, faint, ARROW]);
}

/// The step before it can be in the first column and the one after it in the third of the next row.
#[test]
fn an_arrow_over_steps_that_are_missing_knows_the_next_row() {
    let names = ["a", "b", "c", "d", "e", "f", "g"];
    let steps = names.map(|name| (Symbol::Cube, name));
    let without: Vec<_> = steps
        .into_iter()
        .filter(|it| !"bcde".contains(it.1))
        .collect();
    let inside = whole(made(0, &without, false), made(0, &steps, false));
    let shapes = shapes(&mut with(&inside, Side::Base), PANE);
    let colours = arrows_with_colours(&shapes).into_iter();
    let colours: Vec<_> = colours.map(|(_, stroke)| stroke.color).collect();
    assert_eq!(colours, [ARROW.gamma_multiply(0.45); 2]);
}

/// What comes out isn't in a row, so also from another one an arrow leads to its side.
#[test]
fn the_last_arrow_leads_to_what_comes_out_from_any_row() {
    let steps: Vec<_> = (0..7).map(|_| (Symbol::Cube, "f")).collect();
    let inside = whole(made(0, &steps[..1], true), made(0, &steps, true));
    let shapes = shapes(&mut with(&inside, Side::Base), PANE);
    let width = 0.7 * 24.0;
    let first = Place {
        x: 14.0 + 0.15 * 24.0,
        y: 10.0 - 0.3 * width,
        width,
        depth: 0.6 * width,
        height: 0.3 * width,
    };
    assert_arrows(&shapes, &[arrow((first, 1.0), (GIVES, 0.07))]);
    assert_eq!(arrows_with_colours(&shapes)[0].1.color, ARROW);
}

/// 0.65 of a unit, which has 4.722 points in front of the Function.
#[test]
fn an_arrow_is_neither_a_hair_nor_a_bar() {
    let inside = same(made(0, &[(Symbol::Cube, "f"), (Symbol::Cube, "f")], false));
    for (size, width) in [(0.46, 1.5), (1.0, 3.069), (4.0, 9.0)] {
        let camera = Camera {
            size,
            ..on(&claims())
        };
        let shapes = shapes(&mut from(camera, &inside, Side::Head), PANE);
        let (_, stroke) = arrows_with_colours(&shapes)[0];
        assert!((stroke.width - width).abs() < 0.01, "{size} {stroke:?}");
    }
}

/// egui can't draw with numbers that are too large.
#[test]
fn an_arrow_ends_at_the_edge_of_the_pane() {
    let inside = same(made(0, &[(Symbol::Cube, "f"), (Symbol::Cube, "f")], false));
    let camera = Camera {
        size: 100.0,
        x: 38.0,
        ..on(&claims())
    };
    let shapes = shapes(&mut from(camera, &inside, Side::Head), PANE);
    let around = Rect::from_min_size(Pos2::ZERO, PANE).expand(8.01);
    let lines = shapes.iter().filter_map(|shape| match shape {
        Shape::LineSegment { points, stroke } if stroke.color == ARROW => Some(points),
        _ => None,
    });
    let lines: Vec<_> = lines.collect();
    assert_eq!(lines.len(), 1);
    assert!(lines[0].iter().all(|at| around.contains(*at)), "{lines:?}");
}

#[test]
fn without_a_next_step_or_an_output_no_arrow_leads_there() {
    let one = [(Symbol::Cube, "f")];
    let at = in_row(0, 1, false);
    for (steps, gives, expected) in [
        (&one[..], false, vec![]),
        (&one, true, vec![arrow((at, 1.0), (GIVES, 0.07))]),
        // What goes in leads to nothing, and nothing leads to what comes out.
        (&[], true, vec![]),
        (&[], false, vec![]),
    ] {
        let inside = same(made(2, steps, gives));
        assert_arrows(&shapes(&mut with(&inside, Side::Head), PANE), &expected);
    }
}

/// Between things of a few points a head as long as always would begin before its line.
#[test]
fn an_arrow_is_never_longer_than_its_way() {
    let steps: Vec<_> = (0..600).map(|_| (Symbol::Cube, "f")).collect();
    let shapes = shapes(&mut with(&same(made(0, &steps, false)), Side::Head), PANE);
    let heads = shapes.windows(2).filter_map(|pair| match pair {
        [Shape::LineSegment { points, .. }, Shape::Path(head)] if head.points.len() == 3 => {
            Some((points, &head.points))
        }
        _ => None,
    });
    let mut count = 0;
    for (line, head) in heads {
        let way = head[0] - line[0];
        assert!((line[1] - line[0]).dot(way) >= -0.01, "{line:?} {head:?}");
        count += 1;
    }
    assert!(count > 500, "{count}");
}

// Acceptance 2.

/// Every solid has the outline of its symbol above and below, at its place.
#[test]
fn each_symbol_has_its_own_outline_and_colour() {
    let steps: Vec<_> = SYMBOLS.map(|symbol| (symbol, "f")).into();
    let shapes = shapes(&mut with(&same(made(1, &steps, true)), Side::Head), PANE);
    let colours = [CUBE, DIAMOND, ON_MANY, ON_MANY, ON_MANY];
    for (at, (symbol, colour)) in SYMBOLS.into_iter().zip(colours).enumerate() {
        let place = in_row(at, 5, symbol == Symbol::Diamond);
        let top = corners(place, &outline_of(symbol), place.height);
        assert_eq!(solid_at(&shapes, &top), Some(colour), "{symbol:?}");
        assert!(line_around(&shapes, &top).is_some(), "{symbol:?}");
    }
    for place in [takes(0, 1), GIVES] {
        let top = corners(place, &SLANTED, 2.0);
        assert_eq!(solid_at(&shapes, &top), Some(SHEET));
        assert!(line_around(&shapes, &top).is_some());
    }
}

/// Of the foot you see the corners at the front, and of a funnel they are further in.
#[test]
fn a_symbol_stands_on_its_foot() {
    let steps: Vec<_> = SYMBOLS.map(|symbol| (symbol, "f")).into();
    let shapes = shapes(&mut with(&same(made(1, &steps, false)), Side::Head), PANE);
    let mesh = |place: Place, outline: &[[f64; 2]]| {
        let top = corners(place, outline, place.height);
        meshes(&shapes)
            .find(|mesh| has_corners(mesh, &top))
            .unwrap()
    };
    for (at, foot) in [
        (0, vec![[0.0, 1.0], [1.0, 1.0], [1.0, 0.0]]),
        (1, vec![[0.0, 0.5], [0.5, 1.0], [1.0, 0.5]]),
        (2, FOOT[2..].to_vec()),
        (3, vec![[0.0, 0.5], [0.2, 1.0], [0.8, 1.0], [1.0, 0.5]]),
        (4, vec![[0.0, 1.0], [1.0, 0.64], [1.0, 0.36]]),
    ] {
        let place = in_row(at, 5, at == 1);
        let mesh = mesh(place, &outline_of(SYMBOLS[at]));
        assert!(has_corners(mesh, &corners(place, &foot, 0.0)), "{at}");
        if at == 2 {
            assert!(!has_corners(mesh, &corners(place, &[[0.0, 1.0]], 0.0)));
            let opening = corners(place, &OPENING, place.height);
            assert!(has_corners(mesh, &opening));
        }
    }
    let sheet = mesh(takes(0, 1), &SLANTED);
    let foot = [[0.0, 1.0], [0.86, 1.0], [1.0, 0.0]];
    assert!(has_corners(sheet, &corners(takes(0, 1), &foot, 0.0)));
}

/// Also where one is missing and only its top is there, in dashes.
#[test]
fn a_funnel_that_is_missing_is_no_cube() {
    let kinds = [(Symbol::Cube, "f"), (Symbol::Funnel, "g")];
    let inside = whole(made(0, &[], false), made(0, &kinds, false));
    let shapes = shapes(&mut with(&inside, Side::Base), PANE);
    for (at, has_opening) in [(0, false), (1, true)] {
        let place = in_row(at, 2, false);
        let of = |outline| corners(place, outline, place.height);
        assert_eq!(dashes_at(&shapes, &of(&SQUARE)), Some(look::CHANGED_EDGE));
        let opening = dashes_at(&shapes, &of(&OPENING));
        assert_eq!(opening, has_opening.then_some(look::CHANGED_EDGE));
    }
}

#[test]
fn the_six_symbols_are_told_apart_in_one_colour() {
    let steps: Vec<_> = SYMBOLS.map(|symbol| (symbol, "f")).into();
    let there = made(1, &steps, false);
    let missing = InsideParts {
        takes: vec![],
        steps: vec![],
        ..there.clone()
    };
    let pane = vec2(PANE.x, PANE.y / 2.0);
    let mut drawn = vec![];
    for (row, base) in [there.clone(), missing].into_iter().enumerate() {
        let inside = whole(base, there.clone());
        for mut shape in shapes(&mut with(&inside, Side::Base), pane) {
            if matches!(&shape, Shape::LineSegment { stroke, .. } if stroke.color == ARROW) {
                continue;
            }
            let rect = Rect::from_min_size(pos2(0.0, row as f32 * pane.y), pane);
            shape.translate(rect.min.to_vec2());
            drawn.extend(pins::in_one_colour(shape).map(|shape| (rect, shape)));
        }
    }
    assert_draws(
        move |ui| {
            ui.painter().rect_filled(ui.max_rect(), 0, Color32::WHITE);
            for (rect, shape) in &drawn {
                ui.painter_at(*rect).add(shape.clone());
            }
        },
        "symbols",
    );
}

// Acceptance 3.

#[test]
fn before_the_funnel_is_there_and_after_the_cube_and_nothing_moves() {
    let inside = OpenedFunction::Whole(claims_of_565());
    let steps = [
        (Symbol::Diamond, None),
        (Symbol::Funnel, Some(Side::Base)),
        (Symbol::Cube, None),
        (Symbol::Cube, Some(Side::Head)),
        (Symbol::Cube, None),
    ];
    for side in [Side::Base, Side::Head] {
        let shapes = shapes(&mut with(&inside, side), PANE);
        for (at, (symbol, only)) in steps.into_iter().enumerate() {
            let place = in_row(at, 5, at == 0);
            let top = corners(place, &outline_of(symbol), place.height);
            let is_there = only.is_none_or(|it| it == side);
            assert_eq!(solid_at(&shapes, &top).is_some(), is_there, "{at} {side:?}");
            assert_eq!(
                dashes_at(&shapes, &top).is_none(),
                is_there,
                "{at} {side:?}"
            );
        }
        for place in [takes(0, 3), takes(1, 3), takes(2, 3), GIVES] {
            assert!(solid_at(&shapes, &corners(place, &SLANTED, 2.0)).is_some());
        }
    }
}

// Acceptance 4: the orange outline.

/// `None` where the outline is that of something that didn't change.
fn orange_at(shapes: &[Shape], place: Place, outline: &[[f64; 2]]) -> Option<&'static str> {
    let top = corners(place, outline, place.height);
    let line = line_around(shapes, &top).filter(|it| it.1 == look::CHANGED_EDGE);
    let dashes = dashes_at(shapes, &top).filter(|it| *it == look::CHANGED_EDGE);
    match (line, dashes) {
        (Some((width, _)), None) => {
            assert_eq!(width, 2.5);
            Some("line")
        }
        (None, Some(_)) => Some("dashes"),
        (None, None) => None,
        both => panic!("{both:?}"),
    }
}

#[test]
fn what_came_went_or_changed_has_an_orange_outline() {
    let named = |name| (Symbol::Cube, name);
    let mut base = made(0, &["same", "changes", "goes"].map(named), true);
    let mut head = made(0, &["same", "changes", "comes"].map(named), true);
    base.steps[1].text = text("one");
    head.steps[1].text = text("other");
    base.takes = vec![
        input_of("same", "T"),
        input_of("changes", "T"),
        input_of("goes", "T"),
    ];
    head.takes = vec![
        input_of("same", "T"),
        input_of("changes", "U"),
        input_of("comes", "T"),
    ];
    head.gives = Some(text("S"));
    let inside = whole(base, head);
    let OpenedFunction::Whole(InsideInPlace { list, .. }) = &inside else {
        panic!()
    };
    let is_head = |name: Option<&str>| name == Some("comes");
    // What only the base has can stand before or behind what only the head has.
    let steps = list.steps.iter().map(|it| {
        let name = it.step.sides().head().or(it.step.sides().base());
        name.unwrap().name.to_string()
    });
    let takes_of = list.takes.iter().map(|it| {
        let name = it.sides().head().or(it.sides().base());
        name.unwrap().name.to_string()
    });
    let (steps, inputs): (Vec<_>, Vec<_>) = (steps.collect(), takes_of.collect());
    assert_eq!((steps.len(), inputs.len()), (4, 4));
    for side in [Side::Base, Side::Head] {
        let shapes = shapes(&mut with(&inside, side), PANE);
        let expected = |name: &str| match name {
            "same" => None,
            "changes" => Some("line"),
            _ if is_head(Some(name)) == (side == Side::Head) => Some("line"),
            _ => Some("dashes"),
        };
        for at in 0..4 {
            let step = orange_at(&shapes, in_row(at, 4, false), &SQUARE);
            assert_eq!(step, expected(&steps[at]), "{} {side:?}", steps[at]);
            let sheet = orange_at(&shapes, takes(at, 4), &SLANTED);
            assert_eq!(sheet, expected(&inputs[at]), "{} {side:?}", inputs[at]);
        }
        assert_eq!(orange_at(&shapes, GIVES, &SLANTED), Some("line"));
    }
}

/// The thin line of what didn't change is there from 14 points on, and an orange one always.
#[test]
fn a_narrow_part_has_only_the_line_of_a_change() {
    let base: Vec<_> = (0..100).map(|_| (Symbol::Cube, "f")).collect();
    let mut head = base.clone();
    head[0].1 = "g";
    let inside = whole(made(0, &base, false), made(0, &head, false));
    // What went stands beside what came, so 101 on 72 by 60 are 12 columns in 9 rows of 6.
    let width = 0.7 * 6.0;
    let at = |number: f64| Place {
        x: 14.0 + (number + 0.5) * 6.0 - width / 2.0,
        y: 60.0 / 18.0 - 0.3 * width,
        width,
        depth: 0.6 * width,
        height: 0.3 * width,
    };
    let unit = |size: f64| Camera {
        size,
        x: 20.0,
        y: 5.0,
        ..on(&claims())
    };
    for (size, has_line) in [(0.6, false), (0.8, true)] {
        let camera = unit(size);
        let shapes = shapes(&mut from(camera.clone(), &inside, Side::Head), PANE);
        let lines: Vec<_> = (0..4)
            .map(|number| {
                let place = at(f64::from(number));
                let top = corners_from(&camera, place, &SQUARE, place.height);
                line_around(&shapes, &top).map(|it| it.0)
            })
            .collect();
        let thin = has_line.then_some(0.8);
        assert_eq!(lines[2..], [thin; 2], "{size}");
        assert_eq!(
            lines[..2].iter().filter(|it| **it == Some(2.5)).count(),
            1,
            "{size}"
        );
    }
}

// A Function that is only read in part, or has nothing in it.

/// The steps of the other Commit neither came nor went, and nobody knows what became of them.
#[test]
fn if_one_commit_cannot_be_shown_the_other_has_no_sign_of_change() {
    let parts = made(1, &SYMBOLS.map(|symbol| (symbol, "f")), true);
    let inside = Inside::new(generated_lines(), parts).unwrap();
    for (inside, missing, there) in [
        (Sides::Base(inside.clone()), Side::Head, Side::Base),
        (Sides::Head(inside), Side::Base, Side::Head),
    ] {
        let inside = opened(inside);
        let inside = OpenedFunction::InPart {
            inside,
            missing,
            reason: NotOpened::NotUnderstood,
        };
        let shown = shapes(&mut with(&inside, there), PANE);
        for (at, symbol) in SYMBOLS.into_iter().enumerate() {
            let place = in_row(at, 5, symbol == Symbol::Diamond);
            let top = corners(place, &outline_of(symbol), place.height);
            assert!(solid_at(&shown, &top).is_some());
            assert_eq!(orange_at(&shown, place, &outline_of(symbol)), None);
        }
        assert_eq!(orange_at(&shown, takes(0, 1), &SLANTED), None);
        assert_eq!(arrows(&shown).len(), 5);
        assert_eq!(words_on(with(&inside, there)), [""; 0]);

        let without = shapes(&mut with(&inside, missing), PANE);
        assert_eq!(arrows(&without).len(), 0);
        for (at, symbol) in SYMBOLS.into_iter().enumerate() {
            let place = in_row(at, 5, symbol == Symbol::Diamond);
            let top = corners(place, &outline_of(symbol), place.height);
            assert!(solid_at(&without, &top).is_none() && !has_dashes_at(&without, &top));
        }
        assert_eq!(words_on(with(&inside, missing)), [CANT_BE_SHOWN]);
        assert_eq!(told::texts(with(&inside, missing))[1..], [CANT_BE_SHOWN]);
        assert_eq!(told::texts(with(&inside, there)).len(), 1);
    }
}

#[test]
fn a_function_with_nothing_inside_says_that_there_are_no_steps_to_show() {
    let nothing = same(made(0, &[], false));
    for side in [Side::Base, Side::Head] {
        assert_eq!(words_on(with(&nothing, side)), [NO_STEPS]);
        assert_eq!(told::texts(with(&nothing, side))[1..], [NO_STEPS]);
    }
    // One of these is enough, also if the shown Commit lacks it.
    for parts in [
        made(1, &[], false),
        made(0, &[(Symbol::Cube, "f")], false),
        made(0, &[], true),
    ] {
        let inside = whole(made(0, &[], false), parts);
        for side in [Side::Base, Side::Head] {
            assert_eq!(words_on(with(&inside, side)), [""; 0]);
        }
    }
}

#[test]
fn the_design_page_has_the_words_of_a_floor_of_steps() {
    let (cant_be_shown, _) = CANT_BE_SHOWN.split_once('.').unwrap();
    for words in [cant_be_shown, NO_STEPS, NOTHING_YET] {
        assert!(told::PAGE.contains(&format!("`{words}`")), "{words}");
    }
}

// What the map is given.

#[test]
fn an_answer_takes_the_place_of_the_one_before() {
    let mut zoom = with(&same(made(0, &[], false)), Side::Head);
    zoom.show_inside(read(&id(&claims()), &same(made(3, &[], false))));
    let shapes = shapes(&mut zoom, PANE);
    assert!(solid_at(&shapes, &corners(takes(0, 3), &SLANTED, 2.0)).is_some());
}

/// The one you come from and the one you go to are both on screen for a while.
#[test]
fn the_steps_of_the_last_two_functions_are_kept() {
    let nothing = same(made(0, &[], false));
    let ids =
        ["changes", "stays", "comes"].map(|it| id(&format!("function:app/src/both.rs//{it}")));
    let words_from = |on: &BlockId, given: &[usize]| {
        ids.each_ref().map(|function| {
            let mut zoom = zoom(&EDITED, Camera::in_front_of(on.clone()), Side::Head);
            for at in given {
                zoom.show_inside(read(&ids[*at], &nothing));
            }
            zoom.look_from(Camera::in_front_of(function.clone()));
            words_on(zoom).concat()
        })
    };
    let words = |given: &[usize]| words_from(&BlockId::system(), given);
    assert_eq!(words(&[0, 1]), [NO_STEPS, NO_STEPS, NOTHING_YET]);
    assert_eq!(words(&[0, 1, 2]), [NOTHING_YET, NO_STEPS, NO_STEPS]);
    // What is given again was given last.
    assert_eq!(words(&[0, 1, 0, 2]), [NO_STEPS, NOTHING_YET, NO_STEPS]);
    // The one that the map is still in stays, if two others are gone to quickly.
    let kept = words_from(&ids[0], &[0, 1, 2]);
    assert_eq!(kept, [NO_STEPS, NOTHING_YET, NO_STEPS]);
}

#[test]
fn only_a_function_of_the_world_has_steps() {
    let nothing = same(made(0, &[], false));
    let ids = ["changes", "stays"].map(|it| id(&format!("function:app/src/both.rs//{it}")));
    for no_function in [
        "file:app/README.md",
        "function:app/src/both.rs//nobody",
        "system:",
    ] {
        let words = |on: &BlockId| {
            let mut zoom = zoom(&EDITED, Camera::in_front_of(on.clone()), Side::Head);
            for function in &ids {
                zoom.show_inside(read(function, &nothing));
            }
            zoom.show_inside(read(&id(no_function), &nothing));
            zoom.say_why_not(&id(no_function), OpenFunctionError::NoThread);
            words_on(zoom).concat()
        };
        // It takes the place of none that was given before.
        assert_eq!(ids.each_ref().map(words), [NO_STEPS; 2], "{no_function}");
        assert_eq!(words(&id("file:app/README.md")), empty::NO_FUNCTIONS);
    }
}

// Where it is drawn.

/// At a size of 0.6 it is open to 0.71825, and what stands on it is there to 0.921.
#[test]
fn what_is_inside_comes_as_the_function_opens() {
    let inside = same(made(0, &[(Symbol::Cube, "f"), (Symbol::Cube, "f")], false));
    let camera = Camera {
        size: 0.6,
        ..on(&claims())
    };
    let shapes = shapes(&mut from(camera.clone(), &inside, Side::Head), PANE);
    let place = in_row(0, 2, false);
    let top = corners_from(&camera, place, &SQUARE, place.height);
    let there = CUBE.gamma_multiply(1.7 * 0.71825 - 0.3);
    assert_eq!(solid_at(&shapes, &top), Some(there));
    let arrows = arrows_with_colours(&shapes);
    assert_eq!(arrows[0].1.color, ARROW.gamma_multiply(1.7 * 0.71825 - 0.3));
    // Before that, nothing.
    let camera = Camera {
        size: 0.44,
        ..camera
    };
    let shapes = self::shapes(&mut from(camera.clone(), &inside, Side::Head), PANE);
    let top = corners_from(&camera, place, &SQUARE, place.height);
    assert_eq!(solid_at(&shapes, &top), None);
}

/// 300 sheets are 0.104 deep each, so less than a point in front of the Function.
#[test]
fn what_is_less_than_a_point_deep_is_not_drawn_until_it_is_nearer() {
    let inside = same(made(300, &[], false));
    let count = |size| {
        let camera = Camera {
            size,
            x: 6.0,
            ..on(&claims())
        };
        let shapes = shapes(&mut from(camera, &inside, Side::Head), PANE);
        let is_sheet = |mesh: &&Mesh| mesh.vertices.iter().any(|it| it.color == SHEET);
        meshes(&shapes).filter(is_sheet).count()
    };
    // A unit has 4.72 points at 1, and a sheet is 0.8 of its depth high on screen.
    assert_eq!([count(1.0), count(2.4)], [0, 0]);
    assert!(count(2.6) > 50, "{}", count(2.6));
}

/// By D-137 the sides of 40 sheets are higher than the way from one to the next.
#[test]
fn many_sheets_are_drawn_from_the_back_to_the_front() {
    for count in [14, 40] {
        let shapes = shapes(&mut with(&same(made(count, &[], false)), Side::Head), PANE);
        for at in 0..count {
            let place = takes(at, count);
            let top = corners(place, &SLANTED, 2.0);
            let middle = top[0].lerp(top[1], 0.5) + vec2(0.0, 0.5);
            let drawn = meshes(&shapes).rev().find(|mesh| covers(mesh, middle));
            assert!(has_corners(drawn.unwrap(), &top), "{at} of {count}");
        }
    }
}

/// There the way from one step to the next is less than an arrow stops before one elsewhere.
#[test]
fn arrows_between_many_small_steps_point_the_right_way() {
    let steps = |symbol| {
        let steps: Vec<_> = (0..2_000).map(|_| (symbol, "f")).collect();
        made(0, &steps, false)
    };
    let inside = whole(steps(Symbol::Cube), steps(Symbol::Wedge));
    let camera = Camera {
        size: 1.6,
        ..on(&claims())
    };
    let shapes = shapes(&mut from(camera, &inside, Side::Base), PANE);
    let in_row = arrows_with_colours(&shapes).into_iter();
    let in_row: Vec<_> = in_row.filter(|(_, it)| it.color == ARROW).collect();
    assert!(in_row.len() > 500, "{}", in_row.len());
    for ([from, to], _) in in_row {
        assert!(to.x > from.x, "{from} {to}");
    }
}

/// With 2,000 steps in each Commit and none the same, one is 0.35 of 60 deep, and an arrow is half as
/// long as the 0.23 of 100 between two.
#[test]
fn steps_too_small_to_be_seen_have_no_arrows_and_nor_have_those_too_near() {
    let steps = |symbol| {
        let steps: Vec<_> = (0..2_000).map(|_| (symbol, "f")).collect();
        made(0, &steps, false)
    };
    let inside = whole(steps(Symbol::Cube), steps(Symbol::Wedge));
    let count = |size| {
        let camera = Camera {
            size,
            ..on(&claims())
        };
        let shapes = shapes(&mut from(camera, &inside, Side::Base), PANE);
        arrows(&shapes).len()
    };
    // Those that are left lead from a row to the next one.
    assert_eq!([0.5, 1.0, 1.2].map(count), [0, 28, 28]);
    assert!(count(2.5) > 100, "{}", count(2.5));
}

#[test]
fn a_part_outside_the_pane_is_not_drawn() {
    let inside = same(made(1, &[(Symbol::Cube, "f")], true));
    let camera = Camera {
        size: 6.0,
        x: 26.0,
        ..on(&claims())
    };
    let shapes = shapes(&mut from(camera, &inside, Side::Head), PANE);
    let colours: BTreeSet<_> = meshes(&shapes)
        .flat_map(|mesh| mesh.vertices.iter().map(|it| it.color.to_array()))
        .collect();
    assert!(colours.contains(&CUBE.to_array()));
    assert!(!colours.contains(&SHEET.to_array()));
}

/// All that can be seen of a Function's own floor, as solids by the places of the Core.
fn standing(inside: &InsideInPlace, camera: &Camera) -> (Vec<(Solid, bool)>, by_hand::Screen) {
    let (function, screen) = function(camera);
    let sheets = inside.placed.takes.iter().chain(&inside.placed.gives);
    let sheets = sheets.map(|it| (it.place, SLANTED.to_vec(), false));
    let steps = inside.placed.steps.iter();
    let steps = steps.map(|it| (it.place, outline_of(it.symbol), it.symbol == Symbol::Funnel));
    let all = sheets.chain(steps).map(|(place, outline, is_funnel)| {
        (by_hand::on_floor_of(&function, place, &outline), is_funnel)
    });
    (all.collect(), screen)
}

proptest! {
    #![proptest_config(ProptestConfig {
        failure_persistence: None,
        ..ProptestConfig::with_cases(64)
    })]

    /// Whatever is inside, each part that the shown Commit has is a solid and each other one is
    /// dashed, and the one that is drawn last is the one in front.
    #[test]
    fn every_part_is_at_its_place_and_in_order(
        base in any_inside(),
        head in any_inside(),
        more in 0..12_usize,
        inputs in prop_oneof![Just(0_usize), 1..50_usize],
        side in prop_oneof![Just(Side::Base), Just(Side::Head)],
    ) {
        // Some more on the first floor, so that there are rows behind rows, and sheets so close to
        // each other that they hide some of those behind them.
        let [base, head] = [base, head].map(|mut parts| {
            let number = count(&parts.steps) + 1;
            parts.steps.extend((0..more).map(|at| {
                let number = number + at as u32;
                step(number, SYMBOLS[2 + at % 3], "more", number)
            }));
            parts.takes.extend((0..inputs).map(|_| input_of("more", "T")));
            Inside::new(generated_lines(), parts).unwrap()
        });
        let inside = opened(Sides::Both { base, head });
        let camera = on(&claims());
        let (all, screen) = standing(&inside, &camera);
        let shapes = shapes(&mut with(&OpenedFunction::Whole(inside.clone()), side), PANE);
        let changes = inside.placed.takes.iter().map(|it| it.change);
        let changes = changes.chain(inside.placed.gives.iter().map(|it| it.change));
        let changes = changes.chain(inside.placed.steps.iter().map(|it| it.change));
        let mut there = vec![];
        for (it, change) in all.iter().zip(changes) {
            use service::api::inside::Change;
            let is_lacking = match side {
                Side::Base => change == Change::OnlyHead,
                Side::Head => change == Change::OnlyBase,
            };
            let top = screen.top(&it.0);
            prop_assert_eq!(solid_at(&shapes, &top).is_none(), is_lacking);
            prop_assert_eq!(has_dashes_at(&shapes, &top), is_lacking);
            if !is_lacking {
                there.push(it);
            }
        }
        for (x, y) in (0..40).flat_map(|x| (0..40).map(move |y| (x, y))) {
            let point = pos2(x as f32 * 14.6 + 0.3, y as f32 * 15.1 + 0.7);
            let rays = [vec2(0.0, 0.0), vec2(0.5, 0.5), vec2(-0.5, 0.5), vec2(0.5, -0.5), vec2(-0.5, -0.5)];
            let seen = rays.map(|by| {
                let met = there.iter().filter_map(|it| Some((screen.meets(point + by, &it.0)?, *it)));
                met.max_by(|one, other| one.0.total_cmp(&other.0))
            });
            let Some((up, (solid, is_funnel))) = seen[0] else { continue };
            let is_one = seen.iter().all(|it| it.is_some_and(|it| std::ptr::eq(&it.1.0, solid)));
            // The sides of a funnel lie further in than those of a prism.
            if !is_one || (*is_funnel && up < solid.height * 0.999) {
                continue;
            }
            let drawn = meshes(&shapes).rev().find(|mesh| covers(mesh, point));
            let is_it = drawn.is_some_and(|mesh| has_corners(mesh, &screen.top(solid)));
            prop_assert!(is_it, "at {point}");
        }
    }
}

/// How many steps these are with all that are inside them.
fn count(steps: &[InnerStep]) -> u32 {
    let each = steps.iter().map(|it| {
        let ways: u32 = it.ways.iter().map(|way| count(&way.steps)).sum();
        1 + count(&it.inside) + ways
    });
    each.sum()
}
