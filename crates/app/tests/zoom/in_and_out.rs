//! In with a click and out with Escape. Where things are to be clicked is worked out by
//! `by_hand.rs`.

use egui::{Event, Key, Modifiers, MouseWheelSource, PointerButton};

use super::hand::{FRAME, Hand, button, button_of, pressed, pressed_with, wheel};
use super::*;

pub const COUNTERPOINT: &str = "group:named:counterpoint";

pub fn calls() -> String {
    format!("file:{}", worlds::CALLS)
}

pub fn claims() -> String {
    format!("function:{}//claims_for_routed", worlds::CALLS)
}

pub fn hand(world: &Arc<World>, camera: Camera) -> Hand {
    Hand::on(zoom(world, camera, Side::Head), PANE)
}

pub fn on_the_system() -> Hand {
    hand(&OF_565, on("system:"))
}

/// The middle of a thing's top from where the map is seen now.
fn top_of(hand: &Hand, world: &World, thing: &str) -> Pos2 {
    let (all, screen) = solids(world, hand.zoom.camera(), hand.pane);
    let it = all.iter().find(|it| it.id == id(thing)).unwrap();
    let corners = it.with_all_corners().outline;
    let middle = [0, 1].map(|axis| (corners[0][axis] + corners[2][axis]) / 2.0);
    screen.at(middle, it.height)
}

/// Clicks on this and waits until it is there.
fn goes_into(hand: &mut Hand, thing: &str) {
    let at = top_of(hand, &OF_565, thing);
    let pressed = hand.clicks_alone(at);
    assert_eq!(
        (pressed.gone_into, pressed.is_out),
        (Some(id(thing)), false)
    );
    hand.arrives();
    assert_eq!(*hand.zoom.camera(), on(thing));
}

#[test]
fn a_click_goes_in_and_escape_comes_out() {
    let mut hand = on_the_system();
    let way = [COUNTERPOINT.to_owned(), calls(), claims()];
    for thing in &way {
        goes_into(&mut hand, thing);
        assert_eq!(hand.zoom.selected(), None);
    }
    let out = [&way[1], &way[0], "system:"];
    for (around, from) in out.iter().zip(way.iter().rev()) {
        let pressed = hand.types(Key::Escape);
        assert_eq!(pressed.gone_into, Some(id(around)));
        assert_eq!(pressed.selected, Some(id(from)));
        hand.arrives();
        assert_eq!(*hand.zoom.camera(), on(around));
        assert_eq!(hand.zoom.selected(), Some(&id(from)));
    }
    // And in again, to what is selected.
    let pressed = hand.types(Key::Enter);
    assert_eq!(
        (pressed.gone_into, pressed.selected),
        (Some(id(COUNTERPOINT)), None)
    );
    hand.arrives();
    assert_eq!(*hand.zoom.camera(), on(COUNTERPOINT));
    assert_eq!(hand.zoom.selected(), None);
}

/// Going out is going to the System, to what you are in or to what is around that, however it is
/// done (D-158).
#[test]
fn it_says_whether_you_go_out() {
    let [group, file, function] = [COUNTERPOINT.to_owned(), calls(), claims()];
    let key = |hand: &mut Hand, key| hand.types(key);
    for (from, selected, to, is_out) in [
        ("system:", Some(&*group), &*group, false),
        ("system:", Some(&*function), &*function, false),
        (&*group, Some(&*file), &*file, false),
        (
            &*group,
            Some("group:named:fugue"),
            "group:named:fugue",
            false,
        ),
        (&*group, Some(&*group), &*group, true),
        (&*function, Some(&*file), &*file, true),
        (&*function, Some(&*group), &*group, true),
        (&*function, Some(&*function), &*function, true),
    ] {
        let mut hand = on_the_system();
        hand.clicks_for_focus(pos2(5.0, 5.0));
        hand.zoom.look_from(on(from));
        hand.zoom.select(selected.map(id));
        let pressed = key(&mut hand, Key::Enter);
        let expected = (Some(id(to)), is_out);
        assert_eq!((pressed.gone_into, pressed.is_out), expected, "{from} {to}");
    }
    for from in ["system:", &group, &file, &function] {
        for out in [Key::Escape, Key::Num0] {
            let mut hand = on_the_system();
            hand.clicks_for_focus(pos2(5.0, 5.0));
            hand.zoom.look_from(on(from));
            let pressed = key(&mut hand, out);
            assert!(pressed.is_out && pressed.gone_into.is_some(), "{from}");
        }
    }
}

/// The one that the words below the map are about, whether its change can be folded or not.
#[test]
fn space_is_on_the_function_that_is_selected_or_that_you_are_in_or_going_to() {
    let switched = |text: &str| Pressed {
        switched: vec![id(text)],
        ..Pressed::default()
    };
    let mut hand = on_the_system();
    hand.clicks_for_focus(pos2(5.0, 5.0));
    assert_eq!(hand.types(Key::Space), Pressed::default());
    for thing in [COUNTERPOINT.to_owned(), calls()] {
        hand.zoom.select(Some(id(&thing)));
        assert_eq!(hand.types(Key::Space), Pressed::default());
        hand.types(Key::Enter);
        assert_eq!(hand.types(Key::Space), Pressed::default(), "{thing}");
        hand.arrives();
        assert_eq!(hand.types(Key::Space), Pressed::default(), "{thing}");
    }
    hand.zoom.select(Some(id(&claims())));
    assert_eq!(hand.types(Key::Space), switched(&claims()));
    assert_eq!(hand.zoom.selected(), Some(&id(&claims())));
    hand.types(Key::Enter);
    // On its way there, and once it is there. It selects nothing.
    assert_eq!(hand.types(Key::Space), switched(&claims()));
    hand.arrives();
    assert_eq!(hand.types(Key::Space), switched(&claims()));
    assert_eq!(hand.zoom.selected(), None);
}

