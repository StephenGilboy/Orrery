//! A value that is followed, as the map shows it, and what a press does meanwhile (D-184, D-190).

use app::zoom::{Following, Move};
use core_rules::inside::{InsideParts, Symbol};
use core_rules::world::Presence;
use egui::accesskit::Action;
use egui::{Event, Key, Modifiers, MouseWheelSource};
use service::api::inside::{InnerPath, OpenedFunction};

use super::hand::{Hand, pressed, pressed_with, wheel};
use super::in_and_out::{COUNTERPOINT, claims};
use super::inside::{
    arrows_with_colours, corners, in_row, made, near, outline_of, same, solid_at, takes, with,
};
use super::steps::{EACH, at, cube, focused, in_step, middle_of, nested, of, on_step, path, using};
use super::uses::{middle, used};
use super::way::asks;
use super::*;

const FAINT: f32 = 0.22;

pub fn following(faint: &[&[u32]]) -> Option<Following> {
    Some(Following {
        function: id(&claims()),
        faint: faint.iter().map(|step| path(step)).collect(),
    })
}

fn moves(moves: &[Move]) -> Pressed {
    Pressed {
        moves: moves.to_vec(),
        ..Pressed::default()
    }
}

/// The steps of `nested` with the focus on the map, of which the first and the last don't count.
fn followed() -> Hand {
    let mut hand = focused(on(&claims()), &same(nested()), Side::Head);
    hand.zoom.follow(following(&[&[1], &[3]]));
    hand.waits();
    hand
}

fn step_in_row(at: usize) -> Pos2 {
    middle(in_row(at, 3, false))
}

/// Three steps in a row, each of which uses the one before.
fn chain() -> OpenedFunction {
    same(of(vec![
        cube("a"),
        using("b", &[super::insides::from_step(1)]),
        using("c", &[super::insides::from_step(2)]),
    ]))
}

pub fn is_part_of(faint: Color32, whole: Color32) -> bool {
    let near = |a: u8, b: u8| (f32::from(a) - f32::from(b) * FAINT).abs() <= 2.0;
    (0..4).all(|at| near(faint.to_array()[at], whole.to_array()[at]))
}

/// A row of a name on the map.
#[derive(Debug)]
struct Row {
    text: String,
    place: Rect,
    colour: Color32,
}

fn lines(shapes: &[Shape]) -> Vec<Row> {
    let row = |shape: &Shape| match shape {
        Shape::Text(it) => Some(Row {
            text: it.galley.text().to_owned(),
            place: it.galley.rect.translate(it.pos.to_vec2()),
            colour: it.galley.job.sections[0].format.color,
        }),
        _ => None,
    };
    shapes.iter().filter_map(row).collect()
}

/// Whether the same is drawn. Where the letters are in the font's image differs from time to time.
fn is_same(one: &[Shape], other: &[Shape]) -> bool {
    let alike = |(a, b): (&Shape, &Shape)| match (a, b) {
        (Shape::Text(a), Shape::Text(b)) => a.pos == b.pos && a.galley.job == b.galley.job,
        _ => a == b,
    };
    one.len() == other.len() && one.iter().zip(other).all(alike)
}

// What is seen.

