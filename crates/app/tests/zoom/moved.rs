//! Moving the map by hand: the pointer, the wheel, two fingers and the keys (D-150). Where things
//! are before and after is worked out by `by_hand.rs`.

use egui::{Event, Key, MouseWheelSource, MouseWheelUnit};

use super::by_hand::Screen;
use super::hand::{Hand, button, wheel};
use super::in_and_out::{COUNTERPOINT, calls, claims, hand, on_the_system};
use super::*;

/// The screen as the map is seen now.
fn screen(hand: &Hand, world: &World) -> Screen {
    solids(world, hand.zoom.camera(), hand.pane).1
}

/// How large something is on screen, with 1 for what fills the pane.
fn size_of(hand: &Hand, world: &World, thing: &str) -> f64 {
    let (all, _) = solids(world, hand.zoom.camera(), hand.pane);
    all.iter().find(|it| it.id == id(thing)).unwrap().size
}

/// How many times as large everything is as before.
fn larger(before: &Hand, after: &Hand, world: &World) -> f64 {
    let group = world.groups[0].thing.id.to_string();
    size_of(after, world, &group) / size_of(before, world, &group)
}

fn is_at(one: Pos2, other: Pos2) -> bool {
    one.distance(other) < 0.01
}

fn over(hand: &mut Hand, at: Pos2) {
    hand.frame(vec![Event::PointerMoved(at)]);
}

/// The middle of the pane and a point near each corner.
fn points() -> [Pos2; 5] {
    [
        pos2(290.0, 300.0),
        pos2(2.0, 2.0),
        pos2(578.0, 2.0),
        pos2(578.0, 598.0),
        pos2(2.0, 598.0),
    ]
}

#[test]
fn what_is_under_the_pointer_stays_there_while_zooming() {
    let turned = |by| wheel(MouseWheelSource::Wheel, vec2(0.0, by));
    let ways = [
        (turned(60.0), 0.3_f64.exp()),
        (turned(-60.0), (-0.3_f64).exp()),
        (Event::Zoom(1.2), 1.2),
        (Event::Zoom(0.8), 0.8),
    ];
    let start = Camera {
        x: 40.0,
        y: 20.0,
        size: 1.2,
        ..on(COUNTERPOINT)
    };
    for at in points() {
        for (event, times) in &ways {
            let mut hand = hand(&OF_565, start.clone());
            over(&mut hand, at);
            let before = screen(&hand, &OF_565);
            let on_floor = before.floor_at(at);
            hand.frame(vec![event.clone()]);
            let after = screen(&hand, &OF_565);
            assert!(is_at(after.at(on_floor, 0.0), at), "{at} {event:?}");
            // And so does what is above that place, as a cube's top is.
            let above = before.floor_at(at + before.up(3.0));
            assert!(is_at(before.at(above, 3.0), at));
            assert!(is_at(after.at(above, 3.0), at), "{at} {event:?}");
            let now = larger(&self::hand(&OF_565, start.clone()), &hand, &OF_565);
            // egui has the factor of a pinch as a shorter number.
            assert!((now - times).abs() < 1e-6, "{event:?}: {now}");
        }
    }
}

#[test]
fn a_drag_takes_along_what_is_under_the_pointer() {
    let mut hand = on_the_system();
    let from = pos2(100.0, 500.0);
    hand.presses(from);
    let before = hand.zoom.camera().clone();
    let on_floor = screen(&hand, &OF_565).floor_at(from);
    over(&mut hand, from + vec2(4.0, 4.0));
    assert_eq!(*hand.zoom.camera(), before, "that could be a click yet");
    // Then it comes along from where it was, and not from here on.
    for to in [
        vec2(7.0, 0.0),
        vec2(9.0, 1.0),
        vec2(90.0, -70.0),
        vec2(-40.0, 30.0),
    ] {
        over(&mut hand, from + to);
        let now = screen(&hand, &OF_565).at(on_floor, 0.0);
        assert!(is_at(now, from + to), "{to}");
    }
    let last = hand.zoom.camera().clone();
    assert_eq!(hand.lets_go(from + vec2(-40.0, 30.0)), Pressed::default());
    over(&mut hand, from);
    assert_eq!(*hand.zoom.camera(), last);
}

/// Nor one with another button, or with the button let go outside the window.
#[test]
fn a_drag_from_beside_the_map_moves_nothing() {
    let mut hand = on_the_system();
    hand.has_more = true;
    hand.waits();
    let before = hand.zoom.camera().clone();
    hand.presses(pos2(10.0, 300.0));
    over(&mut hand, pos2(300.0, 300.0));
    assert_eq!(*hand.zoom.camera(), before);
    hand.lets_go(pos2(300.0, 300.0));

    let at = pos2(100.0, 500.0);
    let other = egui::PointerButton::Secondary;
    hand.frame(vec![super::hand::button_of(other, at, true)]);
    over(&mut hand, at + vec2(50.0, 0.0));
    assert_eq!(*hand.zoom.camera(), before);
}