/// A key counts from where the map is going, and a click from where its press stopped it.
#[test]
fn during_a_move_a_key_counts_from_its_end_and_a_click_from_where_it_stops() {
    let mut hand = on_the_system();
    hand.clicks_for_focus(pos2(5.0, 5.0));
    hand.zoom.select(Some(id(COUNTERPOINT)));
    assert!(!hand.types(Key::Enter).is_out);
    // It has hardly begun, and that is where it goes already.
    hand.waits();
    hand.zoom.select(Some(id(COUNTERPOINT)));
    assert!(hand.types(Key::Enter).is_out);
    hand.waits();
    // Nearer to the System the press stops it, so that a click on the same thing goes in.
    let at = top_of(&hand, &OF_565, COUNTERPOINT);
    let pressed = hand.clicks(at);
    assert_eq!(
        (pressed.gone_into, pressed.is_out),
        (Some(id(COUNTERPOINT)), false)
    );
}

/// What is drawn after a move is what would be drawn if the map had always been there.
#[test]
fn it_is_drawn_where_it_arrives() {
    let mut hand = on_the_system();
    goes_into(&mut hand, COUNTERPOINT);
    let expected = shapes(&mut zoom(&OF_565, on(COUNTERPOINT), Side::Head), PANE);
    let (drawn, expected): (Vec<_>, Vec<_>) =
        (meshes(hand.shapes()).collect(), meshes(&expected).collect());
    assert!(drawn.len() > 50);
    assert_eq!(drawn, expected);
}

#[test]
fn escape_three_times_as_fast_as_you_can() {
    for at_once in [false, true] {
        let mut hand = on_the_system();
        hand.zoom.look_from(on(&claims()));
        // A click on the floor that the map is on, for the focus.
        hand.clicks_for_focus(pos2(290.0, 300.0));
        if at_once {
            hand.frame(vec![pressed(Key::Escape); 3]);
        } else {
            (0..3).for_each(|_| drop(hand.types(Key::Escape)));
        }
        assert_eq!(hand.last().gone_into, Some(id("system:")));
        hand.arrives();
        assert_eq!(*hand.zoom.camera(), on("system:"));
        assert_eq!(hand.zoom.selected(), Some(&id(COUNTERPOINT)));
    }
}

/// After a drag or the wheel the camera can be on something else than what you see.
#[test]
fn escape_counts_from_where_you_are() {
    let far = Camera {
        size: 0.2,
        ..on(&calls())
    };
    let mut hand = hand(&OF_565, far);
    hand.clicks_for_focus(pos2(290.0, 590.0));
    hand.zoom.look_from(Camera {
        size: 0.2,
        ..on(&calls())
    });
    // At a fifth of its size a File is closed, and its application is open.
    let pressed = hand.types(Key::Escape);
    assert_eq!(pressed.gone_into, Some(id("system:")));
    assert_eq!(pressed.selected, Some(id(COUNTERPOINT)));
}

/// There it shows all of the System again, and leaves what is selected.
#[test]
fn escape_on_the_systems_floor_shows_all_of_it() {
    let mut hand = on_the_system();
    hand.clicks_for_focus(pos2(5.0, 5.0));
    hand.zoom.select(Some(id("group:named:fugue")));
    hand.zoom.look_from(Camera {
        x: 12.0,
        size: 1.3,
        ..on("system:")
    });
    let pressed = hand.types(Key::Escape);
    assert_eq!(
        (pressed.gone_into, pressed.selected),
        (Some(id("system:")), None)
    );
    hand.arrives();
    assert_eq!(*hand.zoom.camera(), on("system:"));
    assert_eq!(hand.zoom.selected(), Some(&id("group:named:fugue")));
}

#[test]
fn return_does_nothing_without_a_selection() {
    let mut hand = on_the_system();
    hand.clicks_for_focus(pos2(5.0, 5.0));
    let before = hand.zoom.camera().clone();
    assert_eq!(hand.types(Key::Enter), Pressed::default());
    hand.waits();
    assert_eq!(*hand.zoom.camera(), before);
    // But it ends a move, like any key of the map.
    let mut hand = under_way();
    hand.types(Key::Enter);
    assert!(!hand.zoom.is_moving());
}

/// They are for the window, or for egui.
#[test]
fn keys_with_another_one_held_and_without_the_focus_do_nothing() {
    let mut hand = on_the_system();
    hand.zoom.look_from(on(COUNTERPOINT));
    assert_eq!(hand.types(Key::Escape), Pressed::default());
    hand.clicks_for_focus(pos2(290.0, 590.0));
    hand.zoom.look_from(on(COUNTERPOINT));
    hand.zoom.select(Some(id("group:named:fugue")));
    for modifiers in [
        Modifiers::CTRL,
        Modifiers::ALT,
        Modifiers::COMMAND,
        Modifiers::MAC_CMD,
    ] {
        for key in [Key::Enter, Key::Escape] {
            let pressed = hand.frame(vec![pressed_with(key, modifiers)]);
            assert_eq!(pressed, Pressed::default(), "{modifiers:?}");
        }
    }
    assert!(!hand.zoom.is_moving());
}

#[test]
fn escape_and_the_arrows_keep_the_focus_and_tab_does_not() {
    let mut hand = on_the_system();
    hand.has_more = true;
    hand.waits();
    hand.clicks_for_focus(pos2(100.0, 550.0));
    let map = hand.focus();
    assert!(map.is_some());
    for key in [
        Key::Escape,
        Key::ArrowUp,
        Key::ArrowLeft,
        Key::ArrowDown,
        Key::ArrowRight,
        Key::Escape,
    ] {
        hand.types(key);
        hand.waits();
        assert_eq!(hand.focus(), map, "{key:?}");
    }
    hand.types(Key::Tab);
    hand.waits();
    assert_ne!(hand.focus(), map);
}