#[test]
fn steps_that_have_nothing_to_do_with_the_value_are_faint_with_their_arrows_and_names() {
    let mut zoom = with(&chain(), Side::Head);
    let before = shapes(&mut zoom, PANE);
    zoom.follow(following(&[&[1]]));
    let after = shapes(&mut zoom, PANE);
    for step in 0..3 {
        let place = in_row(step, 3, false);
        let top = corners(place, &outline_of(Symbol::Cube), place.height);
        let [was, is] = [&before, &after].map(|shapes| solid_at(shapes, &top).unwrap());
        assert_eq!(is_part_of(is, was), step == 0, "{step}: {is:?} {was:?}");
        assert_eq!(is == was, step != 0);
    }
    let [was, is] = [&before, &after].map(|shapes| arrows_with_colours(shapes));
    // From the first to the second, then to the third, and then to what comes out.
    assert_eq!(was.len(), 3);
    for (at, ((_, was), (_, is))) in was.iter().zip(&is).enumerate() {
        assert_eq!(is_part_of(is.color, was.color), at == 0, "{at}");
        assert_eq!(is == was, at != 0);
    }
    let colour = |shapes: &[Shape], name: &str| {
        let line = lines(shapes).into_iter().find(|it| it.text == name);
        line.unwrap().colour
    };
    for name in ["a", "b", "c"] {
        let [was, is] = [&before, &after].map(|shapes| colour(shapes, name));
        assert_eq!(is_part_of(is, was), name == "a", "{name}");
    }
    // An arrow to a faint one is faint too.
    zoom.follow(following(&[&[2]]));
    let is = arrows_with_colours(&shapes(&mut zoom, PANE));
    let are_faint: Vec<_> = was.iter().zip(&is).map(|(was, is)| is != was).collect();
    assert_eq!(are_faint, [true, true, false]);
    // Of another Function nothing is faint, and nothing is if every step is gone through.
    let other = Following {
        function: id(COUNTERPOINT),
        ..following(&[&[1]]).unwrap()
    };
    for following in [Some(other), following(&[]), None] {
        zoom.follow(following);
        assert!(is_same(&shapes(&mut zoom, PANE), &before));
    }
}

#[test]
fn a_line_to_a_faint_step_is_faint() {
    let ends = |shapes: &[Shape]| {
        used(shapes)
            .into_iter()
            .map(|it| it.ends)
            .collect::<Vec<_>>()
    };
    let mut zoom = with(&chain(), Side::Head);
    zoom.select_step(&id(&claims()), Some(&path(&[2])));
    let both = ends(&shapes(&mut zoom, PANE));
    assert_eq!(both.len(), 2);
    // `used` finds those that are wholly there.
    for (faint, left) in [(1, step_in_row(2)), (3, step_in_row(1))] {
        zoom.follow(following(&[&[faint]]));
        let ends = ends(&shapes(&mut zoom, PANE));
        assert_eq!(ends.len(), 1);
        assert!(near(ends[0][1], left), "{ends:?}");
    }
}

/// The sheets stand so close that there is no room below one but the last.
#[test]
fn each_input_has_its_name_on_its_sheet_or_below_it() {
    let mut parts = made(6, &[(Symbol::Cube, "f")], true);
    let names = ["ctx", "gate", "slug", "version", "replaces_all", "slot"];
    for (input, name) in parts.takes.iter_mut().zip(names) {
        input.name = super::insides::text(name);
    }
    for (side, opened) in [
        (Side::Head, same(parts.clone())),
        (Side::Base, only_head(&parts)),
    ] {
        let drawn = lines(&shapes(&mut with(&opened, side), PANE));
        for (at, name) in names.into_iter().enumerate() {
            let place = takes(at, 6);
            let top = corners(place, &super::inside::SQUARE, place.height);
            let its = drawn.iter().find(|line| {
                let start = line.text.trim_end_matches('…');
                !start.is_empty() && name.starts_with(start)
            });
            let Some(its) = its else {
                panic!("{side:?} {name}: {drawn:?}");
            };
            let around = Rect::from_points(&top);
            if at < 5 {
                assert!(around.contains_rect(its.place), "{name}");
                assert!(near(its.place.center(), around.center()));
                let colour = [look::ON_MAP, look::TEXT][usize::from(side == Side::Head)];
                assert_eq!(its.colour, colour);
            } else {
                assert!(its.place.min.y > around.max.y, "{name}");
            }
            assert_eq!(its.text.ends_with('…'), name == "replaces_all");
        }
    }
}