/// It isn't a part of a double click either.
#[test]
fn another_button_changes_nothing_of_a_drag() {
    let other = |at, is_down| super::hand::button_of(egui::PointerButton::Secondary, at, is_down);
    let mut hand = on_the_system();
    let from = pos2(100.0, 500.0);
    hand.presses(from);
    let on_floor = screen(&hand, &OF_565).floor_at(from);
    let mut to = from + vec2(20.0, 0.0);
    over(&mut hand, to);
    for is_down in [true, false] {
        hand.frame(vec![other(to, is_down)]);
        // So little that a new drag wouldn't have begun.
        to.x += 2.0;
        over(&mut hand, to);
        assert!(is_at(screen(&hand, &OF_565).at(on_floor, 0.0), to));
    }

    let mut hand = on_the_system();
    let at = pos2(110.0, 210.0);
    assert_eq!(hand.clicks(at).gone_into, Some(id("group:named:antiphon")));
    assert!(hand.zoom.is_moving());
    hand.frame(vec![other(at, true)]);
    assert!(!hand.zoom.is_moving());

    // Nor is it after one.
    hand.time += 1.0;
    hand.zoom.look_from(on("system:"));
    hand.clicks(at);
    hand.clicks(at);
    assert!(hand.zoom.is_moving());
    hand.frame(vec![other(at, true)]);
    assert!(!hand.zoom.is_moving());

    // Nor does it drag by itself.
    let mut hand = on_the_system();
    let from = pos2(100.0, 500.0);
    let before = hand.zoom.camera().clone();
    over(&mut hand, from);
    hand.frame(vec![other(from, true)]);
    over(&mut hand, from + vec2(50.0, 0.0));
    assert_eq!(*hand.zoom.camera(), before);
}

#[test]
fn two_fingers_move_and_a_wheel_zooms() {
    let at = pos2(200.0, 400.0);
    let by = vec2(30.0, -20.0);
    for source in [MouseWheelSource::Trackpad, MouseWheelSource::Momentum] {
        let mut hand = on_the_system();
        over(&mut hand, at);
        let on_floor = screen(&hand, &OF_565).floor_at(at);
        hand.frame(vec![wheel(source, by)]);
        let now = screen(&hand, &OF_565).at(on_floor, 0.0);
        assert!(is_at(now, at + by), "{source:?}");
        assert!((larger(&on_the_system(), &hand, &OF_565) - 1.0).abs() < 1e-12);
    }
    for source in [MouseWheelSource::Wheel, MouseWheelSource::Unknown] {
        for (unit, times) in [
            (MouseWheelUnit::Point, 0.1_f64),
            (MouseWheelUnit::Line, 5.0),
            (MouseWheelUnit::Page, 60.0),
        ] {
            let mut hand = on_the_system();
            over(&mut hand, at);
            let mut event = wheel(source, vec2(50.0, 20.0 / times as f32));
            if let Event::MouseWheel { unit: of, .. } = &mut event {
                *of = unit;
            }
            hand.frame(vec![event]);
            // 200 points are a factor of e, a line is 50 of them and a page is the pane.
            let points = 20.0 / times * [1.0, 50.0, 600.0][unit as usize];
            let now = larger(&on_the_system(), &hand, &OF_565);
            assert!(
                (now - (points / 200.0).exp()).abs() < 1e-6,
                "{unit:?} {now}"
            );
        }
    }
}

/// macOS goes on after the fingers are lifted. That is not for the place a click then went to.
#[test]
fn what_is_left_of_a_push_is_not_for_the_next_place() {
    let rolls = |hand: &mut Hand, source| {
        let before = hand.zoom.camera().clone();
        hand.frame(vec![wheel(source, vec2(0.0, 9.0))]);
        *hand.zoom.camera() != before
    };
    let mut hand = on_the_system();
    over(&mut hand, pos2(100.0, 500.0));
    assert!(rolls(&mut hand, MouseWheelSource::Trackpad));
    assert!(rolls(&mut hand, MouseWheelSource::Momentum));
    hand.zoom.go_into(&id(COUNTERPOINT));
    hand.arrives();
    assert!(!rolls(&mut hand, MouseWheelSource::Momentum));
    // Fingers that only rest are enough to begin anew.
    hand.frame(vec![wheel(MouseWheelSource::Trackpad, Vec2::ZERO)]);
    assert!(rolls(&mut hand, MouseWheelSource::Momentum));
    hand.zoom.go_into(&id("system:"));
    hand.arrives();
    assert!(rolls(&mut hand, MouseWheelSource::Wheel));
    assert!(rolls(&mut hand, MouseWheelSource::Momentum));
}

/// Turns the wheel in small steps until nothing changes any more.
fn turns(hand: &mut Hand, at: Pos2, by: f32) {
    over(hand, at);
    for _ in 0..500 {
        let before = hand.zoom.camera().clone();
        hand.frame(vec![wheel(MouseWheelSource::Wheel, vec2(0.0, by))]);
        if *hand.zoom.camera() == before {
            return;
        }
    }
    panic!("it never stops");
}

#[test]
fn the_system_gets_no_smaller_than_that() {
    for by in [-30.0, -5000.0] {
        let mut hand = hand(&OF_565, on(&claims()));
        turns(&mut hand, pos2(290.0, 300.0), by);
        let now = larger(&on_the_system(), &hand, &OF_565);
        assert!((now - 0.7).abs() < 1e-9, "{now}");
        // And back.
        hand.frame(vec![Event::Zoom(1.5)]);
        let now = larger(&on_the_system(), &hand, &OF_565);
        assert!((now - 0.7 * 1.5).abs() < 1e-6, "{now}");
    }
}

