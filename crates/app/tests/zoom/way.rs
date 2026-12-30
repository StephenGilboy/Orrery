//! The row above the map: the way there, and which Commit is shown.

use egui::accesskit::{Action, ActionRequest, Live, NodeId, Role, Toggled, TreeId};
use egui::{Event, Key};

use super::hand::Hand;
use super::in_and_out::{COUNTERPOINT, calls, claims};
use super::told::{PAGE, way_to};
use super::*;

/// The map with the row above it.
pub fn hand(world: &Arc<World>, camera: Camera, pane: Vec2) -> Hand {
    with_the_row(zoom(world, camera, Side::Head), pane)
}

/// The same of a map that is there already.
pub fn hand_on(zoom: Zoom) -> Hand {
    with_the_row(zoom, PANE)
}

fn with_the_row(zoom: Zoom, pane: Vec2) -> Hand {
    let mut hand = Hand::on(zoom, pane);
    hand.has_way = true;
    hand.waits();
    hand
}

/// The buttons above the map with their places, in the order in which a reader meets them.
pub fn buttons(hand: &Hand) -> Vec<(String, Rect, NodeId)> {
    let tree = hand.tree();
    let node = |id: NodeId| &tree.nodes.iter().find(|(it, _)| *it == id).unwrap().1;
    let mut left = vec![tree.tree.as_ref().unwrap().root];
    let mut found = vec![];
    while let Some(id) = left.pop() {
        let node = node(id);
        left.extend(node.children().iter().rev());
        if node.role() != Role::Button {
            continue;
        }
        let at = node.bounds().unwrap();
        let place = Rect::from_min_max(
            pos2(at.x0 as f32, at.y0 as f32),
            pos2(at.x1 as f32, at.y1 as f32),
        );
        found.push((node.label().unwrap().to_owned(), place, id));
    }
    found
}

pub fn names(hand: &Hand) -> Vec<String> {
    buttons(hand).into_iter().map(|(name, ..)| name).collect()
}

pub fn place_of(hand: &Hand, name: &str) -> Rect {
    let all = buttons(hand);
    all.iter().find(|(it, ..)| it == name).unwrap().1
}

/// In one row, in two and with names that are cut, of a thing that isn't in the version shown.
#[test]
fn the_way_stands_above_the_map() {
    let mut lacking = zoom(&EDITED, on("file:app/src/old.rs"), Side::Head);
    let mut there = zoom(&OF_565, on(&claims()), Side::Base);
    let show = move |ui: &mut egui::Ui| {
        ui.spacing_mut().item_spacing.y = 8.0;
        for width in [580.0, 300.0, 200.0] {
            for zoom in [&mut there, &mut lacking] {
                ui.allocate_ui(vec2(width, 0.0), |ui| zoom.show_way(ui));
            }
        }
        there.show(ui, &BTreeSet::new());
    };
    assert_draws(show, "way");
}

pub fn drawn(hand: &Hand) -> Vec<String> {
    let texts = hand.shapes().iter().filter_map(|shape| match shape {
        Shape::Text(text) => {
            let cut = if text.galley.elided { "…" } else { "" };
            Some(format!("{}{cut}", text.galley.text()))
        }
        _ => None,
    });
    texts.collect()
}

proptest! {
    #![proptest_config(ProptestConfig {
        failure_persistence: None,
        ..ProptestConfig::with_cases(96)
    })]

    #[test]
    fn the_buttons_are_the_way_there(
        packages in prop_oneof![1 => Just(vec![]), 4 => made()],
        group in any::<prop::sample::Index>(),
        level in 0..4_usize,
        x in -10.0..110.0,
        y in -10.0..70.0,
        size in prop_oneof![0.1..0.6, 0.6..4.0],
    ) {
        let world = world(&packages);
        let group = group.get(&world.groups);
        let file = group.files.first();
        let function = file.and_then(|file| file.functions.last());
        let on = match (level, file, function) {
            (0, ..) => BlockId::system(),
            (3, _, Some(function)) => function.thing.id.clone(),
            (2 | 3, Some(file), _) => file.thing.id.clone(),
            _ => group.thing.id.clone(),
        };
        let mut hand = hand(&world, on_system(), PANE);
        hand.zoom.look_from(Camera { on, x, y, size, step: None });
        hand.waits();
        let expected = way_to(&world, hand.zoom.camera());
        let mut names = names(&hand);
        prop_assert_eq!(names.split_off(names.len() - 2), ["Before", "After"]);
        prop_assert_eq!(names.len(), expected.len(), "{:?} {:?}", names, expected);
        for (at, (name, expected)) in names.iter().zip(&expected).enumerate() {
            // A File has the end of its path.
            let is_it = if at == 2 { expected.ends_with(name) } else { expected == name };
            prop_assert!(is_it, "{:?} {:?}", names, expected);
        }
    }
}