/// The inputs came with the change, so before it each is an outline without a colour behind it.
fn only_head(head: &InsideParts) -> OpenedFunction {
    let base = InsideParts {
        takes: vec![],
        ..head.clone()
    };
    super::inside::whole(base, head.clone())
}

/// Nor does a sheet have one that is higher than it, or one that isn't whole in the pane.
#[test]
fn a_sheet_that_is_too_small_or_not_wholly_there_has_no_name_on_it() {
    let row = 13.0;
    for of in [6, 12, 20, 40] {
        let mut parts = made(of, &[(Symbol::Cube, "f")], true);
        for (at, input) in parts.takes.iter_mut().enumerate() {
            input.name = super::insides::text(&format!("i{at}"));
        }
        let drawn = lines(&shapes(&mut with(&same(parts), Side::Head), PANE));
        for at in 0..of - 1 {
            let place = takes(at, of);
            let top = Rect::from_points(&corners(place, &super::inside::SQUARE, place.height));
            let its = drawn.iter().find(|it| it.text == format!("i{at}"));
            assert_eq!(its.is_some(), top.height() >= row, "{at} of {of}: {top}");
        }
    }
    let mut parts = made(6, &[(Symbol::Cube, "f")], true);
    for input in &mut parts.takes {
        input.name = super::insides::text("an_input");
    }
    let mut zoom = with(&same(parts), Side::Head);
    let pane = Rect::from_min_size(Pos2::ZERO, PANE);
    let mut counts = BTreeSet::new();
    for x in 50..62 {
        zoom.look_from(Camera {
            x: f64::from(x),
            ..on(&claims())
        });
        let drawn = lines(&shapes(&mut zoom, PANE));
        let names = drawn.iter().filter(|it| it.text.starts_with("an"));
        assert!(names.clone().all(|it| pane.contains_rect(it.place)));
        counts.insert(names.count());
    }
    assert!(counts.len() > 2, "{counts:?}");
}

/// The name of a step that belongs to the value may stand over one that doesn't, and has its room
/// before that one's name.
#[test]
fn a_step_of_the_value_has_the_room_that_faint_ones_leave() {
    let long = "first_second_third_fourth";
    let steps = |below: &str| {
        let step = |at: usize| cube(if at == 1 { long } else { below });
        of((0..18).map(step).collect())
    };
    // Those below it changed, so that otherwise their names would come first.
    let opened = super::inside::whole(steps("old"), steps("new"));
    let mut zoom = with(&opened, Side::Head);
    let rows = |zoom: &mut Zoom| {
        let drawn = lines(&shapes(zoom, PANE)).into_iter();
        let its = drawn
            .map(|it| it.text)
            .filter(|it| long.contains(it.trim_end_matches('…')));
        its.collect::<Vec<_>>()
    };
    assert!(rows(&mut zoom).concat().ends_with('…'));
    let others: Vec<_> = (1..=18).filter(|it| *it != 2).map(|it| [it]).collect();
    let others: Vec<&[u32]> = others.iter().map(|it| &it[..]).collect();
    zoom.follow(following(&others));
    assert_eq!(rows(&mut zoom).concat(), long);
}

#[test]
fn the_pin_of_a_faint_step_is_faint() {
    let mut zoom = with(&super::uses::all_use_more(), Side::Head);
    let whole = |zoom: &mut Zoom| {
        let shapes = shapes(zoom, PANE);
        let heads = shapes
            .iter()
            .filter(|it| matches!(it, Shape::Rect(it) if it.fill == look::CHANGED_EDGE));
        heads.count()
    };
    let before = whole(&mut zoom);
    zoom.follow(following(&[&[1], &[3]]));
    assert_eq!(whole(&mut zoom), before - 2);
}

// What a press does.

