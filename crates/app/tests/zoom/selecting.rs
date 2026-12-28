//! Selecting a part of a Function by hand (D-150, D-174).

use core_rules::inside::{Inside, InsideParts, NotOpened, Sides, Symbol};
use egui::epaint::ColorMode;
use egui::{Event, Key, MouseWheelSource};
use service::api::inside::OpenedFunction;
use service::world::Place;

use super::hand::{Hand, wheel};
use super::in_and_out::{calls, claims};
use super::inside::{claims_of_565, corners_from, from, in_row, made, opened, same, takes, whole};
use super::insides::generated_lines;
use super::uses::{CHECKED, DECISION, FILTER, NEW, ONCE, middle, parts};
use super::*;

fn on_claims() -> Hand {
    let inside = OpenedFunction::Whole(claims_of_565());
    Hand::on(from(on(&claims()), &inside, Side::Head), PANE)
}

/// The part with the white line around it, of those that stand here.
fn selected_of(hand: &Hand, parts: &[Place]) -> Option<usize> {
    let mut around = hand.shapes().iter().filter_map(|shape| match shape {
        Shape::Path(path)
            if path.stroke.color == ColorMode::Solid(look::SELECTED)
                && path.stroke.width == 2.0 =>
        {
            Some(Rect::from_points(&path.points))
        }
        _ => None,
    });
    let line = around.next()?;
    assert_eq!(around.next(), None);
    let at = |place: Place| {
        let camera = hand.zoom.camera();
        let all = [[0.0, 0.0], [1.0, 0.0], [1.0, 1.0], [0.0, 1.0]];
        let up = [0.0, place.height].map(|up| corners_from(camera, place, &all, up));
        Rect::from_points(&up.concat())
    };
    // It runs three points from what it is around, which of a dashed part is the top alone.
    let is_it = |place: &Place| {
        let place = at(*place);
        let by = line.center() - place.center();
        by.x.abs() < 4.0 && by.y.abs() < 12.0 && line.width() < place.width() + 14.0
    };
    let found = parts.iter().position(is_it);
    assert!(found.is_some(), "a line around nothing: {line:?}");
    found
}

fn selected(hand: &Hand) -> Option<usize> {
    selected_of(hand, &parts())
}

/// Selects this part of the floor you are in front of: with a click, or by going into it and out.
pub fn selects(hand: &mut Hand, part: Place) {
    hand.clicks(middle(part));
    if hand.zoom.is_moving() {
        hand.arrives();
        hand.types(Key::Escape);
        hand.arrives();
    }
}

#[test]
fn a_click_selects_each_part_without_a_floor_and_one_beside_them_none() {
    let mut hand = on_claims();
    assert_eq!(selected(&hand), None);
    // What has a floor is gone into.
    let selectable = parts()
        .into_iter()
        .enumerate()
        .filter(|(number, _)| ![DECISION, FILTER].contains(number));
    for (number, part) in selectable {
        let before = hand.zoom.camera().clone();
        assert_eq!(hand.clicks_alone(middle(part)), Pressed::default());
        assert_eq!(selected(&hand), Some(number));
        // The window hears of things only.
        assert_eq!(hand.zoom.selected(), None);
        assert_eq!(*hand.zoom.camera(), before);
        assert!(!hand.zoom.is_moving());
    }
    // On the floor, in front of the steps.
    let beside = middle(Place {
        y: 50.0,
        height: 0.0,
        ..parts()[5]
    });
    assert_eq!(hand.clicks_alone(beside), Pressed::default());
    assert_eq!(selected(&hand), None);
}

/// A dashed one is clicked on its top, as a thing is.
#[test]
fn a_part_that_is_missing_is_selected_too() {
    let mut hand = on_claims();
    hand.zoom.show_side(Side::Base);
    let once = parts()[ONCE];
    hand.clicks(middle(once));
    assert_eq!(selected(&hand), Some(ONCE));
    // Where its front would be is the floor.
    let front = corners_from(hand.zoom.camera(), once, &[[0.5, 1.0]], once.height / 2.0)[0];
    hand.clicks_alone(front);
    assert_eq!(selected(&hand), None);
}

