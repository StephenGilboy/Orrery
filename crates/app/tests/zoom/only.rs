//! The map of one Function, as it opens from the list or the diff (D-199).

use app::zoom::{Following, Move};
use core_rules::inside::{NotOpened, Sides};
use egui::accesskit::Action;
use egui::{Event, Key, Modifiers, MouseWheelSource};
use service::api::StepNumber;
use service::api::inside::OpenedFunction;
use service::world::Place;

use super::asking::presses;
use super::below::{SIZE, below};
use super::hand::{Hand, button, pressed_with, wheel};
use super::in_and_out::{Done, calls, claims, does, done};
use super::inside::{SQUARE, in_row, same};
use super::steps::{EACH, NOT_CODE, cube, holding, in_step, nested, of, on_step, path};
use super::told::texts;
use super::uses::{middle, whole_claims};
use super::way::{asks, buttons, names, told};
use super::*;

const KEYS: &str = "Click or Return in   Esc out, then to the list   Arrows select   + − zoom   0 all   B before and after";

/// Of a small World, in which each Function that can be in one Commit alone is.
const GOES: &str = "function:app/src/both.rs//goes";
const COMES: &str = "function:app/src/both.rs//comes";

/// The map of `claims_for_routed` alone, with this in it.
fn only(opened: &OpenedFunction) -> Zoom {
    let mut zoom = Zoom::new(OF_565.clone(), "Polyphony");
    zoom.show_inside(read(&id(&claims()), opened));
    assert!(zoom.open_only(&id(&claims())));
    zoom
}

/// The same with the steps of `nested` and the focus on it.
fn focused() -> Hand {
    let mut hand = Hand::on(only(&same(nested())), PANE);
    hand.clicks_for_focus(pos2(3.0, 3.0));
    assert_eq!(*hand.zoom.camera(), on(&claims()));
    hand
}

fn follow(hand: &mut Hand) {
    hand.zoom.follow(Some(Following {
        function: id(&claims()),
        faint: BTreeSet::new(),
    }));
    hand.waits();
}

fn holds_down(hand: &mut Hand, key: Key, repeat: bool) -> Pressed {
    hand.frame(vec![Event::Key {
        key,
        physical_key: None,
        pressed: true,
        repeat,
        modifiers: Modifiers::NONE,
    }])
}

fn left() -> Pressed {
    Pressed {
        is_left: true,
        ..Pressed::default()
    }
}

#[test]
fn it_opens_in_front_of_the_function_with_nothing_selected() {
    let mut zoom = Zoom::new(EDITED.clone(), "Polyphony");
    zoom.select(Some(id(COMES)));
    for (function, side) in [(GOES, Side::Base), (COMES, Side::Head), (GOES, Side::Base)] {
        assert!(zoom.open_only(&id(function)));
        assert_eq!((zoom.camera(), zoom.side()), (&on(function), side));
        assert_eq!(zoom.selected(), None);
    }
    let both = "function:app/src/both.rs//changes";
    assert!(zoom.open_only(&id(both)));
    assert_eq!(zoom.side(), Side::Head);
    // The one that was open last opens as if it were another one.
    let mut hand = Hand::on(zoom, PANE);
    hand.clicks_for_focus(pos2(3.0, 3.0));
    hand.types(Key::Plus);
    hand.types(Key::B);
    hand.zoom.select(Some(id(both)));
    assert_ne!(*hand.zoom.camera(), on(both));
    assert!(hand.zoom.open_only(&id(both)));
    assert_eq!(
        (hand.zoom.camera(), hand.zoom.side()),
        (&on(both), Side::Head)
    );
    assert_eq!(hand.zoom.selected(), None);
}

#[test]
fn only_a_function_of_the_world_opens() {
    let mut hand = focused();
    hand.types(Key::Plus);
    let before = hand.zoom.camera().clone();
    for other in ["system:", "group:named:counterpoint", &calls(), GOES] {
        assert!(!hand.zoom.open_only(&id(other)), "{other}");
        assert_eq!(*hand.zoom.camera(), before);
    }
}