/// A white line around the pane, a little inside, since what is beside the map is white as well.
#[test]
fn the_focus_can_be_seen() {
    let mut hand = on_the_system();
    let has_line = |hand: &Hand| {
        hand.shapes().iter().any(|shape| {
            matches!(shape, Shape::Rect(rect)
                if rect.stroke.color == look::SELECTED && rect.rect.size() == PANE - vec2(4.0, 4.0))
        })
    };
    assert!(!has_line(&hand));
    hand.clicks_for_focus(pos2(5.0, 5.0));
    hand.waits();
    assert!(has_line(&hand));
}

/// What a click at this place does from here.
fn clicked(world: &Arc<World>, camera: Camera, at: Pos2) -> Pressed {
    let mut hand = hand(world, camera);
    hand.zoom.select(Some(world.groups[0].thing.id.clone()));
    let pressed = hand.clicks(at);
    let is_kept = hand.zoom.selected().is_some();
    assert!(!is_kept, "a click that goes nowhere takes it away");
    pressed
}

#[test]
fn a_click_on_the_floor_you_are_on_leaves_nothing_selected() {
    // The corner of the pane beside the System, its floor between two cubes, and a File's floor.
    let between = {
        let (_, screen) = solids(&OF_565, &on("system:"), PANE);
        screen.at([40.0, 20.0], 0.0)
    };
    for (camera, at) in [
        (on("system:"), pos2(3.0, 3.0)),
        (on("system:"), between),
        (on("file:GLOSSARY.md"), pos2(290.0, 320.0)),
    ] {
        assert_eq!(
            clicked(&OF_565, camera, at),
            Pressed::default(),
            "{at:?} should be on the floor"
        );
    }
}

/// The floor of the application shows beside the File, and that of the System beside both.
#[test]
fn a_click_on_a_floor_further_out_goes_there() {
    let camera = on("file:GLOSSARY.md");
    let (all, screen) = solids(&OF_565, &camera, PANE);
    let of = |thing: &str| {
        let it = all.iter().find(|it| it.id == id(thing)).unwrap();
        it.with_all_corners().outline
    };
    let (file, root) = (of("file:GLOSSARY.md"), of("group:root"));
    // Just to the right of the File, on the floor of what holds it.
    let beside = screen.at(
        [file[2][0] + (root[2][0] - file[2][0]) * 0.01, file[2][1]],
        0.0,
    );
    let pressed = clicked(&OF_565, camera.clone(), beside);
    assert_eq!(pressed.gone_into, Some(id("group:root")));

    let group = on(COUNTERPOINT);
    let (all, screen) = solids(&OF_565, &group, PANE);
    let its = all.iter().find(|it| it.id == id(COUNTERPOINT)).unwrap();
    let corner = its.outline[1];
    let beside = screen.at([corner[0] + 0.1, corner[1] + 0.2], 0.0);
    let pressed = clicked(&OF_565, group, beside);
    assert_eq!(pressed.gone_into, Some(id("system:")));
}

#[test]
fn a_thing_is_clicked_as_a_solid_until_it_is_half_open() {
    for (size, camera_after) in [(0.53, Some(COUNTERPOINT)), (0.55, None)] {
        let camera = Camera {
            size,
            ..on(COUNTERPOINT)
        };
        // Between two sheets, where its floor is.
        let (all, screen) = solids(&OF_565, &camera, PANE);
        let its = all.iter().find(|it| it.id == id(COUNTERPOINT)).unwrap();
        let [x, y] = its.outline[0];
        let bare = screen.at([x + 0.12, y + 0.12], 0.0);
        let pressed = clicked(&OF_565, camera.clone(), bare);
        assert_eq!(pressed.gone_into, camera_after.map(id), "{size}");
        // And on one of its sheets, which already shows.
        let sheet = all.iter().find(|it| it.id == id(&calls())).unwrap();
        let corners = sheet.with_all_corners().outline;
        let middle = [0, 1].map(|axis| (corners[0][axis] + corners[2][axis]) / 2.0);
        let pressed = clicked(&OF_565, camera, screen.at(middle, sheet.height));
        let expected = camera_after.map_or(id(&calls()), id);
        assert_eq!(pressed.gone_into, Some(expected), "{size}");
    }
}

#[test]
fn a_dashed_thing_is_clicked_on_its_top() {
    let camera = on("group:alone:app");
    let at = {
        let hand = hand(&EDITED, camera.clone());
        top_of(&hand, &EDITED, "file:app/src/old.rs")
    };
    let pressed = clicked(&EDITED, camera.clone(), at);
    assert_eq!(pressed.gone_into, Some(id("file:app/src/old.rs")));

    // Just under its front edge there would be its side, if it had one.
    let (all, screen) = solids(&EDITED, &camera, PANE);
    let it = all.iter().find(|it| it.id == id("file:app/src/old.rs"));
    let top = screen.top(it.unwrap());
    let front = top[3] + (top[4] - top[3]) / 2.0;
    let pressed = clicked(&EDITED, camera.clone(), front - vec2(0.0, 1.0));
    assert_eq!(pressed.gone_into, Some(id("file:app/src/old.rs")));
    let pressed = clicked(&EDITED, camera, front + vec2(0.0, 1.0));
    assert_eq!(pressed, Pressed::default());
}