fn on_system() -> Camera {
    on("system:")
}

/// The width of each pane, and whether the names have one row and the two Commits another.
const WIDTHS: [(f32, bool); 3] = [(580.0, false), (300.0, true), (290.0, true)];

#[test]
fn each_part_of_the_way_goes_there() {
    let ids = [
        "system:".to_owned(),
        COUNTERPOINT.to_owned(),
        calls(),
        claims(),
    ];
    for (width, _) in WIDTHS {
        for (at, there) in ids.iter().enumerate() {
            let mut hand = hand(&OF_565, on(&claims()), vec2(width, 600.0));
            hand.zoom.select(Some(id(&calls())));
            let (_, place, _) = buttons(&hand)[at];
            let pressed = hand.clicks(place.center());
            let expected = Pressed {
                gone_into: Some(id(there)),
                is_left: false,
                is_out: true,
                switched: Vec::new(),
                selected: None,
                moves: Vec::new(),
            };
            assert_eq!(pressed, expected);
            assert_eq!(hand.zoom.selected(), None);
            hand.arrives();
            assert_eq!(*hand.zoom.camera(), on(there), "{width}");
        }
    }
}

#[test]
fn before_and_after_show_that_commit() {
    for (width, _) in WIDTHS {
        let mut hand = hand(&EDITED, on("file:app/src/old.rs"), vec2(width, 600.0));
        let says = |hand: &Hand| drawn(hand).iter().any(|it| it.starts_with("not in"));
        assert!(says(&hand), "{width}");
        for (name, is_said) in [("Before", false), ("After", true), ("After", true)] {
            let camera = hand.zoom.camera().clone();
            let pressed = hand.clicks(place_of(&hand, name).center());
            hand.waits();
            assert_eq!(pressed, Pressed::default());
            assert_eq!(says(&hand), is_said, "{name}");
            assert_eq!(*hand.zoom.camera(), camera);
        }
    }
}

/// Nothing stands over another thing or beside the pane, and each name has a room of its own.
#[test]
fn it_all_has_room_in_one_row_or_two() {
    for (width, has_two) in WIDTHS {
        for (world, camera) in [
            (&*OF_565, on("system:")),
            (&*OF_565, on(COUNTERPOINT)),
            (&*OF_565, on(&claims())),
            (&*EDITED, on("file:app/src/old.rs")),
        ] {
            let hand = hand(world, camera, vec2(width, 600.0));
            let all = buttons(&hand);
            let pane = Rect::from_min_size(Pos2::ZERO, vec2(width, 600.0));
            for (i, (name, place, _)) in all.iter().enumerate() {
                assert!(pane.contains_rect(*place), "{name} {place:?}");
                assert!(place.width() > 16.0, "{name} {place:?}");
                for (other, beside, _) in &all[..i] {
                    assert!(!place.intersects(*beside), "{name} {other}");
                }
            }
            let of_way = all[0].1;
            let of_side = all[all.len() - 1].1;
            assert_eq!(of_side.right(), width - 8.0);
            if all.len() == 6 {
                assert_eq!(of_way.center().y < of_side.top(), has_two, "{width}");
            }
            if all.len() == 3 && width > 200.0 {
                assert_eq!(of_way.center().y, of_side.center().y);
            }
        }
    }
}