/// What was under way on the map that was there before is over.
#[test]
fn a_press_or_a_move_from_before_does_nothing_on_it() {
    let into_each = middle(in_row(EACH, 3, false));
    let mut hand = Hand::on(only(&same(nested())), PANE);
    follow(&mut hand);
    hand.zoom.select_step(&id(&claims()), Some(&path(&[2])));
    hand.zoom.go_to_floor(&id(&claims()), Some(&path(&[2, 2])));
    hand.waits();
    hand.presses(into_each);
    let far = into_each + vec2(150.0, 90.0);
    hand.frame(vec![Event::PointerMoved(far)]);
    assert!(hand.zoom.open_only(&id(&claims())));
    hand.frame(vec![Event::Zoom(2.0)]);
    let before = hand.zoom.camera().clone();
    hand.frame(vec![Event::PointerMoved(far + vec2(40.0, 0.0))]);
    assert_eq!(*hand.zoom.camera(), before);
    // The fingers were lifted before.
    let rolls = wheel(MouseWheelSource::Momentum, vec2(0.0, 30.0));
    hand.frame(vec![wheel(MouseWheelSource::Trackpad, vec2(0.0, 30.0))]);
    assert_ne!(*hand.zoom.camera(), on(&claims()));
    hand.zoom.open_only(&id(&claims()));
    hand.frame(vec![Event::Zoom(2.0)]);
    let before = hand.zoom.camera().clone();
    hand.frame(vec![rolls]);
    assert_eq!(*hand.zoom.camera(), before);
    // A move was under way.
    hand.zoom.go_to_floor(&id(&claims()), Some(&path(&[2])));
    assert!(hand.zoom.is_moving());
    hand.zoom.open_only(&id(&claims()));
    assert!(!hand.zoom.is_moving());
    hand.waits();
    assert_eq!(*hand.zoom.camera(), on(&claims()));
    hand.lets_go(far);
    // Nothing is followed any more, so a click goes in.
    assert_eq!(hand.clicks_alone(into_each), Pressed::default());
    hand.arrives();
    assert_eq!(*hand.zoom.camera(), in_step(&[2]));
}

/// What was drawn last is no longer there.
#[test]
fn a_click_on_what_was_there_before_does_nothing_on_it() {
    let mut zoom = Zoom::new(OF_565.clone(), "Polyphony");
    zoom.show_inside(read(&id(&claims()), &same(nested())));
    zoom.look_from(in_step(&[2]));
    let mut hand = Hand::on(zoom, PANE);
    hand.waits();
    let every = PANE.to_pos2() / 2.0;
    assert!(hand.zoom.open_only(&id(&claims())));
    let down_and_up = [true, false].map(|is_down| button(every, is_down));
    let moved = Event::PointerMoved(every);
    let events = [moved].into_iter().chain(down_and_up).collect();
    assert_eq!(hand.frame(events), Pressed::default());
    assert!(!hand.zoom.is_moving());
    hand.arrives();
    assert_eq!(*hand.zoom.camera(), on(&claims()));
}

#[test]
fn escape_elsewhere_or_with_another_key_leaves_nothing() {
    let mut hand = Hand::on(only(&same(nested())), PANE);
    hand.waits();
    assert_eq!(hand.types(Key::Escape), Pressed::default());
    let mut hand = focused();
    let with_ctrl = pressed_with(Key::Escape, Modifiers::CTRL);
    assert_eq!(hand.frame(vec![with_ctrl]), Pressed::default());
}