#[test]
fn a_click_on_a_step_is_for_the_walk_and_so_is_a_second_one() {
    let mut hand = followed();
    for (at, step) in [(0, 1), (EACH, 2), (2, 3)] {
        let its = path(&[step]);
        assert_eq!(
            hand.clicks_alone(step_in_row(at)),
            moves(&[Move::Step(its.clone())])
        );
        // The walk selects it and knows a second click from a first one. Nothing moves by itself.
        assert!(!hand.zoom.is_moving());
        hand.zoom.select_step(&id(&claims()), Some(&its));
        hand.waits();
        assert_eq!(
            hand.clicks_alone(step_in_row(at)),
            moves(&[Move::Step(its)])
        );
        assert!(!hand.zoom.is_moving());
    }
    // What goes in is no step, and the empty floor leaves the walk where it is.
    let selected = shapes(&mut hand.zoom, PANE);
    let empty = corners(in_row(0, 3, false), &[[0.5, 3.0]], 0.0)[0];
    assert_eq!(hand.clicks_alone(empty), Pressed::default());
    assert!(is_same(&shapes(&mut hand.zoom, PANE), &selected));
    // Without a value a click goes in, as always, and also if it is followed elsewhere.
    let elsewhere = Following {
        function: id(COUNTERPOINT),
        ..following(&[]).unwrap()
    };
    for following in [None, Some(elsewhere)] {
        let mut hand = followed();
        hand.zoom.follow(following);
        assert_eq!(hand.clicks_alone(step_in_row(EACH)), Pressed::default());
        hand.arrives();
        assert_eq!(*hand.zoom.camera(), in_step(&[2]));
    }
}

#[test]
fn the_keys_of_the_walk() {
    let mut hand = followed();
    assert_eq!(hand.types(Key::N), moves(&[Move::Next]));
    assert_eq!(hand.types(Key::P), moves(&[Move::Back]));
    assert_eq!(hand.types(Key::Enter), Pressed::default());
    for step in [1, 2] {
        hand.zoom.select_step(&id(&claims()), Some(&path(&[step])));
        assert_eq!(hand.types(Key::Enter), moves(&[Move::Into(path(&[step]))]));
        assert!(!hand.zoom.is_moving());
    }
    // The arrows select, and the walk hears of it with Return alone.
    assert_eq!(hand.types(Key::ArrowRight), Pressed::default());
    assert_eq!(hand.types(Key::Enter), moves(&[Move::Into(path(&[3]))]));
    // Folding is for the diff, which isn't there.
    assert_eq!(hand.types(Key::Space), Pressed::default());
    for (key, its) in [(Key::N, Move::Next), (Key::P, Move::Back)] {
        // Held down it goes one stop on, and with another key it is none of the map's.
        assert_eq!(hand.frame(vec![pressed(key)]), moves(&[its]));
        assert_eq!(hand.frame(vec![pressed(key)]), Pressed::default());
        hand.types(key);
        let with = pressed_with(key, Modifiers::CTRL);
        assert_eq!(hand.frame(vec![with]), Pressed::default());
        hand.types(key);
    }
    hand.waits();
    hand.zoom.follow(None);
    for key in [Key::N, Key::P] {
        assert_eq!(hand.types(key), Pressed::default());
    }
    // Nor without the focus.
    let mut hand = Hand::on(with(&same(nested()), Side::Head), PANE);
    hand.zoom.follow(following(&[&[1]]));
    assert_eq!(hand.types(Key::N), Pressed::default());
}

#[test]
fn going_out_tells_the_walk_and_looking_around_does_not() {
    let mut hand = followed();
    hand.zoom.look_from(in_step(&[2, 2]));
    hand.waits();
    for floor in [Some(path(&[2])), None] {
        assert_eq!(hand.types(Key::Escape), moves(&[Move::Floor(floor)]));
        hand.arrives();
    }
    // Out of the Function there is no floor of it.
    let pressed = hand.types(Key::Escape);
    assert_eq!((pressed.moves, pressed.gone_into.is_some()), (vec![], true));
    let mut hand = followed();
    let from = hand.zoom.camera().clone();
    let turns = wheel(MouseWheelSource::Wheel, vec2(0.0, 40.0));
    assert_eq!(
        hand.frame(vec![Event::PointerMoved(step_in_row(EACH)), turns]),
        Pressed::default()
    );
    assert_eq!(hand.types(Key::Plus), Pressed::default());
    hand.arrives();
    assert_ne!(*hand.zoom.camera(), from);
}