/// Its head stands in front of what is behind its thing.
#[test]
fn a_pin_belongs_to_its_thing() {
    let heads = |camera: &Camera| {
        let hand = hand(&OF_565, camera.clone());
        let heads = hand.shapes().iter().filter_map(|shape| match shape {
            Shape::Rect(rect) if rect.fill == look::CHANGED_EDGE => Some(rect.rect),
            _ => None,
        });
        heads.collect::<Vec<_>>()
    };
    let camera = on("system:");
    let gone = heads(&camera).into_iter();
    let gone = gone.map(|head| clicked(&OF_565, camera.clone(), head.center()).gone_into);
    let gone: Vec<_> = gone.collect();
    // That of the System's floor and those on the cubes.
    assert!(gone.contains(&None) && gone.contains(&Some(id(COUNTERPOINT))));

    // The one at the corner of the floor you are on sticks out over the System's.
    let camera = Camera {
        size: 0.8,
        ..on(COUNTERPOINT)
    };
    let heads = heads(&camera);
    let leftmost = heads.iter().min_by(|a, b| a.left().total_cmp(&b.left()));
    let at = leftmost.unwrap().left_center() + vec2(2.0, 0.0);
    let (_, screen) = solids(&OF_565, &camera, PANE);
    assert!(screen.is_on_system(at));
    assert_eq!(clicked(&OF_565, camera.clone(), at), Pressed::default());
    let beside = at - vec2(4.0, 0.0);
    let pressed = clicked(&OF_565, camera, beside);
    assert_eq!(pressed.gone_into, Some(id("system:")));
}

/// Also where others beside them have no room for theirs.
#[test]
fn each_name_belongs_to_its_own_thing() {
    let camera = on(COUNTERPOINT);
    let hand = hand(&OF_565, camera.clone());
    let group = OF_565
        .groups
        .iter()
        .find(|it| it.thing.id == id(COUNTERPOINT));
    let ids = group.unwrap().files.iter().map(|file| &file.thing.id);
    let mut named = 0;
    for shape in hand.shapes() {
        let Shape::Text(text) = shape else { continue };
        let ends = format!("/{}", text.galley.text());
        let mut its = ids.clone().filter(|id| id.to_string().ends_with(&ends));
        let (Some(it), None) = (its.next(), its.next()) else {
            continue;
        };
        named += 1;
        let at = text.visual_bounding_rect().center();
        let pressed = clicked(&OF_565, camera.clone(), at);
        assert_eq!(pressed.gone_into.as_ref(), Some(it));
    }
    assert!(named > 1 && named < group.unwrap().files.len(), "{named}");
}

#[test]
fn a_name_belongs_to_its_thing_and_that_of_an_area_to_none() {
    let text_at = |camera: &Camera, name: &str| {
        let hand = hand(&OF_565, camera.clone());
        let mut texts = hand.shapes().iter().filter_map(|shape| match shape {
            Shape::Text(text) if text.galley.text() == name => {
                Some(text.visual_bounding_rect().center())
            }
            _ => None,
        });
        texts.next().unwrap()
    };
    let camera = on("system:");
    let at = text_at(&camera, "Fugue");
    assert_eq!(
        clicked(&OF_565, camera, at).gone_into,
        Some(id("group:named:fugue"))
    );
    let camera = on(COUNTERPOINT);
    let at = text_at(&camera, "counterpoint-wasm");
    assert_eq!(clicked(&OF_565, camera, at), Pressed::default());
    let camera = on("file:GLOSSARY.md");
    let at = text_at(&camera, "No functions drawn here");
    assert_eq!(clicked(&OF_565, camera, at), Pressed::default());
}

/// The ground of the selected thing's name covers what is under it.
#[test]
fn the_name_of_the_selected_thing_goes_there_too() {
    let mut hand = on_the_system();
    hand.zoom.select(Some(id("group:named:fugue")));
    hand.waits();
    let mut grounds = hand.shapes().iter().filter_map(|shape| match shape {
        Shape::Rect(rect) if rect.fill == look::MAP && rect.rect.size() != PANE => Some(rect.rect),
        _ => None,
    });
    let ground = grounds.next_back().unwrap();
    let pressed = hand.clicks(ground.left_top() + vec2(3.0, 3.0));
    assert_eq!(pressed.gone_into, Some(id("group:named:fugue")));
}

/// Where names and pins are. A name of several rows has all of the room around them, also beside a
/// short one.
fn names_and_pins(hand: &Hand) -> Vec<Rect> {
    let rows = hand.shapes().iter().filter_map(|shape| match shape {
        Shape::Text(text) => Some(text.visual_bounding_rect().expand(6.0)),
        _ => None,
    });
    let mut names: Vec<Rect> = vec![];
    for row in rows {
        match names.last_mut() {
            Some(name) if name.intersects(row) => *name = name.union(row),
            _ => names.push(row),
        }
    }
    let others = hand.shapes().iter().filter_map(|shape| match shape {
        Shape::Rect(rect) if rect.rect.size() != PANE => Some(rect.rect.expand(1.0)),
        Shape::Circle(circle) => Some(circle.visual_bounding_rect()),
        _ => None,
    });
    names.extend(others);
    names
}

/// Beside the short second row of a name.
#[test]
fn a_name_of_two_rows_has_the_room_beside_the_short_one() {
    let board = id("file:crates/arpeggio-core/src/board.rs");
    let camera = Camera {
        on: board,
        x: 96.0,
        y: 42.5,
        size: 0.96,
        step: None,
    };
    let mut hand = hand(&OF_565, camera);
    let rows: Vec<_> = hand.shapes().iter().filter_map(row_of).collect();
    let second = rows.iter().position(|(words, _)| words == "22").unwrap();
    let ((first, above), (_, short)) = (&rows[second - 1], &rows[second]);
    assert_eq!(first, "function_");
    let beside = pos2(above.right() - 1.0, short.center().y);
    assert!(beside.x > short.right() + 5.0);
    let expected = "function:crates/arpeggio-core/src/board.rs//function_22";
    assert_eq!(hand.clicks(beside).gone_into, Some(id(expected)));
}

fn row_of(shape: &Shape) -> Option<(String, Rect)> {
    match shape {
        Shape::Text(text) => {
            let words = text.galley.text().to_owned();
            Some((words, text.visual_bounding_rect()))
        }
        _ => None,
    }
}