#[test]
fn what_a_reader_was_told_before_cannot_be_pressed_on_it() {
    let mut hand = Hand::on(only(&same(nested())), PANE);
    hand.frame(vec![]);
    let (_, items) = told(&hand);
    let (each, _) = items.iter().find(|(_, its)| its == "loop each").unwrap();
    let press = asks(*each, Action::Click);
    assert!(hand.zoom.open_only(&id(&claims())));
    hand.frame(vec![press.clone()]);
    hand.arrives();
    assert_eq!(*hand.zoom.camera(), on(&claims()));
    hand.frame(vec![press]);
    hand.arrives();
    assert_eq!(*hand.zoom.camera(), in_step(&[2]));
}

/// Where the corners of the Function's floor are, seen from a place on it.
fn floor_on_screen(camera: &Camera) -> Vec<Pos2> {
    let (solids, screen) = solids(&OF_565, camera, PANE);
    let its = solids.iter().find(|it| it.id == id(&claims())).unwrap();
    let all = Place {
        x: 0.0,
        y: 0.0,
        width: 100.0,
        depth: 60.0,
        height: 0.0,
    };
    let floor = by_hand::on_floor_of(its, all, &SQUARE);
    floor.outline.iter().map(|at| screen.at(*at, 0.0)).collect()
}

#[test]
fn nothing_around_the_function_is_drawn_named_or_clicked() {
    for (camera, opened) in [
        (on(&claims()), whole_claims()),
        (in_step(&[2]), same(nested())),
        (
            Camera {
                size: 1.4,
                x: 40.0,
                ..on(&claims())
            },
            same(nested()),
        ),
    ] {
        let mut zoom = only(&opened);
        zoom.look_from(camera.clone());
        assert_eq!(*zoom.camera(), camera);
        let mut hand = Hand::on(zoom, PANE);
        let floor = Rect::from_points(&floor_on_screen(&on(&claims())));
        if camera == on(&claims()) {
            let drawn = hand
                .shapes()
                .iter()
                .skip(1)
                .map(Shape::visual_bounding_rect);
            // Solids stand up at the back, and half of the pin hangs over the edge.
            let all = floor.expand(20.0).with_min_y(floor.min.y - 60.0);
            for its in drawn.filter(|its| its.is_positive()) {
                assert!(all.contains_rect(its), "{its} {all}");
            }
            // Beside the floor there is nothing to press.
            for at in [pos2(3.0, 3.0), pos2(577.0, 597.0), pos2(290.0, 12.0)] {
                assert_eq!(hand.clicks_alone(at), Pressed::default());
                assert!(!hand.zoom.is_moving());
            }
        }
        let whole = shapes(&mut zoom_of_all(&camera, &opened), PANE);
        let words = |shapes: &[Shape]| {
            let rows = super::names::rows(shapes).into_iter();
            rows.map(|row| row.text).collect::<BTreeSet<_>>()
        };
        let its = words(hand.shapes());
        assert!(!its.is_empty() && its.is_subset(&words(&whole)));
        assert!(hand.shapes().len() < whole.len() + 1);
        let mut names = texts(hand.zoom);
        names.retain(|name| name.contains("Polyphony") || name.contains("calls.rs"));
        assert_eq!(names, Vec::<String>::new());
    }
}

fn zoom_of_all(camera: &Camera, opened: &OpenedFunction) -> Zoom {
    let mut zoom = zoom(&OF_565, on(&claims()), Side::Head);
    zoom.show_inside(read(&id(&claims()), opened));
    zoom.look_from(camera.clone());
    zoom
}

#[test]
fn the_map_of_one_function_matches_the_stored_image() {
    assert_matches_stored(only(&whole_claims()), "only");
}