/// The longest first, and all of those to the same width.
#[test]
fn names_are_cut_only_where_they_have_no_room() {
    let cut = |width: f32| {
        let hand = hand(&OF_565, on(&claims()), vec2(width, 600.0));
        let wide: Vec<_> = buttons(&hand)[..4].iter().map(|it| it.1.width()).collect();
        let names: Vec<_> = drawn(&hand)
            .into_iter()
            .filter(|it| it != "›")
            .take(4)
            .collect();
        (names, wide)
    };
    let (names, whole) = cut(580.0);
    assert_eq!(
        names,
        ["Polyphony", "Counterpoint", "calls.rs", "claims_for_routed"]
    );
    // A little less, and only the longest name gives way.
    let (names, wide) = cut(560.0);
    assert_eq!(names[..3], ["Polyphony", "Counterpoint", "calls.rs"]);
    assert_eq!(names[3], "claims_for_routed…");
    assert_eq!(wide[..3], whole[..3]);
    let (names, wide) = cut(290.0);
    assert!(names.iter().all(|name| name.ends_with('…')), "{names:?}");
    assert!(wide.iter().all(|it| (it - wide[0]).abs() < 0.1), "{wide:?}");
}

#[test]
fn a_system_without_groups_has_its_name_there() {
    let world = super::empty::nothing();
    let mut hand = hand(&world, on_system(), PANE);
    assert_eq!(names(&hand), ["Polyphony", "Before", "After"]);
    let pressed = hand.clicks(place_of(&hand, "Polyphony").center());
    assert_eq!(pressed.gone_into, Some(BlockId::system()));
    hand.arrives();
    assert_eq!(*hand.zoom.camera(), on_system());
}

/// The map has the focus from the next frame on, and what pressed the button is not also for the
/// map.
#[test]
fn a_part_that_was_pressed_gives_the_map_the_focus() {
    let mut hand = hand(&OF_565, on(&claims()), PANE);
    // Tab goes to the first button.
    hand.types(Key::Tab);
    hand.waits();
    hand.types(Key::Tab);
    hand.waits();
    hand.zoom.select(Some(id(&calls())));
    let of_button = hand.focus();
    assert!(of_button.is_some());
    let pressed = hand.types(Key::Enter);
    assert_eq!(pressed.gone_into, Some(id(COUNTERPOINT)));
    assert_ne!(hand.focus(), of_button);
    hand.arrives();
    assert_eq!(*hand.zoom.camera(), on(COUNTERPOINT));
    // Now the keys are the map's.
    let pressed = hand.types(Key::Escape);
    assert_eq!(pressed.gone_into, Some(BlockId::system()));
}

/// Marks that turn text around, and names without end.
#[test]
fn odd_names_are_written_with_numbers() {
    let package = format!("app\u{202E}{}", "x".repeat(100_000));
    let files = [MadeFile::new("app/src/a\u{202E}.rs", Edit::Changed, &[])];
    let world = Arc::new(world_of(&[("app", &package, 900)], 10, &files));
    let camera = Camera::in_front_of(world.groups[0].files[0].thing.id.clone());
    let mut hand = hand(&world, camera, PANE);
    let whole = format!("app[U+202E]{}…", "x".repeat(996));
    assert_eq!(
        names(&hand)[1..3],
        [whole.clone(), "a[U+202E].rs".to_owned()]
    );
    // And as a hint.
    hand.frame(vec![Event::PointerMoved(place_of(&hand, &whole).center())]);
    hand.time += 1.0;
    (0..3).for_each(|_| hand.waits());
    assert!(drawn(&hand).contains(&whole));
    assert!(!drawn(&hand).iter().any(|text| text.contains('\u{202E}')));
}

/// The whole path of a File shows once the pointer rests on it.
#[test]
fn a_part_has_its_whole_name_as_a_hint() {
    let mut hand = hand(&OF_565, on(&claims()), PANE);
    let path = calls().trim_start_matches("file:").to_owned();
    assert!(!drawn(&hand).contains(&path));
    hand.frame(vec![Event::PointerMoved(
        place_of(&hand, "calls.rs").center(),
    )]);
    hand.time += 1.0;
    (0..3).for_each(|_| hand.waits());
    assert!(drawn(&hand).contains(&path));
}