proptest! {
    #![proptest_config(ProptestConfig {
        failure_persistence: None,
        ..ProptestConfig::with_cases(96)
    })]

    /// What a ray through the point meets first, or else the floor there.
    #[test]
    fn a_click_goes_into_what_is_seen_there(
        packages in prop_oneof![1 => Just(vec![]), 4 => made()],
        group in any::<prop::sample::Index>(),
        level in 0..3_usize,
        x in 0.0..100.0,
        y in 0.0..60.0,
        size in prop_oneof![0.1..0.34, 0.34..2.5],
        taller in prop_oneof![Just(1.0), 1.0..15.0],
        points in prop::collection::vec((0.0..580.0_f32, 0.0..600.0_f32), 8),
    ) {
        let world = with_taller_cubes(world(&packages), taller);
        let group = group.get(&world.groups);
        let on = match (level, group.files.first()) {
            (0, _) => BlockId::system(),
            (2, Some(file)) => file.thing.id.clone(),
            _ => group.thing.id.clone(),
        };
        let camera = Camera { on, x, y, size, step: None };
        check_clicks(&world, &camera, points)?;
    }
}

/// Each click finds the map as it was before the first one, with the pointer beside it. The name of
/// what the pointer rests on finds room before all others (D-150), so those stand elsewhere then.
fn check_clicks(
    world: &Arc<World>,
    camera: &Camera,
    points: Vec<(f32, f32)>,
) -> Result<(), TestCaseError> {
    let mut hand = hand(world, camera.clone());
    let covered = names_and_pins(&hand);
    let (all, screen) = solids(world, camera, PANE);
    let (closed, floors) = by_openness(world, &all);
    for (x, y) in points {
        let at = pos2(x, y);
        // Names and pins have tests of their own.
        if covered.iter().any(|it| it.contains(at)) {
            continue;
        }
        let Some(solid) = seen_at(at, (&[], &closed), &screen) else {
            continue;
        };
        let floor = floors.iter().rev().find(|it| screen.is_on_ground(at, it));
        let seen = solid.or(floor.copied()).map(|it| it.id.clone());
        let here = floors.iter().rev().find(|it| screen.is_over(it));
        let system = Some(BlockId::system());
        let here = here.map(|it| it.id.clone()).or(system.clone());
        let seen = seen.or_else(|| system.filter(|_| screen.is_on_system(at)));
        let expected = seen.filter(|it| Some(it) != here.as_ref());
        hand.zoom.look_from(camera.clone());
        hand.frame(vec![Event::PointerGone]);
        let gone = hand.clicks_alone(at).gone_into;
        prop_assert_eq!(gone, expected, "at {}", at);
    }
    Ok(())
}

fn between_two_groups() -> (Arc<World>, Camera, [(f32, f32); 2]) {
    let packages = [(1, 0), (3, 2), (2, 0), (0, 0)].map(|at| (at, 10, vec![0]));
    let camera = Camera {
        on: BlockId::system(),
        x: 60.72039506226323,
        y: 16.896369310668074,
        size: 0.2761893840540582,
        step: None,
    };
    let points = [(256.48355, 294.3295), (313.22952, 327.332)];
    (world(&packages), camera, points)
}

/// A random case that failed while the pointer stayed where the first click was (FU-0194).
#[test]
fn a_click_after_another_goes_into_what_is_seen_there() {
    let (world, camera, points) = between_two_groups();
    check_clicks(&world, &camera, points.into()).unwrap();
}

/// The same case with the pointer still there. The name of the group under it has the best place, so
/// that of the shared packages is where the second click goes, and leads into them.
#[test]
fn a_name_that_made_way_is_pressed_where_it_stands_now() {
    let (world, camera, [first, second]) = between_two_groups();
    let mut hand = hand(&world, camera.clone());
    let second = Pos2::from(second);
    let is_named = |hand: &Hand| {
        let rows = hand.shapes().iter().filter_map(row_of);
        let mut rows = rows.filter(|(_, at)| at.expand(3.0).contains(second));
        rows.next().map(|(words, _)| words)
    };
    assert_eq!(is_named(&hand), None);
    let shop = hand.clicks_alone(first.into()).gone_into;
    assert_eq!(shop, Some(id("group:named:shop")));
    hand.zoom.look_from(camera);
    hand.waits();
    assert_eq!(is_named(&hand).as_deref(), Some("packages"));
    assert_eq!(
        hand.clicks_alone(second).gone_into,
        Some(id("group:shared"))
    );
}

/// The solids that stand on something open and are less than half open themselves, and the ones
/// that are more, from the outermost on.
fn by_openness<'a>(world: &World, all: &'a [Solid]) -> (Vec<&'a Solid>, Vec<&'a Solid>) {
    let mut all = all.iter();
    let (mut closed, mut floors) = (vec![], vec![]);
    let mut add = |is_on_open: bool, solid: &'a Solid| {
        let is_open = is_on_open && solid.size > 0.54;
        if is_open {
            floors.push(solid);
        } else if is_on_open {
            closed.push(solid);
        }
        is_open
    };
    for group in &world.groups {
        let is_open = add(true, all.next().unwrap());
        for file in &group.files {
            let is_open = add(is_open, all.next().unwrap());
            for _ in &file.functions {
                add(is_open, all.next().unwrap());
            }
        }
    }
    (closed, floors)
}

/// Starts a move of more than half a second and lets some frames of it pass.
fn under_way() -> Hand {
    let mut hand = on_the_system();
    let at = top_of(&hand, &OF_565, "group:named:antiphon");
    hand.clicks(at);
    (0..12).for_each(|_| hand.waits());
    assert!(hand.zoom.is_moving());
    hand
}

/// Where the map is after this and one more frame, and where it was before.
fn stops_with(hand: &mut Hand, events: Vec<Event>) -> bool {
    let before = hand.zoom.camera().clone();
    hand.frame(events);
    let during = hand.zoom.camera().clone();
    hand.waits();
    before == during && during == *hand.zoom.camera()
}