#[test]
fn you_get_as_near_as_the_narrowest_thing_is_large_in_the_pane() {
    // Between the cubes, where no zooming leads into one.
    let mut hand = on_the_system();
    let between = screen(&hand, &OF_565).at([40.0, 20.0], 0.0);
    turns(&mut hand, between, 5000.0);
    let size = size_of(&hand, &OF_565, COUNTERPOINT);
    assert!((size - 1.0).abs() < 1e-9, "{size}");

    // Nothing stands on a Function's floor.
    let mut hand = self::hand(&OF_565, on(&claims()));
    turns(&mut hand, pos2(290.0, 300.0), 30.0);
    let size = size_of(&hand, &OF_565, &claims());
    assert!((size - 4.0).abs() < 1e-9, "{size}");

    // Nor on that of a System without groups.
    let none = super::empty::nothing();
    let mut hand = self::hand(&none, on("system:"));
    turns(&mut hand, pos2(290.0, 300.0), 30.0);
    assert!((hand.zoom.camera().size - 4.0).abs() < 1e-9);

    // By the narrowest of several: a File on the floor of a group.
    let start = Camera {
        x: 0.5,
        y: 0.5,
        ..on(COUNTERPOINT)
    };
    let mut hand = self::hand(&OF_565, start);
    turns(&mut hand, pos2(290.0, 300.0), 30.0);
    let (all, _) = solids(&OF_565, hand.zoom.camera(), PANE);
    let group = OF_565
        .groups
        .iter()
        .find(|it| it.thing.id == id(COUNTERPOINT));
    let ids: Vec<_> = group.unwrap().files.iter().map(|it| &it.thing.id).collect();
    let its = all.iter().filter(|it| ids.contains(&&it.id));
    let narrowest = its.map(|it| it.size).fold(f64::INFINITY, f64::min);
    assert!((narrowest - 1.0).abs() < 1e-9, "{narrowest}");
}

/// After a drag onto a wider thing you can be nearer than the limit there.
#[test]
fn past_a_limit_there_is_only_the_way_back() {
    let near = Camera {
        size: 9.0,
        ..on(&claims())
    };
    let mut hand = hand(&OF_565, near);
    over(&mut hand, pos2(290.0, 300.0));
    hand.frame(vec![Event::Zoom(1.5)]);
    assert!((hand.zoom.camera().size - 9.0).abs() < 1e-9);
    hand.frame(vec![Event::Zoom(0.5)]);
    assert!((hand.zoom.camera().size - 4.5).abs() < 1e-9);

    // And farther away than the other one, if the map was put there.
    let far = Camera {
        size: 0.3,
        ..on("system:")
    };
    let mut hand = self::hand(&OF_565, far);
    over(&mut hand, pos2(290.0, 300.0));
    hand.frame(vec![Event::Zoom(0.5)]);
    assert!((hand.zoom.camera().size - 0.3).abs() < 1e-9);
    hand.frame(vec![Event::Zoom(1.5)]);
    assert!((hand.zoom.camera().size - 0.45).abs() < 1e-9);
}

/// The pane without the margin in which the System may be out of sight.
fn room(pane: Vec2) -> Rect {
    let margin = (pane / 4.0).min(Vec2::splat(40.0));
    Rect::from_min_size(Pos2::ZERO, pane).shrink2(margin)
}

/// The nearest point of the System's floor, by looking at a lot of them.
fn nearest(screen: &Screen, to: Pos2) -> Pos2 {
    let parts = (0..=2000).map(|i| f64::from(i) / 2000.0);
    let sides = parts.flat_map(|part| {
        let (x, y) = (100.0 * part, 60.0 * part);
        [[x, 0.0], [x, 60.0], [0.0, y], [100.0, y]]
    });
    let all = sides.map(|at| screen.at(at, 0.0));
    all.min_by(|a, b| a.distance(to).total_cmp(&b.distance(to)))
        .unwrap()
}

#[test]
fn a_drag_out_of_sight_goes_straight_back_as_far_as_it_takes() {
    let start = Camera {
        size: 0.8,
        ..on("system:")
    };
    for by in [
        vec2(700.0, 0.0),
        vec2(-900.0, 80.0),
        vec2(200.0, 900.0),
        vec2(-600.0, -800.0),
        vec2(600.0, -500.0),
    ] {
        let mut hand = hand(&OF_565, start.clone());
        let from = pos2(290.0, 100.0);
        hand.presses(from);
        let (all, _) = solids(&OF_565, hand.zoom.camera(), PANE);
        assert!(!all.is_empty());
        let corner = screen(&hand, &OF_565).at([0.0, 0.0], 0.0);
        let end = nearest(&screen(&hand, &OF_565), pos2(290.0, 300.0) - by) + by;
        over(&mut hand, from + by);
        let now = screen(&hand, &OF_565);
        assert!(now.shows_system(room(PANE)), "{by}");
        assert!(
            !now.shows_system(room(PANE).shrink(0.1)),
            "{by}: too far back"
        );
        // From where the drag would have ended to where it did.
        let back = now.at([0.0, 0.0], 0.0) - (corner + by);
        let way = pos2(290.0, 300.0) - end;
        assert!(back.dot(way) > 0.0, "{by}");
        let beside = (back.x * way.y - back.y * way.x) / way.length();
        assert!(beside.abs() < 0.5, "{by}: {beside}");
    }
}

