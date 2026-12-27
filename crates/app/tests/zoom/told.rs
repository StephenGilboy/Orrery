//! The map in words, as the accessibility tree has them.

use egui::accesskit::Role;
use egui_kittest::Node;
use egui_kittest::kittest::NodeT;

use super::*;

/// What the tree has of the map.
#[derive(Debug, Clone, PartialEq)]
struct Told {
    /// The texts of the list, each with its place.
    texts: Vec<(String, Rect)>,
}

impl Told {
    fn words(&self) -> Vec<&str> {
        self.texts.iter().map(|(words, _)| words.as_str()).collect()
    }
}

/// What a reader is told of the map in a pane of this size.
fn told_in(mut zoom: Zoom, pane: Vec2) -> Told {
    let harness = Harness::builder()
        .with_size(pane)
        .with_context_setup(|context| context.set_fonts(look::fonts()))
        .build_ui(move |ui| {
            let all = ui.ctx().content_rect();
            ui.scope_builder(egui::UiBuilder::new().max_rect(all), |ui| {
                ui.set_clip_rect(all);
                zoom.show(ui, &BTreeSet::new());
            });
        });
    let is_list = |node: &Node<'_>| node.accesskit_node().role() == Role::ListBox;
    let mut nodes = harness.root().children_recursive();
    let map = nodes.find(is_list).expect("the map is a list");
    assert_eq!(map.accesskit_node().label().as_deref(), Some("Map"));
    let text = |node: Node<'_>| {
        let its = node.accesskit_node();
        assert_eq!(its.role(), Role::Label);
        assert_eq!(node.children().count(), 0);
        // It isn't one of the things, so it can't be selected.
        assert_eq!(its.is_selected(), None);
        (its.value().unwrap(), node.rect())
    };
    Told {
        texts: map.children().map(text).collect(),
    }
}

fn told_at(world: &Arc<World>, camera: Camera) -> Told {
    told_in(zoom(world, camera, Side::Head), PANE)
}

const PAGE: &str = include_str!("../../../../development/design/pull-request-view.md");

/// Two Files of one name in one Package.
fn alike() -> Arc<World> {
    let functions = [("ScopeClaims::new", Edit::Changed)];
    let files = [
        MadeFile::new("app/src/a/lib.rs", Edit::Changed, &functions),
        MadeFile::new("app/src/b/lib.rs", Edit::Changed, &functions),
    ];
    Arc::new(world_of(&[("app", "app", 900)], 10, &files))
}

#[test]
fn it_says_first_where_you_are() {
    let calls = format!("file:{}", worlds::CALLS);
    let alike = alike();
    for (world, thing, words) in [
        (&*OF_565, "system:", "You are in Polyphony"),
        (
            &OF_565,
            "group:named:counterpoint",
            "You are in Polyphony › Counterpoint",
        ),
        (
            &OF_565,
            "group:shared",
            "You are in Polyphony › Shared packages",
        ),
        (&OF_565, "group:root", "You are in Polyphony › (root)"),
        (
            &OF_565,
            &calls,
            "You are in Polyphony › Counterpoint › calls.rs",
        ),
        (
            &alike,
            "file:app/src/a/lib.rs",
            "You are in Polyphony › app › a/lib.rs",
        ),
        (
            &alike,
            "function:app/src/a/lib.rs//ScopeClaims::new",
            "You are in Polyphony › app › a/lib.rs › ScopeClaims::new",
        ),
    ] {
        let told = told_at(world, on(thing));
        assert_eq!(told.words()[0], words);
        assert!(PAGE.contains(&format!("`{words}`")), "the page has {words}");
        let pane = Rect::from_min_size(Pos2::ZERO, PANE);
        assert_eq!(told.texts[0].1, pane, "{thing}");
    }
}

/// From a size of 0.54 on, as with the names inside.
#[test]
fn you_are_in_a_thing_that_is_more_than_half_open() {
    for (size, words) in [
        (0.53, "You are in Polyphony"),
        (0.55, "You are in Polyphony › Counterpoint"),
    ] {
        let camera = Camera {
            size,
            ..on("group:named:counterpoint")
        };
        assert_eq!(told_at(&OF_565, camera).words()[0], words, "{size}");
    }
}

/// The camera says how it got there, and not where that is.
#[test]
fn you_are_where_the_middle_of_the_pane_is() {
    let at = |thing: &str, x: f64| {
        let camera = Camera { x, ..on(thing) };
        let told = told_at(&OF_565, camera);
        told.words()[0].to_owned()
    };
    // Overture is right of Fermata, or whatever stands there: a cube is 15 of 20 wide.
    let own = "You are in Polyphony › Fermata";
    assert_eq!(at("group:named:fermata", 95.0), own);
    // Between two, and then on the next one.
    assert_eq!(at("group:named:fermata", 118.0), "You are in Polyphony");
    let next = at("group:named:fermata", 190.0);
    assert!(
        next != own && next.starts_with("You are in Polyphony › "),
        "{next}"
    );
    assert_eq!(at("system:", 5000.0), "You are in Polyphony");
}