/// From the floor in a step you see the parts around it too.
#[test]
fn a_press_on_the_row_above_or_beside_the_floor_leads_there() {
    let opened = same(nested());
    let mut hand = Hand::on(at(in_step(&[2]), &opened, Side::Head), PANE);
    hand.zoom.follow(following(&[&[2, 1]]));
    hand.waits();
    let inner = middle_of(&[in_row(EACH, 3, false)], on_step(1, 3));
    assert_eq!(
        hand.clicks_alone(inner),
        moves(&[Move::Step(path(&[2, 2]))])
    );
    let inner = middle_of(&[in_row(EACH, 3, false)], on_step(0, 3));
    assert_eq!(
        hand.clicks_alone(inner),
        moves(&[Move::Step(path(&[2, 1]))])
    );
}

/// What you see around the floor that you are on are the floors around it.
#[test]
fn a_click_on_a_floor_around_leads_out_to_it() {
    let opened = same(nested());
    for (from, floors) in [(&[2, 2][..], vec![Some(path(&[2]))]), (&[2], vec![None])] {
        let mut found = BTreeSet::new();
        for at in 0..58 {
            let camera = Camera {
                size: 0.6,
                ..in_step(from)
            };
            let mut hand = Hand::on(super::steps::at(camera, &opened, Side::Head), PANE);
            hand.zoom.follow(following(&[&[1]]));
            hand.waits();
            if hand.zoom.floor_in(&id(&claims())) != Some(Some(path(from))) {
                continue;
            }
            // Along the middle, where no other solid is.
            for its in hand.clicks_alone(pos2(at as f32 * 10.0 + 5.0, 440.0)).moves {
                match its {
                    Move::Floor(floor) => found.insert(floor),
                    other => panic!("{at}: {other:?}"),
                };
            }
        }
        assert_eq!(found, floors.into_iter().collect());
    }
}

/// A reader's press does what a click does.
#[test]
fn a_press_of_a_reader_is_for_the_walk() {
    let mut hand = followed();
    let tree = hand.tree().clone();
    let steps: Vec<_> = tree
        .nodes
        .iter()
        .filter(|(_, node)| node.label().is_some_and(|it| it.contains("each")))
        .map(|(id, _)| *id)
        .collect();
    let pressed = hand.frame(vec![asks(steps[0], Action::Click)]);
    assert_eq!(pressed, moves(&[Move::Step(path(&[2]))]));
}

// What the walk asks of the map.