/// The path is that to a place, whatever the pane is, and doesn't know that it got smaller.
#[test]
fn a_move_keeps_some_of_the_system_in_a_pane_that_got_smaller() {
    for (pane, by) in [
        (vec2(120.0, 600.0), vec2(490.0, 0.0)),
        (vec2(580.0, 90.0), vec2(0.0, 500.0)),
    ] {
        let camera = Camera {
            size: 0.7,
            ..on("system:")
        };
        let mut hand = hand(&OF_565, camera);
        let from = pos2(290.0, 300.0) - by / 2.0;
        hand.presses(from);
        hand.lets_go(from + by);
        hand.zoom.go_into(&id(COUNTERPOINT));
        (0..5).for_each(|_| hand.waits());
        hand.pane = pane;
        while hand.zoom.is_moving() {
            hand.waits();
            assert!(
                screen(&hand, &OF_565).shows_system(room(pane)),
                "{pane} {by}"
            );
        }
        assert_eq!(*hand.zoom.camera(), on(COUNTERPOINT));
    }
}

#[test]
fn a_smaller_pane_keeps_some_of_the_system() {
    let mut hand = on_the_system();
    hand.presses(pos2(10.0, 10.0));
    over(&mut hand, pos2(500.0, 10.0));
    hand.lets_go(pos2(500.0, 10.0));
    let before = hand.zoom.camera().clone();
    hand.waits();
    assert_eq!(*hand.zoom.camera(), before);
    for pane in [vec2(300.0, 600.0), vec2(580.0, 90.0), vec2(80.0, 600.0)] {
        hand.pane = pane;
        hand.waits();
        assert!(screen(&hand, &OF_565).shows_system(room(pane)), "{pane}");
    }
    // There the margin is a quarter of its width.
    hand.presses(pos2(1.0, 1.0));
    over(&mut hand, pos2(900.0, 1.0));
    let now = screen(&hand, &OF_565);
    let room = room(vec2(80.0, 600.0));
    assert!(room.left() < 20.1 && now.shows_system(room));
    assert!(!now.shows_system(room.shrink(0.1)));
}

/// `+` and `−` go by the selected thing if it is in the pane.
#[test]
fn plus_and_minus_zoom_around_the_selected_thing() {
    let on_ground = |hand: &Hand, thing: &str| {
        let (all, screen) = solids(&OF_565, hand.zoom.camera(), PANE);
        let it = all.iter().find(|it| it.id == id(thing)).unwrap();
        let corners = it.with_all_corners().outline;
        let middle = [0, 1].map(|axis| (corners[0][axis] + corners[2][axis]) / 2.0);
        screen.at(middle, 0.0)
    };
    for (key, times) in [(Key::Plus, 1.25), (Key::Equals, 1.25), (Key::Minus, 0.8)] {
        for selected in [Some("group:named:fugue"), Some(COUNTERPOINT), None] {
            let mut hand = on_the_system();
            hand.clicks_for_focus(pos2(5.0, 5.0));
            if selected == Some(COUNTERPOINT) {
                // Its middle is out of the pane then.
                hand.presses(pos2(100.0, 500.0));
                over(&mut hand, pos2(200.0, 500.0));
                hand.lets_go(pos2(200.0, 500.0));
            }
            hand.zoom.select(selected.map(id));
            let middle = pos2(290.0, 300.0);
            let around = match selected {
                Some("group:named:fugue") => on_ground(&hand, "group:named:fugue"),
                _ => middle,
            };
            let on_floor = screen(&hand, &OF_565).floor_at(around);
            assert_eq!(hand.types(key), Pressed::default());
            let now = screen(&hand, &OF_565).at(on_floor, 0.0);
            assert!(is_at(now, around), "{key:?} {selected:?}");
            let now = larger(&on_the_system(), &hand, &OF_565);
            assert!((now - times).abs() < 1e-9, "{key:?} {selected:?}");
        }
    }
}

#[test]
fn nought_shows_all_of_the_system_and_leaves_the_selection() {
    let mut hand = on_the_system();
    hand.clicks_for_focus(pos2(5.0, 5.0));
    hand.zoom.look_from(on(&calls()));
    hand.zoom.select(Some(id(&claims())));
    let pressed = hand.types(Key::Num0);
    assert_eq!(pressed.gone_into, Some(id("system:")));
    assert_eq!(pressed.selected, None);
    assert!(hand.zoom.is_moving(), "it goes there and doesn't jump");
    hand.arrives();
    assert_eq!(*hand.zoom.camera(), on("system:"));
    assert_eq!(hand.zoom.selected(), Some(&id(&claims())));
}

#[test]
fn b_shows_the_other_commit() {
    let camera = on("group:alone:app");
    let drawn = |side| {
        let shapes = shapes(&mut zoom(&EDITED, camera.clone(), side), PANE);
        meshes(&shapes).cloned().collect::<Vec<_>>()
    };
    let mut hand = hand(&EDITED, camera.clone());
    // The corner of the pane, over no thing and no floor but the one you are on.
    hand.clicks_for_focus(pos2(290.0, 596.0));
    hand.zoom.look_from(camera.clone());
    over(&mut hand, pos2(2.0, 2.0));
    for side in [Side::Base, Side::Head, Side::Base] {
        assert_eq!(hand.types(Key::B), Pressed::default());
        assert_eq!(*hand.zoom.camera(), camera);
        let now: Vec<_> = meshes(hand.shapes()).cloned().collect();
        assert!(now == drawn(side), "{side:?}");
    }
    assert!(drawn(Side::Base) != drawn(Side::Head));
}