/// Its head stands over what is behind the part.
#[test]
fn a_pin_belongs_to_its_part() {
    let mut head = made(1, &[(Symbol::Cube, "a"), (Symbol::Cube, "b")], false);
    let base = head.clone();
    head.steps[1].uses = [super::insides::input(1)].into();
    let places = [takes(0, 1), in_row(0, 2, false), in_row(1, 2, false)];
    let mut hand = Hand::on(from(on(&claims()), &whole(base, head), Side::Head), PANE);
    let pins = pins::pins(&hand.shapes()[1..]);
    let pin = pins.iter().find(|pin| pin.number.is_empty()).unwrap();
    hand.clicks(pin.head.center_top() + vec2(0.0, 1.0));
    assert_eq!(selected_of(&hand, &places), Some(2));
}

#[test]
fn an_arrow_selects_the_next_part_that_way() {
    use Key::{ArrowDown, ArrowLeft, ArrowRight, ArrowUp};
    let mut hand = on_claims();
    hand.clicks_for_focus(pos2(1.0, 1.0));
    hand.zoom.select(None);
    for (key, expected) in [
        // The nearest to the middle of the floor, which is `checked_add`.
        (ArrowRight, 5),
        (ArrowRight, 6),
        (ArrowRight, 7),
        (ArrowRight, 8),
        (ArrowRight, 8),
        (ArrowLeft, 7),
        (ArrowLeft, 6),
        (ArrowLeft, 5),
        (ArrowLeft, 4),
        (ArrowLeft, 3),
        (ArrowLeft, 1),
        (ArrowUp, 0),
        (ArrowDown, 1),
        (ArrowDown, 2),
        (ArrowDown, 2),
    ] {
        assert_eq!(hand.types(key), Pressed::default());
        hand.waits();
        assert_eq!(selected(&hand), Some(expected), "{key:?}");
    }
}

/// Two Functions beside each other in one File, each more than half open, and the map in the first.
const BESIDE: [&str; 2] = [
    "function:app/src/both.rs//changes",
    "function:app/src/both.rs//stays",
];

fn beside_each_other() -> Hand {
    let camera = Camera {
        size: 0.6,
        x: 0.1,
        ..on(BESIDE[0])
    };
    let mut zoom = zoom(&EDITED, camera, Side::Head);
    for function in BESIDE {
        zoom.show_inside(read(&id(function), &OpenedFunction::Whole(claims_of_565())));
    }
    Hand::on(zoom, PANE)
}

/// Where the middle of a part's top is in this Function.
fn part_in(hand: &Hand, function: &str, part: Place) -> Pos2 {
    let (all, screen) = solids(&EDITED, hand.zoom.camera(), PANE);
    let function = all.iter().find(|it| it.id == id(function)).unwrap();
    let solid = by_hand::on_floor_of(function, part, &[[0.5, 0.5]]);
    screen.top(&solid)[0]
}

#[test]
fn a_click_on_a_part_of_the_function_beside_yours_goes_into_that() {
    let mut hand = beside_each_other();
    let new = part_in(&hand, BESIDE[1], parts()[NEW]);
    let pressed = hand.clicks(new);
    assert_eq!(pressed.gone_into, Some(id(BESIDE[1])));
    hand.arrives();
    assert_eq!(selected(&hand), None);
}

/// The same numbers stand for other parts there.
#[test]
fn what_is_selected_in_one_function_says_nothing_of_another() {
    let mut hand = beside_each_other();
    let new = part_in(&hand, BESIDE[0], parts()[NEW]);
    hand.clicks_for_focus(new);
    // Both are half open, so what is on their floors is only partly there yet.
    let heads = hand.shapes().iter().filter(|shape| {
        matches!(shape, Shape::Path(path)
            if path.points.len() == 3 && path.fill.r() == path.fill.b())
    });
    // The heads of its four white lines, and none in the other Function.
    assert_eq!(heads.count(), 4);

    // An arrow starts from the middle of the floor you are on.
    hand.zoom.look_from(on(BESIDE[1]));
    hand.waits();
    hand.types(Key::ArrowRight);
    hand.waits();
    let checked = part_in(&hand, BESIDE[1], parts()[CHECKED]);
    let line = hand.shapes().iter().find_map(|shape| match shape {
        Shape::Path(path) if path.stroke.color == ColorMode::Solid(look::SELECTED) => {
            Some(Rect::from_points(&path.points))
        }
        _ => None,
    });
    assert!(line.unwrap().contains(checked));
}