/// The size of the Function's floor, 1 where it fits the pane, and the parts of that floor to the
/// left and the back of the middle of the pane. By the steps of `nested`.
fn seen(camera: &Camera) -> (f64, [f64; 2]) {
    let mut at = [camera.x, camera.y];
    let mut size = camera.size;
    let steps = camera.step.iter().flat_map(|step| step.numbers());
    let steps: Vec<_> = steps.map(|number| number.get() as usize - 1).collect();
    for (floors, step) in steps.iter().enumerate().rev() {
        // Beside the sheets on the Function's own floor.
        let place = if floors == 0 {
            in_row(*step, 3, false)
        } else {
            on_step(*step, 3)
        };
        let sides = [(place.x, place.width, 100.0), (place.y, place.depth, 60.0)];
        at = [0, 1].map(|axis| {
            let (from, side, of_floor) = sides[axis];
            from + side * (0.015 + 0.97 * at[axis] / of_floor)
        });
        size *= 100.0 / (0.97 * place.width);
    }
    (size, [at[0] / 100.0, at[1] / 60.0])
}

/// The floor's edges are never nearer to the middle of the pane than where the floor fits it.
fn is_kept(hand: &Hand) -> Result<(), TestCaseError> {
    const HAIR: f64 = 1e-9;
    let camera = hand.zoom.camera();
    let (size, at) = seen(camera);
    prop_assert!(camera.on.to_string().starts_with("function:"));
    prop_assert!(size >= 1.0 - HAIR, "{size} {camera:?}");
    for part in at {
        let least = 0.5 / size - HAIR;
        prop_assert!((least..=1.0 - least).contains(&part), "{at:?} {camera:?}");
    }
    Ok(())
}

/// Also after many moves in a step you are in that step, so that you are in front of the Function
/// when its steps go (D-177).
#[test]
fn moving_by_hand_in_a_step_leaves_you_in_it() {
    let refused = OpenedFunction::Refused(Sides::Head(NotOpened::NoBody));
    for step in [&[2][..], &[2, 2]] {
        let mut hand = focused();
        hand.zoom.look_from(in_step(step));
        hand.waits();
        for turn in 0..60_u8 {
            let by = f32::from(turn % 7) - 3.0;
            let rolls = vec2(3.7 * by, 2.3 * by);
            hand.frame(vec![
                Event::PointerMoved(PANE.to_pos2() / 2.0 + rolls),
                wheel(MouseWheelSource::Trackpad, rolls),
                Event::Zoom(1.0 + 0.01 * by),
            ]);
            assert_eq!(hand.zoom.camera().step, Some(path(step)), "{turn}");
        }
        assert_ne!(*hand.zoom.camera(), in_step(step));
        hand.zoom.show_inside(read(&id(&claims()), &refused));
        assert_eq!(*hand.zoom.camera(), on(&claims()));
    }
}

/// Brought back from beyond the edge you can be in the middle of a step near it.
#[test]
fn brought_back_into_a_step_you_are_in_that_step() {
    let all = (0..7).map(|_| holding("each", vec![cube("a"), cube("b")]));
    let mut zoom = only(&same(of(all.collect())));
    zoom.look_from(Camera {
        size: 3.5,
        x: 20.0,
        y: 0.0,
        ..on(&claims())
    });
    assert_eq!(zoom.camera().step, Some(path(&[1])));
    let refused = OpenedFunction::Refused(Sides::Head(NotOpened::NoBody));
    zoom.show_inside(read(&id(&claims()), &refused));
    assert_eq!(*zoom.camera(), on(&claims()));
}

#[test]
fn a_click_on_its_name_above_the_map_is_told_to_nobody() {
    let mut hand = focused();
    hand.has_way = true;
    hand.types(Key::Plus);
    let its = buttons(&hand)[0].1.center();
    assert_eq!(hand.clicks_alone(its), Pressed::default());
    hand.arrives();
    assert_eq!(*hand.zoom.camera(), on(&claims()));
}

#[test]
fn from_a_function_of_another_step_the_button_below_leads_there() {
    let mut zoom = only(&same(nested()));
    assert_eq!(below(&mut zoom, SIZE).button, None);
    zoom.go_to(StepNumber::new(3).unwrap());
    assert_eq!(
        below(&mut zoom, SIZE).button.as_deref(),
        Some("Go to step 1")
    );
    assert_eq!(presses(&mut zoom, "Go to step 1"), [id(&claims())]);
}