#[test]
fn a_press_or_the_wheel_ends_a_move_where_it_is() {
    let at = pos2(100.0, 500.0);
    let over = Event::PointerMoved(at);
    let mut hand = under_way();
    hand.time += 0.3;
    hand.frame(vec![over.clone()]);
    assert!(hand.zoom.is_moving());
    assert!(stops_with(&mut hand, vec![button(at, true)]));

    let mut hand = under_way();
    hand.frame(vec![over.clone()]);
    let fingers = wheel(MouseWheelSource::Trackpad, vec2(0.0, 0.0));
    assert!(!stops_with(&mut hand, vec![fingers]), "they only rest");
    assert!(!stops_with(&mut hand, vec![Event::Zoom(1.0)]), "here too");
    let turned = wheel(MouseWheelSource::Wheel, vec2(0.0, 1.0));
    hand.frame(vec![turned]);
    assert!(!hand.zoom.is_moving());
    let fingers = wheel(MouseWheelSource::Trackpad, vec2(1.0, 0.0));
    let other = button_of(PointerButton::Secondary, at, true);
    // It zooms nothing.
    let sideways = wheel(MouseWheelSource::Wheel, vec2(30.0, 0.0));
    for event in [fingers, sideways, Event::Zoom(1.1), Event::Zoom(0.9), other] {
        let mut hand = under_way();
        hand.time += 0.3;
        hand.frame(vec![over.clone(), event.clone()]);
        assert!(!hand.zoom.is_moving(), "{event:?}");
    }
}

/// The fingers are gone, and macOS goes on for a while.
#[test]
fn what_comes_after_the_fingers_are_lifted_ends_nothing() {
    let mut hand = under_way();
    hand.frame(vec![Event::PointerMoved(pos2(100.0, 500.0))]);
    let rolls = wheel(MouseWheelSource::Momentum, vec2(0.0, 9.0));
    assert!(!stops_with(&mut hand, vec![rolls]));
    hand.arrives();
    assert_eq!(*hand.zoom.camera(), on("group:named:antiphon"));
}

#[test]
fn a_press_or_a_wheel_beside_the_map_ends_nothing() {
    let mut hand = on_the_system();
    hand.has_more = true;
    hand.waits();
    hand.zoom.go_into(&id("group:named:antiphon"));
    let above = pos2(200.0, 10.0);
    hand.frame(vec![Event::PointerMoved(above)]);
    hand.waits();
    let turned = wheel(MouseWheelSource::Wheel, vec2(0.0, 9.0));
    hand.frame(vec![button(above, true), turned, Event::Zoom(1.1)]);
    hand.frame(vec![button(above, false)]);
    assert!(hand.zoom.is_moving());
    hand.frame(vec![Event::Zoom(1.1)]);
    assert!(hand.zoom.is_moving());
    // Nor does a key while something else has the focus.
    hand.types(Key::Escape);
    assert!(hand.zoom.is_moving());
}

/// A pane with no room for the map shows nothing, and what was there before can't be clicked.
#[test]
fn nothing_is_clicked_where_nothing_is_drawn() {
    let camera = on(&calls());
    let mut hand = hand(&OF_565, camera.clone());
    let row = (0..29).map(|i| pos2(20.0 * i as f32, 10.0));
    let goes = |hand: &mut Hand, at| {
        hand.zoom.look_from(camera.clone());
        hand.clicks_alone(at).gone_into.is_some()
    };
    let at = row.clone().find(|at| goes(&mut hand, *at)).unwrap();
    hand.pane.y = 30.0;
    assert!(!goes(&mut hand, at));
}

/// Nor is a press beside the map that is let go over it a click, or one with another button.
#[test]
fn a_drag_is_no_click() {
    let mut hand = on_the_system();
    hand.has_more = true;
    hand.waits();
    // On the floor in front of Repertoire, and on that cube.
    let (from, to) = (pos2(75.0, 440.0), pos2(105.0, 400.0));
    hand.clicks(to);
    assert!(hand.zoom.is_moving(), "a click there goes in");
    for from in [from, pos2(10.0, 400.0)] {
        hand.zoom.look_from(on("system:"));
        hand.time += 1.0;
        hand.presses(from);
        assert_eq!(hand.lets_go(to), Pressed::default(), "{from:?}");
    }
    hand.time += 1.0;
    for is_down in [true, false] {
        let other = button_of(PointerButton::Secondary, to, is_down);
        assert_eq!(hand.frame(vec![other]), Pressed::default());
    }
    assert!(!hand.zoom.is_moving());
}

/// Goes in once, whether or not the move is over when the second click comes.
#[test]
fn a_double_click_is_one_click() {
    for (reduced, clicks) in [(false, 2), (true, 2), (false, 3), (true, 3)] {
        let mut hand = on_the_system();
        hand.zoom.reduce_motion(reduced);
        let at = top_of(&hand, &OF_565, COUNTERPOINT);
        for _ in 0..clicks {
            hand.clicks(at);
            hand.waits();
        }
        hand.arrives();
        assert_eq!(*hand.zoom.camera(), on(COUNTERPOINT), "{reduced} {clicks}");
    }
    // All of it in one slow frame.
    let mut hand = on_the_system();
    let at = top_of(&hand, &OF_565, COUNTERPOINT);
    hand.frame(vec![Event::PointerMoved(at)]);
    let twice = [true, false, true, false].map(|is_down| button(at, is_down));
    hand.frame(twice.into());
    hand.arrives();
    assert_eq!(*hand.zoom.camera(), on(COUNTERPOINT));
}

/// Three clicks a fifth of a second apart. The last one is too long after the first, and would end
/// the move if it weren't part of a double click with the second.
#[test]
fn each_click_of_many_counts_from_the_one_before() {
    let mut hand = on_the_system();
    let at = top_of(&hand, &OF_565, "group:named:antiphon");
    for expected in [Some(id("group:named:antiphon")), None, None] {
        assert_eq!(hand.clicks(at).gone_into, expected);
        assert!(hand.zoom.is_moving());
        hand.time += 0.2 - 2.0 * FRAME;
    }
}