/// And does what it always does. Escape and `0` set off anew.
#[test]
fn each_key_of_the_map_ends_a_move() {
    for key in [
        Key::Plus,
        Key::Equals,
        Key::Minus,
        Key::B,
        Key::ArrowUp,
        Key::ArrowDown,
        Key::ArrowLeft,
        Key::ArrowRight,
        Key::Enter,
    ] {
        let mut hand = on_the_system();
        hand.clicks_for_focus(pos2(5.0, 5.0));
        hand.zoom.go_into(&id("group:named:antiphon"));
        (0..8).for_each(|_| hand.waits());
        assert!(hand.zoom.is_moving());
        hand.types(key);
        assert!(!hand.zoom.is_moving(), "{key:?}");
    }
    let mut hand = on_the_system();
    hand.clicks_for_focus(pos2(5.0, 5.0));
    hand.zoom.go_into(&id("group:named:antiphon"));
    (0..8).for_each(|_| hand.waits());
    // A key that isn't one of the map's ends nothing.
    hand.types(Key::A);
    assert!(hand.zoom.is_moving());
    hand.types(Key::Num0);
    hand.arrives();
    assert_eq!(*hand.zoom.camera(), on("system:"));
}

/// What an arrow does from here with this selected.
fn after(world: &Arc<World>, camera: &Camera, selected: Option<&str>, key: Key) -> Hand {
    let mut hand = hand(world, camera.clone());
    hand.clicks_for_focus(pos2(290.0, 598.0));
    hand.zoom.look_from(camera.clone());
    hand.zoom.select(selected.map(id));
    let pressed = hand.types(key);
    assert_eq!(pressed.gone_into, None);
    if hand.zoom.selected() != selected.map(id).as_ref() {
        assert_eq!(pressed.selected.as_ref(), hand.zoom.selected());
    }
    hand
}

#[test]
fn arrows_go_from_thing_to_thing_on_the_floor() {
    use Key::{ArrowDown, ArrowLeft, ArrowRight, ArrowUp};
    let system = on("system:");
    // Three rows of five, the last one with four.
    for (from, key, to) in [
        ("named:fugue", ArrowLeft, "named:fermata"),
        ("named:fugue", ArrowRight, "named:mail-capture"),
        ("named:fugue", ArrowUp, "named:backup"),
        ("named:fugue", ArrowDown, "shared"),
        ("named:antiphon", ArrowLeft, "named:antiphon"),
        ("named:antiphon", ArrowUp, "named:antiphon"),
        ("root", ArrowRight, "named:overture"),
        ("named:overture", ArrowDown, "root"),
    ] {
        let from = format!("group:{from}");
        let hand = after(&OF_565, &system, Some(&from), key);
        let to = format!("group:{to}");
        assert_eq!(hand.zoom.selected(), Some(&id(&to)), "{from} {key:?}");
        assert_eq!(*hand.zoom.camera(), system, "all of them are in the pane");
    }
    // The one in the middle, whatever the arrow, also if what is selected is on another floor.
    let elsewhere = calls();
    for selected in [None, Some(elsewhere.as_str())] {
        for key in [ArrowLeft, ArrowUp] {
            let hand = after(&OF_565, &system, selected, key);
            assert_eq!(hand.zoom.selected(), Some(&id("group:named:fugue")));
        }
    }
}

/// Worked out anew from the rule, for each thing of each floor and all four arrows.
#[test]
fn an_arrow_takes_the_nearest_that_way() {
    let group = OF_565
        .groups
        .iter()
        .find(|it| it.thing.id == id(COUNTERPOINT));
    let group = group.unwrap();
    let file = group.files.iter().find(|it| it.thing.id == id(&calls()));
    let floors: [Vec<&service::world::Thing>; 3] = [
        OF_565.groups.iter().map(|it| &it.thing).collect(),
        group.files.iter().map(|it| &it.thing).collect(),
        file.unwrap().functions.iter().map(|it| &it.thing).collect(),
    ];
    let cameras = [on("system:"), on(COUNTERPOINT), on(&calls())];
    let ways = [
        (Key::ArrowLeft, [-1.0, 0.0]),
        (Key::ArrowRight, [1.0, 0.0]),
        (Key::ArrowUp, [0.0, -1.0]),
        (Key::ArrowDown, [0.0, 1.0]),
    ];
    for (camera, things) in cameras.iter().zip(&floors) {
        let middle = |it: &service::world::Thing| {
            let at = it.place;
            [at.x + at.width / 2.0, at.y + at.depth / 2.0]
        };
        let mut hand = after(&OF_565, camera, None, Key::ArrowUp);
        // Everything can be reached from the first one.
        let mut reached = vec![things[0].id.clone()];
        let mut next = 0;
        while let Some(from) = reached.get(next).cloned() {
            next += 1;
            let of = things.iter().find(|it| it.id == from).unwrap();
            for (key, [x, y]) in ways {
                hand.zoom.look_from(camera.clone());
                hand.zoom.select(Some(from.clone()));
                hand.types(key);
                let to = hand.zoom.selected().unwrap().clone();
                let far = |it: &service::world::Thing| {
                    let way = [0, 1].map(|axis| middle(it)[axis] - middle(of)[axis]);
                    let along = way[0] * x + way[1] * y;
                    let across = (way[0] * y + way[1] * x).abs();
                    let is_beside = across > along + 1e-9;
                    (along > 1e-9).then_some((is_beside, along + 2.0 * across))
                };
                let all = things.iter().filter_map(|it| Some((far(it)?, &it.id)));
                let mut all: Vec<_> = all.collect();
                all.sort_by(|a, b| a.0.0.cmp(&b.0.0).then(a.0.1.total_cmp(&b.0.1)));
                match all.first() {
                    None => assert_eq!(to, from),
                    Some((least, _)) => {
                        // The first in the order of the World, if several are as near.
                        let alike = |it: &&&service::world::Thing| {
                            far(it)
                                .is_some_and(|it| it.0 == least.0 && (it.1 - least.1).abs() < 1e-7)
                        };
                        let first = things.iter().find(alike).unwrap();
                        assert_eq!(to, first.id, "{from} {key:?}");
                    }
                }
                if !reached.contains(&to) {
                    reached.push(to);
                }
            }
        }
        assert_eq!(reached.len(), things.len());
    }
}