#[test]
fn the_map_goes_to_the_floor_of_the_walk_and_brings_its_step_into_the_pane() {
    let mut hand = followed();
    let function = id(&claims());
    let on_map = |hand: &Hand| hand.zoom.floor_in(&id(&claims()));
    assert_eq!(on_map(&hand), Some(None));
    assert_eq!(hand.zoom.floor_in(&id(COUNTERPOINT)), None);
    hand.zoom.go_to_floor(&function, Some(&path(&[2])));
    assert!(hand.zoom.is_moving());
    // Where you are going counts.
    assert_eq!(on_map(&hand), Some(Some(path(&[2]))));
    hand.arrives();
    assert_eq!(*hand.zoom.camera(), in_step(&[2]));
    hand.zoom.go_to_floor(&function, None);
    hand.arrives();
    let front = hand.zoom.camera().clone();
    assert_eq!((&front.on, &front.step), (&function, &None));
    // A step that is in the pane moves nothing.
    hand.zoom.select_step(&function, Some(&path(&[1])));
    hand.zoom.go_to_floor(&function, None);
    hand.waits();
    let now = hand.zoom.camera();
    let moved = [now.x - front.x, now.y - front.y, now.size - front.size];
    assert!(moved.iter().all(|by| by.abs() < 1e-9), "{moved:?}");
    // One that you moved out of it comes back, on the same floor and as large as it was.
    let away = Camera {
        x: 95.0,
        size: 0.8,
        ..front
    };
    hand.zoom.look_from(away.clone());
    hand.waits();
    assert_eq!(on_map(&hand), Some(None));
    hand.zoom.go_to_floor(&function, None);
    hand.waits();
    let now = hand.zoom.camera().clone();
    assert!((now.size - away.size).abs() < 1e-9 && now.x < away.x);
    let place = in_row(0, 3, false);
    let top = by_hand::on_floor_of(&function_solid(), place, &super::inside::SQUARE);
    let (_, screen) = super::inside::function(&now);
    let pane = Rect::from_min_size(Pos2::ZERO, PANE);
    assert!(screen.top(&top).iter().all(|at| pane.contains(*at)));
    // And it is brought once, so you can look around again.
    hand.zoom.look_from(away.clone());
    hand.waits();
    assert_eq!(*hand.zoom.camera(), away);
}

fn function_solid() -> Solid {
    super::inside::function(&on(&claims())).0
}

#[test]
fn only_a_step_that_is_there_is_selected() {
    let mut zoom = with(&same(nested()), Side::Head);
    let function = id(&claims());
    let none = shapes(&mut zoom, PANE);
    let missing: [InnerPath; 3] = [path(&[4]), path(&[1, 1]), path(&[2, 9])];
    for step in &missing {
        zoom.select_step(&function, Some(step));
        assert!(is_same(&shapes(&mut zoom, PANE), &none));
    }
    zoom.select_step(&function, Some(&path(&[2])));
    assert!(!is_same(&shapes(&mut zoom, PANE), &none));
    zoom.select_step(&function, None);
    assert!(is_same(&shapes(&mut zoom, PANE), &none));
}

#[test]
fn the_map_gives_the_function_that_you_are_in() {
    let mut zoom = with(&same(nested()), Side::Base);
    assert_eq!(zoom.side(), Side::Base);
    let (function, presence, its) = zoom.opened().unwrap();
    assert_eq!((function, presence), (id(&claims()), Presence::InBoth));
    assert!(matches!(&*its.function, OpenedFunction::Whole(_)));
    assert!(its.sources.iter().all(Option::is_none));
    // Also from a step in it, but from nothing around it.
    zoom.look_from(in_step(&[2]));
    assert!(zoom.opened().is_some());
    zoom.look_from(on(COUNTERPOINT));
    assert!(zoom.opened().is_none());
    // And not before its steps are there.
    let mut zoom = Zoom::new(OF_565.clone(), "Polyphony");
    zoom.look_from(on(&claims()));
    assert!(zoom.opened().is_none());
}

/// Pressing `Next` twice doesn't make the map jump on its way.
#[test]
fn asking_again_on_the_way_changes_nothing() {
    let [mut once, mut twice] = [(); 2].map(|()| followed());
    let function = id(&claims());
    for hand in [&mut once, &mut twice] {
        hand.zoom.select_step(&function, Some(&path(&[2, 1])));
        hand.zoom.go_to_floor(&function, Some(&path(&[2])));
        hand.waits();
        hand.waits();
    }
    twice.zoom.go_to_floor(&function, Some(&path(&[2])));
    while once.zoom.is_moving() {
        once.waits();
        twice.waits();
        let [a, b] = [&once, &twice].map(|it| it.zoom.camera().clone());
        assert_eq!((&a.on, &a.step), (&b.on, &b.step));
        assert!((a.size - b.size).abs() < 1e-9 && (a.x - b.x).abs() < 1e-9);
    }
}