/// The second press of a double click ends the move as soon as it is dragged.
#[test]
fn a_double_click_that_is_dragged_ends_the_move() {
    let mut hand = under_way();
    let at = top_of(&on_the_system(), &OF_565, "group:named:antiphon");
    let mut again = on_the_system();
    again.clicks(at);
    again.presses(at);
    again.frame(vec![Event::PointerMoved(at + vec2(5.0, 0.0))]);
    assert!(again.zoom.is_moving(), "that is not far enough");
    again.frame(vec![Event::PointerMoved(at + vec2(7.0, 0.0))]);
    assert!(!again.zoom.is_moving());
    // The pointer alone ends nothing.
    hand.frame(vec![Event::PointerMoved(at + vec2(50.0, 0.0))]);
    assert!(hand.zoom.is_moving());
}

#[test]
fn a_press_that_is_no_double_click_ends_the_move() {
    for (later, by, ends) in [
        (0.25, 0.0, false),
        (0.25, 5.0, false),
        (0.25, 7.0, true),
        (0.35, 0.0, true),
    ] {
        let mut hand = on_the_system();
        let far = "group:named:antiphon";
        let at = top_of(&hand, &OF_565, far);
        hand.clicks(at);
        hand.waits();
        hand.time += later - 2.0 * FRAME;
        let at = at + vec2(by, 0.0);
        hand.frame(vec![Event::PointerMoved(at), button(at, true)]);
        assert_eq!(hand.zoom.is_moving(), !ends, "{later} {by}");
    }
}

#[test]
fn with_less_motion_it_is_there_in_the_next_frame() {
    let mut hand = on_the_system();
    hand.zoom.reduce_motion(true);
    let at = top_of(&hand, &OF_565, COUNTERPOINT);
    hand.clicks(at);
    assert_eq!(*hand.zoom.camera(), on(COUNTERPOINT));
    assert!(!hand.zoom.is_moving());
    // Also if it is asked for on the way.
    let mut hand = under_way();
    hand.zoom.reduce_motion(true);
    hand.waits();
    assert_eq!(*hand.zoom.camera(), on("group:named:antiphon"));
}

/// Or a window that draws only when it is asked to would stop on the way.
#[test]
fn a_moving_map_asks_for_the_next_frame_and_a_still_one_does_not() {
    let mut hand = under_way();
    let mut frames = 0;
    while hand.zoom.is_moving() {
        assert!(hand.asks_again());
        hand.waits();
        frames += 1;
    }
    assert!(frames > 5);
    (0..5).for_each(|_| hand.waits());
    assert!(!hand.asks_again());
}

/// Two applications on both sides of the System, and a File in one from the other's front.
#[test]
fn a_move_is_as_long_as_its_path_and_has_no_jumps() {
    let mut hand = on_the_system();
    hand.zoom.look_from(on("group:named:fermata"));
    hand.zoom.go_into(&id(&calls()));
    hand.waits();
    let (all, _) = solids(&OF_565, hand.zoom.camera(), PANE);
    assert!(all.len() > 100);
    // The size of the System from frame to frame: out first, and then in.
    let system = |hand: &Hand| {
        let (all, _) = solids(&OF_565, hand.zoom.camera(), PANE);
        all[0].size
    };
    let mut sizes = vec![system(&hand)];
    let start = hand.time;
    while hand.zoom.is_moving() {
        hand.waits();
        sizes.push(system(&hand));
    }
    let took = hand.time - start;
    assert!((0.35..=2.2 + 2.0 * FRAME).contains(&took), "{took}");
    let lowest = sizes.iter().copied().fold(f64::INFINITY, f64::min);
    assert!(lowest < 0.7 * sizes[0], "it goes out, to {lowest}");
    assert!(
        sizes
            .windows(2)
            .all(|two| (two[1] / two[0]).ln().abs() < 0.35)
    );
    assert_eq!(*hand.zoom.camera(), on(&calls()));
}

#[test]
fn what_the_world_lacks_is_not_gone_into() {
    let mut hand = on_the_system();
    hand.zoom.go_into(&id("group:named:nobody"));
    hand.waits();
    assert!(!hand.zoom.is_moving());
    assert_eq!(*hand.zoom.camera(), on("system:"));
}

/// The window asks for it by itself, and `show` tells only what the reader did.
#[test]
fn a_move_from_outside_is_not_told_back() {
    let mut hand = on_the_system();
    hand.zoom.select(Some(id("group:named:fugue")));
    hand.zoom.go_into(&id(COUNTERPOINT));
    assert_eq!(hand.frame(vec![]), Pressed::default());
    assert_eq!(hand.zoom.selected(), None);
    hand.arrives();
    assert_eq!(*hand.zoom.camera(), on(COUNTERPOINT));
}

/// The ids and the words of what a reader hears.
fn told(hand: &Hand) -> Vec<(egui::accesskit::NodeId, String)> {
    let nodes = hand.tree().nodes.iter();
    let words = nodes.filter_map(|(id, node)| {
        let words = node.value().or(node.label())?;
        Some((*id, words.to_owned()))
    });
    words.collect()
}

/// By its place in the list the third thing of one floor would be the third of the next.
#[test]
fn a_reader_knows_a_thing_by_the_thing() {
    let mut hand = on_the_system();
    let before = told(&hand);
    hand.zoom.look_from(on(COUNTERPOINT));
    hand.waits();
    let after = told(&hand);
    let mut same = before.iter().filter(|one| {
        let its = after.iter().find(|other| other.0 == one.0);
        its.is_some()
    });
    // The list itself and the text of where you are.
    let same: Vec<_> = same.by_ref().map(|(_, words)| words.as_str()).collect();
    assert_eq!(same.len(), 2, "{same:?}");
    assert!(same.contains(&"Map") && same.contains(&"You are in Polyphony"));

    // The same things in another order are the same things.
    let mut turned = OF_565.clone();
    Arc::make_mut(&mut turned).groups.reverse();
    let other = told(&Hand::on(zoom(&turned, on("system:"), Side::Head), PANE));
    assert_eq!(before.len(), other.len());
    assert!(before.iter().all(|one| other.contains(one)));
}