/// Eight points of a solid's corners on screen, and the rectangle around them.
fn around(hand: &Hand, world: &World, thing: &str) -> Rect {
    let (all, screen) = solids(world, hand.zoom.camera(), hand.pane);
    let it = all.iter().find(|it| it.id == id(thing)).unwrap();
    let it = it.with_all_corners();
    let low = it.outline.iter().map(|at| screen.at(*at, 0.0));
    let all: Vec<_> = low.chain(screen.top(&it)).collect();
    Rect::from_points(&all)
}

#[test]
fn an_arrow_brings_a_thing_into_the_pane_and_no_further() {
    // Antiphon is outside, at the left.
    let camera = Camera {
        x: 62.0,
        y: 18.0,
        size: 1.6,
        ..on("system:")
    };
    let arpeggio = "group:named:arpeggio";
    let start = around(&hand(&OF_565, camera.clone()), &OF_565, arpeggio);
    let inner = Rect::from_min_size(Pos2::ZERO, PANE).shrink(8.0);
    assert!(!inner.contains_rect(start));
    let hand = after(&OF_565, &camera, Some("group:named:backup"), Key::ArrowLeft);
    assert_eq!(hand.zoom.selected(), Some(&id(arpeggio)));
    let now = around(&hand, &OF_565, arpeggio);
    assert!(inner.expand(0.01).contains_rect(now), "{now}");
    assert!((now.left() - inner.left()).abs() < 0.01, "{now}");
    // It came straight towards the middle.
    let (way, whole) = (
        now.center() - start.center(),
        pos2(290.0, 300.0) - start.center(),
    );
    assert!((way.x * whole.y - way.y * whole.x).abs() / whole.length() < 0.01);
    assert!(way.dot(whole) > 0.0);

    // One that is in the pane already stays where it is.
    let hand = after(
        &OF_565,
        &camera,
        Some("group:named:cadence"),
        Key::ArrowLeft,
    );
    assert_eq!(hand.zoom.selected(), Some(&id("group:named:backup")));
    assert_eq!(*hand.zoom.camera(), camera);
}

/// Then you are in it.
#[test]
fn an_arrow_goes_all_the_way_to_a_thing_that_is_open() {
    let camera = Camera {
        x: 30.0,
        y: 20.0,
        size: 4.2,
        ..on("system:")
    };
    let hand = after(&OF_565, &camera, None, Key::ArrowRight);
    let selected = hand.zoom.selected().unwrap().to_string();
    assert!(size_of(&hand, &OF_565, &selected) > 0.54);
    let (all, screen) = solids(&OF_565, hand.zoom.camera(), PANE);
    let it = all.iter().find(|it| it.id == id(&selected)).unwrap();
    let corners = it.with_all_corners().outline;
    let middle = [0, 1].map(|axis| (corners[0][axis] + corners[2][axis]) / 2.0);
    assert!(is_at(screen.at(middle, 0.0), pos2(290.0, 300.0)));
}

/// A pane so low that a tall cube doesn't fit shows the middle of its ground.
#[test]
fn an_arrow_shows_the_middle_of_what_is_larger_than_the_pane() {
    let tall = with_taller_cubes(Arc::clone(&OF_565), 15.0);
    let mut hand = hand(&tall, on("system:"));
    hand.pane = vec2(580.0, 130.0);
    hand.waits();
    hand.clicks_for_focus(pos2(290.0, 125.0));
    hand.zoom.look_from(on("system:"));
    hand.zoom.select(Some(id("group:named:backup")));
    hand.types(Key::ArrowDown);
    let fugue = "group:named:fugue";
    assert_eq!(hand.zoom.selected(), Some(&id(fugue)));
    assert!(around(&hand, &tall, fugue).height() > 114.0);
    let (all, screen) = solids(&tall, hand.zoom.camera(), hand.pane);
    let it = all.iter().find(|it| it.id == id(fugue)).unwrap();
    let corners = &it.outline;
    let middle = [0, 1].map(|axis| (corners[0][axis] + corners[2][axis]) / 2.0);
    assert!(is_at(screen.at(middle, 0.0), pos2(290.0, 65.0)));
}

/// With nothing on it the keys that select do nothing, and the rest work as elsewhere.
#[test]
fn a_system_without_groups_can_be_moved() {
    let none = super::empty::nothing();
    for key in [Key::ArrowLeft, Key::ArrowDown, Key::Enter] {
        let mut hand = hand(&none, on("system:"));
        hand.clicks_for_focus(pos2(290.0, 300.0));
        assert_eq!(hand.types(key), Pressed::default());
        assert_eq!(*hand.zoom.camera(), on("system:"));
        assert_eq!(hand.zoom.selected(), None);
    }
    let mut hand = hand(&none, on("system:"));
    hand.presses(pos2(290.0, 300.0));
    over(&mut hand, pos2(2000.0, 300.0));
    assert!(screen(&hand, &none).shows_system(room(PANE)));
}