/// What the reader hears of where it is, whether that is said by itself, and its things.
pub fn told(hand: &Hand) -> (String, Vec<(NodeId, String)>) {
    let nodes = &hand.tree().nodes;
    let is_way = |node: &egui::accesskit::Node| {
        let value = node.value().unwrap_or_default();
        node.role() == Role::Label && value.starts_with("You are in")
    };
    let (_, way) = nodes.iter().find(|(_, node)| is_way(node)).unwrap();
    assert_eq!(way.live(), Some(Live::Polite));
    let things = nodes
        .iter()
        .filter(|(_, node)| node.role() == Role::ListBoxOption);
    let things = things.map(|(id, node)| {
        assert!(node.supports_action(Action::Click));
        (*id, node.label().unwrap().to_owned())
    });
    (way.value().unwrap().to_owned(), things.collect())
}

pub fn asks(target_node: NodeId, action: Action) -> Event {
    Event::AccessKitActionRequest(ActionRequest {
        action,
        target_tree: TreeId::ROOT,
        target_node,
        data: None,
    })
}

#[test]
fn a_reader_goes_in_by_a_press_on_an_item() {
    let mut hand = hand(&OF_565, on_system(), PANE);
    let mut way = "You are in Polyphony".to_owned();
    let parts = [
        (
            "library Counterpoint",
            "Counterpoint",
            COUNTERPOINT.to_owned(),
        ),
        ("calls.rs", "calls.rs", calls()),
        ("claims_for_routed", "claims_for_routed", claims()),
    ];
    for (words, name, there) in parts {
        let (told_way, things) = told(&hand);
        assert_eq!(told_way, way);
        let mut all = things.iter();
        let (item, _) = all.find(|(_, label)| label.contains(words)).unwrap();
        // Another action is none of the map's.
        assert_eq!(
            hand.frame(vec![asks(*item, Action::ScrollIntoView)]),
            Pressed::default()
        );
        let pressed = hand.frame(vec![asks(*item, Action::Click)]);
        assert_eq!(pressed.gone_into, Some(id(&there)));
        // It hears of the end at once.
        way = format!("{way} › {name}");
        assert_eq!(told(&hand).0, way);
        hand.arrives();
        assert_eq!(*hand.zoom.camera(), on(&there));
        // And the keys are the map's from here on.
        assert_eq!(hand.zoom.selected(), None);
        assert!(hand.focus().is_some());
    }
    hand.types(Key::Escape);
    assert_eq!(
        told(&hand).0,
        "You are in Polyphony › Counterpoint › calls.rs"
    );
}

#[test]
fn it_says_that_what_you_are_in_is_not_in_this_version() {
    let mut hand = hand(&EDITED, on("file:app/src/old.rs"), PANE);
    assert!(told(&hand).0.ends_with(" › old.rs, not in this version"));
    hand.zoom.show_side(Side::Base);
    hand.waits();
    assert!(told(&hand).0.ends_with(" › old.rs"));
}

#[test]
fn the_design_page_has_the_words_of_the_row() {
    for words in [
        "Polyphony › Counterpoint › calls.rs › claims_for_routed",
        "Before",
        "After",
        "not in this version",
        ", not in this version",
    ] {
        assert!(PAGE.contains(&format!("`{words}`")), "the page has {words}");
    }
}

/// Only the names of a System with one group and short ones could have room beside the two Commits,
/// but for what says that it isn't in this version.
#[test]
fn a_second_row_comes_only_where_a_cut_name_would_be_too_narrow() {
    let rows = |world: &Arc<World>, camera: Camera, width: f32| {
        let hand = hand(world, camera, vec2(width, 600.0));
        let all = buttons(&hand);
        1 + usize::from(all[0].1.bottom() < all[all.len() - 1].1.top())
    };
    let first = |world: &Arc<World>, camera: &Camera| {
        let widths = (200..700).rev().map(|width| width as f32);
        let mut widths = widths.step_by(4);
        widths.find(|width| rows(world, camera.clone(), *width) == 2)
    };
    // Four names of at least 48 points, with 5 on each side, three signs of 12 between them, the
    // two buttons and what is free: the last width at which that has room is this.
    let sides = {
        let hand = hand(&OF_565, on_system(), PANE);
        let of = |name| place_of(&hand, name).width() + 8.0;
        of("Before") + of("After")
    };
    let least = 16.0 + 4.0 * 58.0 + 36.0 + sides;
    let at = first(&OF_565, &on(&claims())).unwrap();
    assert!(at < least && at > least - 5.0, "{at} {least}");
    // The name of the System has room as it is, however narrow others would have to be.
    let empty = super::empty::nothing();
    let mut short = Zoom::new(empty, "ab");
    short.look_from(on_system());
    let mut hand = Hand::on(short, vec2(200.0, 600.0));
    hand.has_way = true;
    hand.waits();
    let all = buttons(&hand);
    assert_eq!(all[0].1.center().y, all[2].1.center().y);
}