/// And not of each floor on the way.
#[test]
fn during_a_move_a_reader_hears_of_its_end() {
    let mut hand = on_the_system();
    hand.zoom.look_from(on("group:named:fermata"));
    hand.zoom.go_into(&id(&calls()));
    for _ in 0..20 {
        hand.waits();
        assert!(hand.zoom.is_moving());
        let is_told = told(&hand)
            .iter()
            .any(|(_, words)| words == "You are in Polyphony › Counterpoint › calls.rs");
        assert!(is_told);
    }
}

/// Something that can be done to the map.
#[derive(Debug, Clone)]
pub enum Done {
    Clicks(f32, f32),
    Presses(f32, f32),
    LetsGo(f32, f32),
    Types(Key),
    Drags((f32, f32), (f32, f32)),
    Turns(MouseWheelSource, f32, f32),
    Pinches(f32),
    Waits(u8),
    Resizes(f32, f32),
}

/// The camera's numbers are finite, and some of the System's floor is in the pane.
fn is_in_view(hand: &Hand, world: &World) -> Result<(), TestCaseError> {
    let camera = hand.zoom.camera();
    let numbers = [camera.x, camera.y, camera.size];
    prop_assert!(numbers.iter().all(|it| it.is_finite()), "{camera:?}");
    prop_assert!(camera.size > 0.0);
    // In a pane without room for the map there is nothing to see.
    if hand.pane.y > 41.0 {
        let (_, screen) = solids(world, camera, hand.pane);
        let room = (hand.pane / 4.0).min(Vec2::splat(40.0));
        let pane = Rect::from_min_size(Pos2::ZERO, hand.pane);
        prop_assert!(screen.shows_system(pane.shrink2(room)), "{camera:?}");
    }
    Ok(())
}

/// Does it, and then this has to be so. It has to be so on the way too.
pub fn does(
    hand: &mut Hand,
    it: Done,
    is_so: impl Fn(&Hand) -> Result<(), TestCaseError>,
) -> Result<(), TestCaseError> {
    let pane = hand.pane;
    let at = |x: f32, y: f32| pos2(x * pane.x, y * pane.y);
    match it {
        Done::Clicks(x, y) => drop(hand.clicks_alone(at(x, y))),
        Done::Presses(x, y) => drop(hand.presses(at(x, y))),
        Done::LetsGo(x, y) => drop(hand.lets_go(at(x, y))),
        Done::Types(key) => drop(hand.types(key)),
        Done::Drags(from, to) => {
            hand.presses(at(from.0, from.1));
            hand.lets_go(at(to.0, to.1));
        }
        Done::Turns(source, x, y) => drop(hand.frame(vec![wheel(source, vec2(x, y))])),
        Done::Pinches(times) => drop(hand.frame(vec![Event::Zoom(times)])),
        // Not in each frame, for the time it takes.
        Done::Waits(frames) => {
            for frame in 0..frames {
                hand.waits();
                if frame % 6 == 0 {
                    is_so(hand)?;
                }
            }
        }
        Done::Resizes(x, y) => {
            // egui gives no parts of points.
            hand.pane = vec2(x, y).round();
            hand.waits();
        }
    }
    is_so(hand)
}

pub fn done() -> impl Strategy<Value = Done> {
    let part = || 0.0..1.0_f32;
    let side = || prop_oneof![1.0..60.0_f32, 60.0..1500.0_f32];
    let key = prop::sample::select(vec![
        Key::Escape,
        Key::Enter,
        Key::Plus,
        Key::Minus,
        Key::Num0,
        Key::B,
        Key::ArrowUp,
        Key::ArrowDown,
        Key::ArrowLeft,
        Key::ArrowRight,
    ]);
    let source = prop::sample::select(vec![
        MouseWheelSource::Unknown,
        MouseWheelSource::Wheel,
        MouseWheelSource::Trackpad,
        MouseWheelSource::Momentum,
    ]);
    let far = || prop_oneof![-90.0..90.0_f32, -1e5..1e5_f32];
    prop_oneof![
        4 => (part(), part()).prop_map(|(x, y)| Done::Clicks(x, y)),
        1 => (part(), part()).prop_map(|(x, y)| Done::Presses(x, y)),
        1 => (part(), part()).prop_map(|(x, y)| Done::LetsGo(x, y)),
        5 => key.prop_map(Done::Types),
        2 => ((part(), part()), (part(), part())).prop_map(|(from, to)| Done::Drags(from, to)),
        3 => (source, far(), far()).prop_map(|(source, x, y)| Done::Turns(source, x, y)),
        1 => prop_oneof![0.0..3.0_f32, Just(0.0), Just(f32::INFINITY), Just(f32::NAN)]
            .prop_map(Done::Pinches),
        3 => (0..60_u8).prop_map(Done::Waits),
        1 => (side(), side()).prop_map(|(x, y)| Done::Resizes(x, y)),
    ]
}

proptest! {
    #![proptest_config(ProptestConfig {
        failure_persistence: None,
        ..ProptestConfig::with_cases(48)
    })]

    #[test]
    fn whatever_is_pressed_some_of_the_system_is_in_the_pane(
        packages in prop_oneof![1 => Just(vec![]), 4 => made()],
        all in prop::collection::vec(done(), 40),
    ) {
        let world = world(&packages);
        let mut hand = hand(&world, on("system:"));
        for it in all {
            does(&mut hand, it, |hand| is_in_view(hand, &world))?;
        }
    }
}