/// Who opens a Function wants to see it, whatever is folded in the diff.
#[test]
fn nothing_of_it_is_grey_or_said_to_be_folded() {
    let folded = BTreeSet::from([id(&claims())]);
    let shapes =
        |left_out: &BTreeSet<BlockId>| shapes_without(&mut only(&whole_claims()), PANE, left_out);
    assert_eq!(shapes(&folded), shapes(&BTreeSet::new()));
    // On the map of the System it is.
    let of_all = |left_out: &BTreeSet<BlockId>| {
        shapes_without(
            &mut zoom_of_all(&on(&claims()), &whole_claims()),
            PANE,
            left_out,
        )
    };
    assert_ne!(of_all(&folded), of_all(&BTreeSet::new()));
    let says = |zoom: &mut Zoom| super::below::with(zoom, &folded).words;
    assert!(!says(&mut only(&whole_claims())).contains("folded"));
    assert!(says(&mut zoom_of_all(&on(&claims()), &whole_claims())).contains("folded"));
}

/// Functions of real Files, which stand at places that aren't whole numbers.
fn functions() -> Vec<BlockId> {
    let files = OF_565.groups.iter().flat_map(|group| &group.files);
    let functions = files.flat_map(|file| &file.functions);
    let ids: Vec<_> = functions.map(|it| it.thing.id.clone()).collect();
    assert!(ids.len() > 20, "{}", ids.len());
    ids
}

proptest! {
    #![proptest_config(ProptestConfig {
        failure_persistence: None,
        ..ProptestConfig::with_cases(48)
    })]

    #[test]
    fn whatever_is_pressed_the_floor_is_around_the_middle_of_the_pane(
        function in prop::sample::select(functions()),
        is_followed in any::<bool>(),
        all in prop::collection::vec(done(), 40),
    ) {
        let mut zoom = Zoom::new(OF_565.clone(), "Polyphony");
        prop_assert!(zoom.open_only(&function));
        zoom.show_inside(read(&function, &same(nested())));
        if is_followed {
            zoom.follow(Some(Following { function: function.clone(), faint: BTreeSet::new() }));
        }
        let mut hand = Hand::on(zoom, PANE);
        for it in all {
            does(&mut hand, it, is_kept)?;
            prop_assert_eq!(hand.last().gone_into.as_ref(), None);
        }
        // However you got there, the way out ends in front of it.
        does(&mut hand, Done::Resizes(580.0, 600.0), is_kept)?;
        hand.lets_go(PANE.to_pos2() / 2.0);
        for _ in 0..80 {
            hand.frame(vec![Event::Zoom(0.8)]);
        }
        prop_assert_eq!(hand.zoom.camera(), &Camera::in_front_of(function));
        let drags = Done::Drags((0.5, 0.5), (0.9, 0.1));
        let before = hand.zoom.camera().clone();
        does(&mut hand, drags, is_kept)?;
        prop_assert_eq!(hand.zoom.camera(), &before);
    }
}

/// The edge that you drag to is where it is when all of the floor is there.
#[test]
fn you_can_go_as_far_as_each_edge_and_no_further() {
    let mut hand = focused();
    hand.frame(vec![Event::PointerMoved(PANE.to_pos2() / 2.0)]);
    hand.frame(vec![Event::Zoom(4.0)]);
    let fits = floor_on_screen(&on(&claims()));
    for [x, y] in [[1.0, 1.0], [-1.0, 1.0], [-1.0, -1.0], [1.0, -1.0]] {
        for _ in 0..9 {
            hand.presses(PANE.to_pos2() / 2.0);
            hand.lets_go(PANE.to_pos2() / 2.0 + vec2(x * 280.0, y * 290.0));
        }
        let (size, [across, deep]) = seen(hand.zoom.camera());
        let end = |way: f32| if way > 0.0 { 0.125 } else { 0.875 };
        assert!((size - 4.0).abs() < 1e-9, "{size}");
        assert!((across - end(x)).abs() < 1e-9 && (deep - end(y)).abs() < 1e-9);
        let now = floor_on_screen(hand.zoom.camera());
        // Of the two edges there, the corner that they share is the same.
        let corner = match (x > 0.0, y > 0.0) {
            (true, true) => 0,
            (false, true) => 1,
            (false, false) => 2,
            (true, false) => 3,
        };
        assert!(now[corner].distance(fits[corner]) < 0.1, "{now:?} {fits:?}");
    }
}