/// It keeps to its own place between the names and the two Commits.
#[test]
fn what_says_that_it_is_lacking_stands_beside_the_names() {
    for width in 200..600 {
        let hand = hand(
            &EDITED,
            on("file:app/src/old.rs"),
            vec2(width as f32, 600.0),
        );
        let words = hand.shapes().iter().find_map(|shape| match shape {
            Shape::Text(text) if text.galley.text() == "not in this version" => {
                Some(text.visual_bounding_rect())
            }
            _ => None,
        });
        let words = words.unwrap();
        for (name, place, _) in buttons(&hand) {
            assert!(!place.intersects(words), "{width} {name}");
        }
    }
}

/// The one that is shown is filled.
#[test]
fn the_shown_commit_is_filled() {
    for (side, shown, other) in [
        (Side::Head, "After", "Before"),
        (Side::Base, "Before", "After"),
    ] {
        let mut hand = hand(&OF_565, on_system(), PANE);
        hand.zoom.show_side(side);
        hand.waits();
        let is_filled = |name| {
            let place = place_of(&hand, name);
            hand.shapes().iter().any(|shape| match shape {
                Shape::Rect(rect) => {
                    rect.rect.center().distance(place.center()) < 1.0 && rect.fill == look::TEXT
                }
                _ => false,
            })
        };
        assert!(is_filled(shown) && !is_filled(other), "{shown}");
        // And a reader hears it.
        let toggled = |name| {
            let mut nodes = hand.tree().nodes.iter();
            let button = nodes.find(|(_, node)| node.label() == Some(name));
            button.unwrap().1.toggled()
        };
        assert_eq!(toggled(shown), Some(Toggled::True));
        assert_eq!(toggled(other), Some(Toggled::False));
    }
}

/// So that whoever goes there with Tab sees it.
#[test]
fn a_part_with_the_focus_has_a_ring() {
    let mut hand = hand(&OF_565, on(&claims()), PANE);
    let place = place_of(&hand, "Polyphony");
    let rings = |hand: &Hand| {
        let shapes = hand.shapes().iter().filter(|shape| match shape {
            Shape::Rect(rect) => {
                !rect.stroke.is_empty() && rect.rect.center().distance(place.center()) < 1.0
            }
            _ => false,
        });
        shapes.count()
    };
    assert_eq!(rings(&hand), 0);
    hand.types(Key::Tab);
    hand.waits();
    assert_eq!(rings(&hand), 1);
}

/// Also while the way before it gets shorter, as Claude may make it.
#[test]
fn a_button_keeps_the_focus_when_the_way_changes() {
    let mut hand = hand(&OF_565, on(&claims()), PANE);
    let focused = |hand: &Hand| {
        let tree = hand.tree();
        let mut nodes = tree.nodes.iter();
        let (_, node) = nodes.find(|(id, _)| *id == tree.focus).unwrap();
        node.label().map(str::to_owned)
    };
    // Past the four parts and `Before`.
    for _ in 0..6 {
        hand.types(Key::Tab);
        hand.waits();
    }
    assert_eq!(focused(&hand).as_deref(), Some("After"));
    hand.zoom.look_from(on_system());
    hand.waits();
    hand.waits();
    assert_eq!(names(&hand).len(), 3);
    assert_eq!(focused(&hand).as_deref(), Some("After"));
}