/// The line that the eye has, and also where that has no room.
#[test]
fn an_empty_floor_is_told_after_that() {
    let tests = empty::with_same_tests(12);
    for (world, thing, line) in [
        (&empty::nothing(), "system:", "Nothing to show"),
        (
            &empty::without_files(12, 3),
            "group:alone:app",
            "No files drawn here: 12 files of tests and 3 other files didn't change",
        ),
        (
            &tests,
            "file:app/tests/all.rs",
            "No functions drawn here: 12 tests didn't change",
        ),
        (
            &EDITED,
            "function:app/src/both.rs//changes",
            "Nothing here yet",
        ),
    ] {
        for pane in [PANE, vec2(60.0, 600.0)] {
            let zoom = zoom(world, on(thing), Side::Head);
            let told = told_in(zoom, pane);
            assert_eq!(told.words()[1..], [line], "{thing}");
        }
    }
}

/// Its place is the part of the floor that is in the pane.
#[test]
fn the_line_of_an_empty_floor_has_the_place_of_that() {
    let camera = on("file:GLOSSARY.md");
    let place = told_at(&OF_565, camera.clone()).texts[1].1;
    let (all, screen) = solids(&OF_565, &camera, PANE);
    let its = all.iter().find(|it| it.id == camera.on).unwrap();
    let floor = its.with_all_corners().outline;
    let floor: Vec<_> = floor.iter().map(|at| screen.at(*at, 0.0)).collect();
    // The floor inside is a little smaller than the ground of the thing.
    let around = Rect::from_points(&floor);
    assert!(around.expand(0.1).contains_rect(place), "{place} {around}");
    assert!(around.width() - place.width() < 0.04 * around.width());
    assert!(around.height() - place.height() < 0.04 * around.height());

    let near = Camera {
        size: 9.0,
        ..camera
    };
    let place = told_at(&OF_565, near).texts[1].1;
    assert_eq!(place, Rect::from_min_size(Pos2::ZERO, PANE));
}

#[test]
fn a_pane_without_room_for_the_map_tells_it_all_the_same() {
    for (thing, words) in [
        ("system:", &["You are in Polyphony"][..]),
        (
            "file:GLOSSARY.md",
            &[
                "You are in Polyphony › (root) › GLOSSARY.md",
                empty::NO_FUNCTIONS,
            ],
        ),
    ] {
        let zoom = zoom(&OF_565, on(thing), Side::Head);
        assert_eq!(told_in(zoom, vec2(300.0, 30.0)).words(), words);
    }
}

/// Marks that turn text around, line breaks and names without end.
#[test]
fn odd_names_are_told_by_their_numbers() {
    let long = "x".repeat(100_000);
    let path = format!("app/src/{long}.rs");
    let function = format!("a\u{202E}b{long}");
    let files = [
        MadeFile::new("app/src/\u{202E}sr.rs", Edit::Changed, &[]),
        MadeFile::new(&path, Edit::Changed, &[(&function, Edit::Changed)]),
    ];
    let package = format!("app\u{200B}{long}");
    let world = Arc::new(world_of(&[("app", &package, 900)], 10, &files));
    let told = |thing: &BlockId, system: &str| {
        let mut zoom = Zoom::new(world.clone(), system);
        zoom.look_from(Camera::in_front_of(thing.clone()));
        told_in(zoom, PANE).words()[0].to_owned()
    };
    let group = &world.groups[0];
    let group_told = format!("app[U+200B]{}…", "x".repeat(996));
    assert_eq!(
        told(&group.thing.id, "a\nb"),
        format!("You are in a[U+000A]b › {group_told}")
    );
    let odd = |file: &&service::world::File| file.functions.is_empty();
    let file = group.files.iter().find(odd).unwrap();
    assert_eq!(
        told(&file.thing.id, "a"),
        format!("You are in a › {group_told} › [U+202E]sr.rs")
    );
    let file = group.files.iter().find(|file| !odd(file)).unwrap();
    assert_eq!(
        told(&file.functions[0].thing.id, &long),
        format!(
            "You are in {x}{end}… › {group_told} › {x}{end}… › a[U+202E]b{x}x…",
            x = "x".repeat(996),
            end = "xxxx",
        )
    );
}

proptest! {
    #![proptest_config(ProptestConfig {
        failure_persistence: None,
        ..ProptestConfig::with_cases(128)
    })]

    /// The deepest thing under the middle of the pane that is more than half open, worked out from
    /// the System's corner.
    #[test]
    fn it_says_the_floor_that_the_middle_of_the_pane_is_on(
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
        let camera = Camera { on, x, y, size };
        let (all, screen) = solids(&world, &camera, PANE);
        let is_in = |id: &BlockId| {
            let solid = all.iter().find(|it| it.id == *id).unwrap();
            screen.is_over(solid) && solid.size > 0.54
        };
        let mut expected = vec!["You are in Polyphony".to_owned()];
        if let Some(group) = world.groups.iter().find(|it| is_in(&it.thing.id)) {
            expected.push(group.name.clone());
            if let Some(file) = group.files.iter().find(|it| is_in(&it.thing.id)) {
                expected.push(file.path.to_string());
                let mut functions = file.functions.iter();
                let function = functions.find(|it| is_in(&it.thing.id));
                expected.extend(function.map(|it| it.name.to_string()));
            }
        }
        let told = told_at(&world, camera);
        let parts: Vec<_> = told.words()[0].split(" › ").collect();
        prop_assert_eq!(parts.len(), expected.len(), "{:?} {:?}", parts, expected);
        for (at, (part, expected)) in parts.iter().zip(&expected).enumerate() {
            // A File has the end of its path.
            let is_it = if at == 2 { expected.ends_with(part) } else { expected == part };
            prop_assert!(is_it, "{:?} {:?}", parts, expected);
        }
    }
}