/// The lines around the selected thing.
pub fn marks(hand: &Hand) -> Vec<Vec<Pos2>> {
    let marks = hand.shapes().iter().filter_map(|shape| match shape {
        Shape::Path(path)
            // Signs are as white and thinner.
            if path.stroke.color == ColorMode::Solid(look::SELECTED)
                && path.stroke.width == 2.0 =>
        {
            Some(path.points.clone())
        }
        _ => None,
    });
    marks.collect()
}

#[test]
fn a_white_line_goes_around_the_selected_thing() {
    // Three points around it, and at a sharp corner a little more.
    let has = |line: &[Pos2], at: Pos2| {
        let far = |it: &Pos2| (3.0..5.5).contains(&it.distance(at));
        line.iter().filter(|it| far(it)).count() == 1
    };
    let mut hand = on_the_system();
    assert!(marks(&hand).is_empty());
    hand.zoom.select(Some(id("group:named:fugue")));
    hand.waits();
    let lines = marks(&hand);
    let [line] = lines.as_slice() else {
        panic!("{lines:?}")
    };
    let (all, screen) = solids(&OF_565, hand.zoom.camera(), PANE);
    let it = all
        .iter()
        .find(|it| it.id == id("group:named:fugue"))
        .unwrap();
    // The solid's outline: its top but for the corner in front of which it stands, and its ground.
    let (top, low) = (
        screen.top(it),
        it.outline.iter().map(|at| screen.at(*at, 0.0)),
    );
    let low: Vec<_> = low.collect();
    for at in [top[0], top[1], low[1], low[2], low[3], top[3]] {
        assert!(has(line, at), "{at}");
    }
    assert_eq!(line.len(), 6);

    // Of something that isn't in the version shown there is only the top.
    let mut hand = self::hand(&EDITED, on("group:alone:app"));
    let old = "file:app/src/old.rs";
    hand.zoom.select(Some(id(old)));
    hand.waits();
    let (all, screen) = solids(&EDITED, hand.zoom.camera(), PANE);
    let top = screen.top(all.iter().find(|it| it.id == id(old)).unwrap());
    let lines = marks(&hand);
    assert!(top.iter().all(|at| has(&lines[0], *at)));
    assert_eq!(lines[0].len(), top.len());

    // And of something open its floor.
    let camera = Camera {
        size: 0.7,
        ..on(COUNTERPOINT)
    };
    let mut hand = self::hand(&OF_565, camera);
    hand.zoom.select(Some(id(COUNTERPOINT)));
    hand.waits();
    let (all, screen) = solids(&OF_565, hand.zoom.camera(), PANE);
    let it = all.iter().find(|it| it.id == id(COUNTERPOINT)).unwrap();
    let lines = marks(&hand);
    let floor = it.outline.iter().map(|at| screen.at(*at, 0.0));
    assert!(floor.into_iter().all(|at| has(&lines[0], at)));
    assert_eq!(lines[0].len(), 4);
}

fn texts(hand: &Hand) -> Vec<String> {
    let texts = hand.shapes().iter().filter_map(|shape| match shape {
        Shape::Text(text) => Some(text.galley.text().to_owned()),
        _ => None,
    });
    texts.collect()
}

/// With the pointer over a thing its name finds room before those of others, and once it rests
/// there the whole name shows.
#[test]
fn the_thing_under_the_pointer_has_its_name() {
    let camera = on(COUNTERPOINT);
    let mut hand = hand(&OF_565, camera.clone());
    let named = texts(&hand);
    let group = OF_565
        .groups
        .iter()
        .find(|it| it.thing.id == id(COUNTERPOINT));
    let files = &group.unwrap().files;
    let last = |file: &service::world::File| {
        let path = file.path.to_string();
        path.rsplit('/').next().unwrap().to_owned()
    };
    let (all, screen) = solids(&OF_565, &camera, PANE);
    let without = files.iter().filter(|file| !named.contains(&last(file)));
    let mut gained = 0;
    for file in without {
        let it = all.iter().find(|it| it.id == file.thing.id).unwrap();
        let corners = it.with_all_corners().outline;
        let middle = [0, 1].map(|axis| (corners[0][axis] + corners[2][axis]) / 2.0);
        let at = screen.at(middle, it.height);
        hand.time += 1.0;
        over(&mut hand, at);
        gained += usize::from(texts(&hand).iter().any(|it| *it == last(file)));
        assert_eq!(*hand.zoom.camera(), camera);
        // Then it rests.
        hand.time += 1.0;
        hand.waits();
        hand.waits();
        let whole = file.path.to_string();
        assert!(texts(&hand).contains(&whole), "{whole}: {:?}", texts(&hand));
    }
    assert!(gained > 0);
}