#[test]
fn a_look_from_too_far_out_or_beside_it_is_brought_back() {
    let mut zoom = only(&same(nested()));
    zoom.look_from(Camera {
        size: 0.3,
        x: 12.0,
        ..on(&claims())
    });
    assert_eq!(*zoom.camera(), on(&claims()));
    zoom.look_from(Camera {
        size: 2.0,
        x: -40.0,
        y: 900.0,
        ..on(&claims())
    });
    let (size, [x, y]) = seen(zoom.camera());
    let all = [(size, 2.0), (x, 0.25), (y, 0.75)];
    assert!(
        all.iter().all(|(is, should)| (is - should).abs() < 1e-9),
        "{all:?}"
    );
}

#[test]
fn what_is_around_it_cannot_be_gone_to_or_selected() {
    let mut zoom = only(&same(nested()));
    for other in ["system:", "group:named:counterpoint", &calls()] {
        zoom.go_into(&id(other));
        assert!(!zoom.is_moving());
        zoom.look_from(on(other));
        assert_eq!(*zoom.camera(), on(&claims()));
        zoom.select(Some(id(other)));
        assert_eq!(zoom.selected(), None);
    }
    let its = functions().into_iter().find(|it| *it != id(&claims()));
    zoom.go_into(&its.unwrap());
    assert!(!zoom.is_moving());
}

#[test]
fn escape_goes_out_a_floor_at_a_time_and_then_says_that_you_leave() {
    let mut hand = focused();
    hand.zoom.look_from(in_step(&[2, 2]));
    hand.waits();
    for floor in [in_step(&[2]), on(&claims())] {
        assert_eq!(hand.types(Key::Escape), Pressed::default());
        hand.arrives();
        assert_eq!(*hand.zoom.camera(), floor);
    }
    assert_eq!(hand.types(Key::Escape), left());
    assert_eq!(*hand.zoom.camera(), on(&claims()));
    assert!(!hand.zoom.is_moving());
    // Wherever you are on the own floor, and also on the way there.
    hand.types(Key::Plus);
    assert_eq!(hand.types(Key::Escape), left());
    hand.zoom.look_from(in_step(&[2]));
    hand.waits();
    assert_eq!(hand.types(Key::Escape), Pressed::default());
    assert!(hand.zoom.is_moving());
    assert_eq!(hand.types(Key::Escape), left());
}

#[test]
fn a_held_escape_stops_at_the_own_floor() {
    let mut hand = focused();
    hand.zoom.look_from(in_step(&[2, 2]));
    hand.waits();
    assert_eq!(
        holds_down(&mut hand, Key::Escape, false),
        Pressed::default()
    );
    for _ in 0..9 {
        assert_eq!(holds_down(&mut hand, Key::Escape, true), Pressed::default());
    }
    hand.arrives();
    assert_eq!(*hand.zoom.camera(), on(&claims()));
    // It is let go.
    hand.frame(vec![Event::Key {
        key: Key::Escape,
        physical_key: None,
        pressed: false,
        repeat: false,
        modifiers: Modifiers::NONE,
    }]);
    assert_eq!(hand.types(Key::Escape), left());
}