/// It is brought into the pane, as a thing is.
#[test]
fn an_arrow_moves_the_map_no_further_than_it_takes() {
    let mut hand = on_claims();
    selects(&mut hand, parts()[DECISION]);
    let camera = Camera {
        x: 0.2,
        size: 3.0,
        ..on(&claims())
    };
    hand.zoom.look_from(camera.clone());
    hand.waits();
    for _ in 0..4 {
        hand.types(Key::ArrowRight);
    }
    hand.waits();
    assert_eq!(selected(&hand), Some(7));
    let new = parts()[7];
    let now = hand.zoom.camera();
    let square = [[0.0, 0.0], [1.0, 0.0], [1.0, 1.0], [0.0, 1.0]];
    let corners = [0.0, new.height].map(|up| corners_from(now, new, &square, up));
    let pane = Rect::from_min_size(Pos2::ZERO, PANE).shrink(7.0);
    assert!(corners.concat().iter().all(|at| pane.contains(*at)));
    assert!(now.size == camera.size && now.on == camera.on);
}

#[test]
fn plus_and_minus_keep_the_selected_part_where_it_is() {
    let mut hand = on_claims();
    let part = parts()[7];
    let on_ground = |hand: &Hand| corners_from(hand.zoom.camera(), part, &[[0.5, 0.5]], 0.0)[0];
    hand.clicks_for_focus(middle(part));
    let before = on_ground(&hand);
    for (key, size) in [(Key::Plus, 1.25), (Key::Plus, 1.5625), (Key::Minus, 1.25)] {
        hand.types(key);
        hand.waits();
        assert!((hand.zoom.camera().size - size).abs() < 1e-9);
        assert!(on_ground(&hand).distance(before) < 0.1);
        assert_eq!(selected(&hand), Some(7));
    }
}

/// Without steps on it, the floor may be four times as wide as the pane. With them the narrowest
/// of them may be as wide.
#[test]
fn the_narrowest_part_can_fill_the_pane() {
    let size = |inside: Option<&OpenedFunction>| {
        let mut zoom = zoom(&OF_565, on(&claims()), Side::Head);
        if let Some(inside) = inside {
            zoom.show_inside(read(&id(&claims()), inside));
        }
        let mut hand = Hand::on(zoom, PANE);
        for _ in 0..20 {
            let at = middle(parts()[5]);
            hand.frame(vec![
                Event::PointerMoved(at),
                wheel(MouseWheelSource::Wheel, vec2(0.0, 200.0)),
            ]);
        }
        hand.zoom.camera().size
    };
    let nearest = size(Some(&OpenedFunction::Whole(claims_of_565())));
    // A step of five is 0.7 of 14.4 wide, and what goes in 12.
    let expected = 4.0_f64;
    assert!((size(None) - expected).abs() < 1e-9);
    assert!(
        (nearest * 0.7 * 14.4 / 100.0 - 1.0).abs() < 0.2,
        "{nearest}"
    );
    let empty = same(made(0, &[], false));
    assert!((size(Some(&empty)) - expected).abs() < 1e-9);
}

#[test]
fn the_other_keys_are_those_of_the_function() {
    let mut hand = on_claims();
    hand.clicks_for_focus(middle(parts()[7]));
    let pressed = hand.types(Key::Space);
    assert_eq!(pressed.switched, [id(&claims())]);
    // Going into a step comes with APP-0023.
    assert_eq!(hand.types(Key::Enter), Pressed::default());
    hand.waits();
    assert_eq!(selected(&hand), Some(7));
    let pressed = hand.types(Key::Escape);
    assert_eq!(pressed.gone_into, Some(id(&calls())));
    assert_eq!(pressed.selected, Some(id(&claims())));
    assert_eq!(hand.zoom.selected(), Some(&id(&claims())));
}