/// Marks that turn text around and names without end: cut and with numbers, as a reader has them.
#[test]
fn the_whole_name_of_an_odd_thing_is_readable() {
    let package = format!("app\u{202E}{}", "x".repeat(100_000));
    let files = [MadeFile::new("app/src/a.rs", Edit::Changed, &[])];
    let world = Arc::new(world_of(&[("app", &package, 900)], 10, &files));
    let group = &world.groups[0].thing.id;
    let mut hand = Hand::on(zoom(&world, on("system:"), Side::Head), PANE);
    let (all, screen) = solids(&world, hand.zoom.camera(), PANE);
    let it = all.iter().find(|it| it.id == *group).unwrap();
    let corners = it.with_all_corners().outline;
    let middle = [0, 1].map(|axis| (corners[0][axis] + corners[2][axis]) / 2.0);
    over(&mut hand, screen.at(middle, it.height));
    hand.time += 1.0;
    (0..3).for_each(|_| hand.waits());
    let whole = format!("app[U+202E]{}…", "x".repeat(996));
    let texts = texts(&hand);
    assert!(texts.contains(&whole));
    assert!(!texts.iter().any(|text| text.contains('\u{202E}')));
}

#[test]
fn nothing_is_under_the_pointer_while_the_map_moves() {
    let resting = |hand: &mut Hand| {
        hand.time += 1.0;
        hand.waits();
        hand.waits();
        texts(hand).iter().filter(|it| *it == "Fugue").count()
    };
    let mut hand = on_the_system();
    let at = {
        let (all, screen) = solids(&OF_565, hand.zoom.camera(), PANE);
        let it = all
            .iter()
            .find(|it| it.id == id("group:named:fugue"))
            .unwrap();
        screen.at([50.0, 30.0], it.height)
    };
    over(&mut hand, at);
    assert_eq!(resting(&mut hand), 2, "on the map and beside the pointer");
    hand.zoom.go_into(&id("group:named:antiphon"));
    hand.waits();
    hand.waits();
    assert!(hand.zoom.is_moving());
    assert!(texts(&hand).iter().filter(|it| *it == "Fugue").count() < 2);
}

#[test]
fn nothing_is_under_the_pointer_beside_the_map_or_during_a_drag() {
    let rests = |hand: &mut Hand| {
        hand.time += 2.0;
        (0..3).for_each(|_| hand.waits());
        texts(hand)
            .iter()
            .filter(|it| *it == "Counterpoint")
            .count()
    };
    // So near that its floor goes on under the row above the map.
    let mut hand = hand(&OF_565, on(&calls()));
    hand.has_more = true;
    over(&mut hand, pos2(300.0, 60.0));
    let on_map = rests(&mut hand);
    over(&mut hand, pos2(300.0, 10.0));
    assert_eq!((on_map, rests(&mut hand)), (1, 0));

    let mut hand = on_the_system();
    let at = pos2(500.0, 205.0);
    over(&mut hand, at);
    assert_eq!(rests(&mut hand), 2);
    hand.presses(at);
    over(&mut hand, at - vec2(10.0, 0.0));
    assert_eq!(rests(&mut hand), 1);
}

/// egui draws again after anything was pressed, and with that the name goes along.
/// What goes on under the row above the map isn't under the pointer there, and gains no name.
#[test]
fn a_pointer_beside_the_map_changes_no_name() {
    let mut hand = hand(&OF_565, on(COUNTERPOINT));
    hand.has_more = true;
    for y in [50.0, 55.0] {
        hand.zoom.look_from(Camera {
            y,
            size: 2.0,
            ..on(COUNTERPOINT)
        });
        over(&mut hand, pos2(5.0, 5.0));
        let before = texts(&hand);
        for i in 0..14 {
            over(&mut hand, pos2(100.0 + 34.0 * i as f32, 10.0));
            assert_eq!(texts(&hand), before);
        }
    }
}

#[test]
fn after_the_map_moved_another_thing_is_under_the_pointer() {
    let mut hand = on_the_system();
    over(&mut hand, pos2(285.0, 285.0));
    let rests = |hand: &mut Hand| {
        hand.time += 2.0;
        (0..3).for_each(|_| hand.waits());
        texts(hand).iter().filter(|it| *it == "Fugue").count()
    };
    assert_eq!(rests(&mut hand), 2);
    hand.presses(pos2(285.0, 285.0));
    hand.lets_go(pos2(385.0, 285.0));
    over(&mut hand, pos2(285.0, 285.0));
    assert_eq!(rests(&mut hand), 1);
}

#[test]
fn a_button_that_is_no_longer_down_drags_nothing() {
    let at = pos2(100.0, 500.0);
    let away = Event::PointerMoved(at + vec2(100.0, 0.0));
    let (down, up) = (button(at, true), button(at, false));
    let stays = |hand: &mut Hand| {
        let before = hand.zoom.camera().clone();
        hand.frame(vec![away.clone()]);
        assert_eq!(*hand.zoom.camera(), before);
    };

    let mut hand = on_the_system();
    hand.presses(at);
    hand.frame(vec![up.clone()]);
    stays(&mut hand);

    // In one slow frame.
    let mut hand = on_the_system();
    over(&mut hand, at);
    let before = hand.zoom.camera().clone();
    hand.frame(vec![down.clone(), up.clone(), away.clone()]);
    assert_eq!(*hand.zoom.camera(), before);
    stays(&mut hand);

    // While the window showed something else.
    let mut hand = on_the_system();
    hand.presses(at);
    hand.frame_without_the_map(vec![up]);
    stays(&mut hand);

    // The last way of a drag counts, also in the frame in which the button comes up.
    let mut hand = on_the_system();
    hand.presses(at);
    let before = hand.zoom.camera().clone();
    hand.frame(vec![away.clone(), button(at + vec2(100.0, 0.0), false)]);
    assert_ne!(*hand.zoom.camera(), before);
}