#[test]
fn space_does_nothing_and_no_way_in_or_out_is_told() {
    let mut hand = focused();
    assert_eq!(hand.types(Key::Space), Pressed::default());
    hand.zoom.select_step(&id(&claims()), Some(&path(&[2])));
    assert_eq!(hand.types(Key::Enter), Pressed::default());
    hand.arrives();
    assert_eq!(*hand.zoom.camera(), in_step(&[2]));
    assert_eq!(hand.types(Key::Space), Pressed::default());
    assert_eq!(hand.types(Key::Num0), Pressed::default());
    hand.arrives();
    assert_eq!(*hand.zoom.camera(), on(&claims()));
    // By a reader, and by the row above.
    hand.has_way = true;
    hand.waits();
    let (_, items) = told(&hand);
    let (each, _) = items.iter().find(|(_, its)| its == "loop each").unwrap();
    let press = asks(*each, Action::Click);
    assert_eq!(hand.frame(vec![press]), Pressed::default());
    hand.arrives();
    assert_eq!(*hand.zoom.camera(), in_step(&[2]));
    let its = buttons(&hand)[0].1.center();
    assert_eq!(hand.clicks_alone(its), Pressed::default());
    hand.arrives();
    assert_eq!(*hand.zoom.camera(), on(&claims()));
}

/// `0` leaves the stop of the walk where it is, unless you are further in (D-190).
#[test]
fn all_of_it_moves_a_followed_value_only_from_inside_a_step() {
    let mut hand = focused();
    follow(&mut hand);
    hand.types(Key::Plus);
    assert_eq!(hand.types(Key::Num0), Pressed::default());
    hand.arrives();
    assert_eq!(*hand.zoom.camera(), on(&claims()));
    hand.zoom.look_from(in_step(&[2, 2]));
    hand.waits();
    let out = Pressed {
        moves: vec![Move::Floor(None)],
        ..Pressed::default()
    };
    assert_eq!(hand.types(Key::Num0), out);
    hand.arrives();
    assert_eq!(*hand.zoom.camera(), on(&claims()));
}

#[test]
fn the_row_above_and_what_a_reader_hears_begin_with_the_function() {
    let mut hand = focused();
    hand.has_way = true;
    hand.waits();
    let its = names(&hand)[0].clone();
    assert!(its.contains("claims_for_routed"), "{its}");
    assert_eq!(names(&hand), [its.as_str(), "Before", "After"]);
    let start = format!("You are in {its}");
    assert!(told(&hand).0.starts_with(&start), "{}", told(&hand).0);
    // Three steps and what it gives back.
    assert_eq!(told(&hand).1.len(), 4);
    hand.zoom.look_from(in_step(&[2, 2]));
    hand.waits();
    let way = [its.as_str(), "each", "every", "Before", "After"];
    assert_eq!(names(&hand), way);
    assert_eq!(told(&hand).0, format!("{start} › each › every"));
    // In a narrow pane it is what stays, and not the System.
    hand.pane.x = 170.0;
    hand.waits();
    assert_eq!(
        names(&hand),
        [&its, "1 more, up to each", "every", "Before", "After"]
    );
}

#[test]
fn the_keys_below_it_are_those_that_do_something_there() {
    let mut zoom = only(&same(nested()));
    let below = below(&mut zoom, SIZE);
    assert!(below.says(KEYS));
    assert!(!below.says("Space"));
}

#[test]
fn one_that_cannot_be_taken_apart_says_why_on_its_floor() {
    let refused = OpenedFunction::Refused(Sides::Both {
        base: NotOpened::NoBody,
        head: NotOpened::NoBody,
    });
    let on_floor = |zoom| texts(zoom).pop().unwrap();
    let of_all = on_floor(zoom_of_all(&on(&claims()), &refused));
    assert_eq!(on_floor(only(&refused)), of_all);
    assert_ne!(of_all, NOT_CODE);
    let hand = Hand::on(only(&refused), PANE);
    let words = hand.shapes().iter().filter_map(|shape| match shape {
        Shape::Text(text) => Some(text.galley.text()),
        _ => None,
    });
    let words: Vec<_> = words.collect();
    assert!(words.contains(&of_all.as_str()), "{of_all} {words:?}");
}