#[test]
fn a_part_that_cannot_be_seen_any_more_is_not_selected() {
    let parts_of = |count| made(count, &[(Symbol::Cube, "a")], false);
    let inside = Inside::new(generated_lines(), parts_of(1)).unwrap();
    let in_part = |missing| OpenedFunction::InPart {
        inside: opened(match missing {
            Side::Base => Sides::Head(inside.clone()),
            Side::Head => Sides::Base(inside.clone()),
        }),
        missing,
        reason: NotOpened::NotUnderstood,
    };
    let places = [takes(0, 1), in_row(0, 1, false)];
    let on_cube = |inside: &OpenedFunction, side| {
        let mut hand = Hand::on(from(on(&claims()), inside, side), PANE);
        hand.clicks_for_focus(middle(places[1]));
        assert_eq!(selected_of(&hand, &places), Some(1));
        hand
    };
    let is_selected = |hand: &mut Hand| {
        hand.waits();
        selected_of(hand, &places).is_some()
    };
    let both = same(parts_of(1));

    // The other Commit, by the key and by the window.
    for (inside, stays) in [(&in_part(Side::Base), false), (&both, true)] {
        let mut hand = on_cube(inside, Side::Head);
        hand.types(Key::B);
        hand.types(Key::B);
        assert_eq!(is_selected(&mut hand), stays);
        let mut hand = on_cube(inside, Side::Head);
        hand.zoom.show_side(Side::Base);
        hand.zoom.show_side(Side::Head);
        assert_eq!(is_selected(&mut hand), stays);
        // And by the buttons above the map.
        let mut hand = on_cube(inside, Side::Head);
        hand.has_way = true;
        hand.waits();
        for button in ["Before", "After"] {
            hand.clicks_alone(way::place_of(&hand, button).center());
        }
        hand.has_way = false;
        assert_eq!(is_selected(&mut hand), stays);
    }
    // Another answer for this Function, or two for others.
    let others = ["Call::new", "Calls::new"];
    let functions: Vec<_> = OF_565
        .groups
        .iter()
        .flat_map(|group| &group.files)
        .flat_map(|file| &file.functions)
        .map(|function| function.thing.id.clone())
        .filter(|other| *other != id(&claims()))
        .take(others.len())
        .collect();
    let mut hand = on_cube(&both, Side::Head);
    hand.zoom.show_inside(read(&functions[0], &both));
    assert!(is_selected(&mut hand));
    hand.zoom.look_from(on(&calls()));
    hand.zoom.show_inside(read(&functions[1], &both));
    // On the floor of the File the words are for nobody inside.
    hand.waits();
    assert_eq!(hand.types(Key::Space), Pressed::default());
    hand.zoom.look_from(on(&claims()));
    hand.zoom.show_inside(read(&id(&claims()), &both));
    assert!(!is_selected(&mut hand));
    let mut hand = on_cube(&both, Side::Head);
    hand.zoom.show_inside(read(&id(&claims()), &both));
    assert!(!is_selected(&mut hand));
}

/// The button goes down on what was drawn, and comes up before the map is drawn again.
#[test]
fn a_click_while_an_answer_comes_selects_nothing_of_the_old_one() {
    let in_part = |inside: InsideParts| OpenedFunction::InPart {
        inside: opened(Sides::Head(Inside::new(generated_lines(), inside).unwrap())),
        missing: Side::Base,
        reason: NotOpened::NotUnderstood,
    };
    let one = made(0, &[(Symbol::Cube, "a")], false);
    let two = made(1, &[(Symbol::Cube, "a")], false);
    let cube = in_row(0, 1, false);
    let clicked = |change: &dyn Fn(&mut Zoom)| {
        let mut hand = Hand::on(from(on(&claims()), &in_part(one.clone()), Side::Head), PANE);
        hand.presses(middle(cube));
        change(&mut hand.zoom);
        hand.lets_go(middle(cube));
        hand.zoom.show_side(Side::Head);
        hand.waits();
        selected_of(&hand, &[cube, takes(0, 1)])
    };
    assert_eq!(clicked(&|_| {}), Some(0));
    let anew = in_part(two);
    assert_eq!(
        clicked(&|zoom| zoom.show_inside(read(&id(&claims()), &anew))),
        None
    );
    assert_eq!(clicked(&|zoom| zoom.show_side(Side::Base)), None);
}

/// Both Commits have it on the map, and what is known of its steps has nothing to do with that.
#[test]
fn a_function_stays_selected_when_the_other_version_or_an_answer_comes() {
    let mut hand = Hand::on(zoom(&OF_565, on(&calls()), Side::Head), PANE);
    hand.clicks_for_focus(pos2(1.0, 1.0));
    hand.zoom.select(Some(id(&claims())));
    hand.types(Key::B);
    assert_eq!(hand.zoom.selected(), Some(&id(&claims())));
    let opened = OpenedFunction::Whole(claims_of_565());
    hand.zoom.show_inside(read(&id(&claims()), &opened));
    assert_eq!(hand.zoom.selected(), Some(&id(&claims())));
}
