//! The map in words, as the accessibility tree has them.

use egui::accesskit::Role;
use egui_kittest::Node;
use egui_kittest::kittest::NodeT;
use service::api::StepNumber;
use service::world::{Changed, Presence};

use super::*;

/// What the tree has of the map.
#[derive(Debug, Clone, PartialEq)]
struct Told {
    /// The texts of the list, each with its place.
    texts: Vec<(String, Rect)>,
    /// The things of the list, which come after them.
    things: Vec<Item>,
    /// The bands of a decision, each with how many of the things come before it.
    bands: Vec<(String, Rect, usize)>,
    /// The words that the reader is on.
    on: String,
}

/// A thing in the tree.
#[derive(Debug, Clone, PartialEq)]
struct Item {
    words: String,
    at: Rect,
    is_selected: bool,
}

impl Told {
    fn words(&self) -> Vec<&str> {
        self.texts.iter().map(|(words, _)| words.as_str()).collect()
    }
}

/// What a reader is told of the map in a pane of this size.
fn told_in(zoom: Zoom, pane: Vec2) -> Told {
    told_without(zoom, pane, BTreeSet::new())
}

/// The same with the changes in these things folded.
fn told_without(mut zoom: Zoom, pane: Vec2, folded: BTreeSet<BlockId>) -> Told {
    let harness = Harness::builder()
        .with_size(pane)
        .with_context_setup(|context| context.set_fonts(look::fonts()))
        .build_ui(move |ui| {
            let all = ui.ctx().content_rect();
            ui.scope_builder(egui::UiBuilder::new().max_rect(all), |ui| {
                ui.set_clip_rect(all);
                zoom.show(ui, &folded);
            });
        });
    let is_list = |node: &Node<'_>| node.accesskit_node().role() == Role::ListBox;
    let mut nodes = harness.root().children_recursive();
    let map = nodes.find(is_list).expect("the map is a list");
    assert_eq!(map.accesskit_node().label().as_deref(), Some("Map"));
    let on = map.accesskit_node().active_descendant().unwrap().id();
    let mut told = Told {
        texts: vec![],
        things: vec![],
        bands: vec![],
        on: String::new(),
    };
    for node in map.children() {
        let its = node.accesskit_node();
        assert_eq!(node.children().count(), 0);
        let words = match its.role() {
            Role::Label => {
                // It isn't one of the things, so it can't be selected.
                assert_eq!((its.is_selected(), its.label()), (None, None));
                let words = its.value().unwrap();
                if is_of_band(&words) {
                    let before = told.things.len();
                    told.bands.push((words.clone(), node.rect(), before));
                } else {
                    assert!(told.things.is_empty() && told.bands.is_empty());
                    told.texts.push((words.clone(), node.rect()));
                }
                words
            }
            role => {
                assert_eq!((role, its.value()), (Role::ListBoxOption, None));
                let words = its.label().unwrap();
                told.things.push(Item {
                    words: words.clone(),
                    at: node.rect(),
                    is_selected: its.is_selected().unwrap(),
                });
                words
            }
        };
        if its.id() == on {
            told.on = words;
        }
    }
    told
}

fn is_of_band(words: &str) -> bool {
    words.starts_with("way ") || words.starts_with("first, ") || words.contains(" more way")
}

/// Without a reader the frame has no tree. That nothing is worked out for one can't be seen here.
#[test]
fn nothing_is_told_while_no_reader_asks() {
    let input = RawInput {
        screen_rect: Some(Rect::from_min_size(Pos2::ZERO, PANE)),
        ..RawInput::default()
    };
    for is_asked in [false, true] {
        let context = Context::default();
        context.set_fonts(look::fonts());
        if is_asked {
            context.enable_accesskit();
        }
        let mut zoom = zoom(&OF_565, on("system:"), Side::Head);
        let output = context.run_ui(input.clone(), |ui| drop(zoom.show(ui, &BTreeSet::new())));
        let has_tree = output.platform_output.accesskit_update.is_some();
        output.drop_without_applying_deltas();
        assert_eq!(has_tree, is_asked);
    }
}

/// What a reader hears of the selected thing, which stands on the floor you are on.
pub fn selected_in(zoom: Zoom) -> String {
    let things = told_in(zoom, PANE).things.into_iter();
    let mut selected = things.filter(|it| it.is_selected).map(|it| it.words);
    selected.next().unwrap()
}

/// What a reader hears of each thing or part on the floor you are on, with its place and whether it
/// is selected.
pub fn items(zoom: Zoom) -> Vec<(String, Rect, bool)> {
    let things = told_in(zoom, PANE).things.into_iter();
    things.map(|it| (it.words, it.at, it.is_selected)).collect()
}

/// What a reader hears of each band on the floor you are on, with its place and how many parts come
/// before it.
pub fn bands(zoom: Zoom) -> Vec<(String, Rect, usize)> {
    told_in(zoom, PANE).bands
}

/// The texts that a reader hears before all things: where you are, and the line on an empty floor.
pub fn texts(zoom: Zoom) -> Vec<String> {
    let texts = told_in(zoom, PANE).texts.into_iter();
    texts.map(|(words, _)| words).collect()
}

fn told_at(world: &Arc<World>, camera: Camera) -> Told {
    told_in(zoom(world, camera, Side::Head), PANE)
}

pub const PAGE: &str = include_str!("../../../../development/design/pull-request-view.md");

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

/// The way to the deepest thing under the middle of the pane that is more than half open, from the
/// System on, with whole names.
pub fn way_to(world: &World, camera: &Camera) -> Vec<String> {
    let (all, screen) = solids(world, camera, PANE);
    let is_in = |id: &BlockId| {
        let solid = all.iter().find(|it| it.id == *id).unwrap();
        screen.is_over(solid) && solid.size > 0.54
    };
    let mut way = vec!["Polyphony".to_owned()];
    if let Some(group) = world.groups.iter().find(|it| is_in(&it.thing.id)) {
        way.push(group.name.clone());
        if let Some(file) = group.files.iter().find(|it| is_in(&it.thing.id)) {
            way.push(file.path.to_string());
            let mut functions = file.functions.iter();
            let function = functions.find(|it| is_in(&it.thing.id));
            way.extend(function.map(|it| it.name.to_string()));
        }
    }
    way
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
        let camera = Camera { on, x, y, size, step: None };
        let mut expected = way_to(&world, &camera);
        expected[0] = "You are in Polyphony".to_owned();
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

fn words(told: &Told) -> Vec<&str> {
    told.things.iter().map(|it| it.words.as_str()).collect()
}

/// In each of the three Steps: the code, the tests, and the documents.
#[test]
fn the_things_on_the_floor_follow_in_the_order_of_the_world() {
    for (step, library, root) in [
        (1, "in this step", "in step 3"),
        (2, "in this step", "in step 3"),
        (3, "in steps 1 and 2", "in this step"),
    ] {
        let mut zoom = zoom(&OF_565, on("system:"), Side::Head);
        zoom.go_to(StepNumber::new(step).unwrap());
        let told = told_in(zoom, PANE);
        assert_eq!(told.words(), ["You are in Polyphony"]);
        let expected = [
            "application Antiphon",
            "library Arpeggio",
            "application Backup",
            "application Cadence",
            &format!("library Counterpoint, changed, {library}"),
            "application Echo",
            "application Fermata",
            "application Fugue",
            "application Mail capture",
            "application Overture",
            "application Repertoire",
            "application Tonic",
            "shared packages",
            &format!("root, changed, {root}"),
        ];
        assert_eq!(words(&told), expected, "{step}");
    }
}

/// A cube keeps its place when others come before it, so the first can stand in front.
#[test]
fn the_order_is_not_that_of_the_places() {
    let mut world = World::clone(&EDITED);
    let functions = &mut world.groups[0].files[1].functions;
    functions.reverse();
    let names: Vec<_> = functions.iter().map(|it| it.name.to_string()).collect();
    let mut last = OF_565.groups[13].clone();
    last.thing.id = id("group:named:last");
    world.groups.insert(0, last);
    let world = Arc::new(world);
    let told = told_at(&world, on("system:"));
    let kinds = words(&told)
        .iter()
        .map(|it| it.split(',').next().unwrap())
        .collect::<Vec<_>>();
    assert_eq!(kinds, ["root", "package app", "root"]);
    let told = told_at(&world, on("file:app/src/both.rs"));
    let told = words(&told);
    assert_eq!(told.len(), 4);
    for (words, name) in told.iter().zip(names) {
        assert!(words.starts_with(&format!("function {name}")), "{told:?}");
    }
}

/// Its paths stand in the order of the World, by Package and then by path, and not as they are
/// drawn. Two of them, and the first and the last, are held word for word.
#[test]
fn an_application_tells_its_files_by_their_whole_paths() {
    let told = told_at(&OF_565, on("group:named:counterpoint"));
    let group = OF_565.groups.iter().find(|it| it.name == "Counterpoint");
    let files = &group.unwrap().files;
    let paths = files.iter().map(|file| file.path.as_str());
    let words = words(&told);
    let told: Vec<_> = words
        .iter()
        .map(|words| words.split([' ', ',']).nth(3).unwrap())
        .collect();
    assert_eq!(told, paths.collect::<Vec<_>>());
    let changed = words.iter().filter(|it| it.contains(','));
    assert_eq!(
        words[0],
        "file of code crates/counterpoint/src/access_assertion.rs"
    );
    assert_eq!(
        changed.copied().collect::<Vec<_>>(),
        [
            "file of code crates/counterpoint/src/calls.rs, its code changed, in this step",
            "file of tests crates/counterpoint/tests/calls_behaviour.rs, changed, in step 2",
            "file of tests crates/counterpoint-wasm/tests/entry_points.rs, changed, in step 2",
            "file of tests edge/packages/counterpoint/test/acceptance.test.ts, changed, in step 2",
            "file of tests edge/packages/counterpoint/test/policy.test.ts, changed, in step 2",
            "file of tests edge/packages/counterpoint/test/security.test.ts, changed, in step 2",
        ]
    );
}

#[test]
fn a_file_tells_its_functions_by_their_whole_names() {
    let told = told_at(&OF_565, on(&format!("file:{}", worlds::CALLS)));
    let expected = [
        "motif_for_binding",
        "is_reserved",
        "CallContext::verified",
        "CallContext::chat",
        "CallContext::issuer",
        "CallContext::subject",
        "CallContext::grant",
        "CallContext::token_scopes",
        "CallContext::request",
        "BoundMotifs::new",
        "BoundMotifs::from_snapshot",
        "BoundMotifs::accept_manifest",
        "BoundMotifs::manifests",
        "BoundMotifs::visible_tools",
        "BoundMotifs::route",
        "BoundMotifs::claims_for_call",
        "BoundMotifs::check_call",
        "claims_for_routed, its code changed, in this step",
        "missing_scope",
        "last_used_due",
    ]
    .map(|name| format!("function {name}"));
    assert_eq!(words(&told), expected);
    // With the floor's back left corner in the middle, most of them are outside the pane.
    let beside = Camera {
        x: 0.5,
        y: 0.5,
        size: 2.0,
        ..on(&format!("file:{}", worlds::CALLS))
    };
    let told = told_at(&OF_565, beside);
    let pane = Rect::from_min_size(Pos2::ZERO, PANE);
    let outside = told.things.iter().filter(|it| !it.at.intersects(pane));
    assert!(outside.count() > 10);
    assert_eq!(words(&told), expected);
}

/// What happened, on both sides of the change.
#[test]
fn each_thing_says_what_happened_to_it() {
    let functions = [
        ("same", Edit::Same),
        ("changes", Edit::Changed),
        ("comment", Edit::Comment),
        ("comes", Edit::Added),
        ("goes", Edit::Removed),
        ("test_same", Edit::Same),
        ("test_changes", Edit::Changed),
        ("test_comment", Edit::Comment),
        ("test_comes", Edit::Added),
        ("test_goes", Edit::Removed),
    ];
    let files = [
        MadeFile::new("app/src/both.rs", Edit::Changed, &functions),
        MadeFile::new("app/src/new.rs", Edit::Added, &[("one", Edit::Added)]),
        MadeFile::new("app/src/old.rs", Edit::Removed, &[("one", Edit::Removed)]),
        MadeFile::new("app/src/same.rs", Edit::Same, &functions[..1]),
        MadeFile::new("app/src/said.rs", Edit::Changed, &functions[2..3]),
        MadeFile::new("app/tests/new.rs", Edit::Added, &[("one", Edit::Added)]),
        MadeFile::new("app/tests/old.rs", Edit::Removed, &[("one", Edit::Removed)]),
        MadeFile::new(
            "app/tests/same.rs",
            Edit::Changed,
            &[("one", Edit::Changed)],
        ),
        MadeFile::new("app/NEW.md", Edit::Added, &[]),
        MadeFile::new("app/OLD.md", Edit::Removed, &[]),
        MadeFile::new("app/SAME.md", Edit::Changed, &[]),
    ];
    let world = Arc::new(world_of(&[("app", "app", 900)], 10, &files));
    // What the other Commit alone has isn't in this version.
    let said = |thing: &str, base: &[&str], head: &[&str], lines: &[&str]| {
        for (side, lacking) in [(Side::Base, base), (Side::Head, head)] {
            let told = told_in(zoom(&world, on(thing), side), PANE);
            let line = |line: &&str| {
                let is_lacking = lacking.iter().any(|name| line.contains(name));
                let end = if is_lacking {
                    ", not in this version"
                } else {
                    ""
                };
                format!("{line}{end}")
            };
            let expected: Vec<_> = lines.iter().map(line).collect();
            assert_eq!(words(&told), expected, "{side:?}");
        }
    };
    said(
        "group:alone:app",
        &["NEW.md", "new.rs"],
        &["OLD.md", "old.rs"],
        &[
            "document app/NEW.md, new, in step 3",
            "document app/OLD.md, removed, in step 3",
            "document app/SAME.md, changed, in step 3",
            "file of code app/src/both.rs, its code changed, in this step",
            "file of code app/src/new.rs, new, in this step",
            "file of code app/src/old.rs, removed, in this step",
            "file of code app/src/said.rs, changed, in this step",
            "file of code app/src/same.rs",
            "file of tests app/tests/new.rs, new, in step 2",
            "file of tests app/tests/old.rs, removed, in step 2",
            "file of tests app/tests/same.rs, changed, in step 2",
        ],
    );
    said(
        "file:app/src/both.rs",
        &["comes"],
        &["goes"],
        &[
            "function same",
            "function changes, its code changed, in this step",
            "function comment, only the comment above it changed, in this step",
            "function goes, removed, in this step",
            "function comes, new, in this step",
            "test test_changes, changed, in this step",
            "test test_comment, changed, in this step",
            "test test_goes, removed, in this step",
            "test test_comes, new, in this step",
        ],
    );
}

/// The World is made by hand: a workspace can take in a folder that was there, and a File that is
/// no longer text has no Functions that anybody can read.
#[test]
fn with_nothing_changed_in_it_only_a_group_is_new_or_removed() {
    let mut world = World::clone(&EDITED);
    let group = &mut world.groups[0];
    let file = group
        .files
        .iter_mut()
        .find(|it| it.path.as_str().ends_with("same.rs"));
    for thing in [&mut file.unwrap().functions[0].thing, &mut group.thing] {
        thing.presence = Presence::OnlyBase;
        thing.changed = Changed::Nothing;
        thing.steps.clear();
    }
    let base = Arc::new(world.clone());
    world.groups[0].thing.presence = Presence::OnlyHead;
    let head = Arc::new(world);
    let first = |world: &Arc<World>, thing| told_at(world, on(thing)).things[0].words.clone();
    let of_file = first(&base, "file:app/src/same.rs");
    assert_eq!(of_file, "function stays, not in this version");
    assert_eq!(
        first(&base, "system:"),
        "package app, removed, not in this version"
    );
    assert_eq!(first(&head, "system:"), "package app, new");
}

#[test]
fn it_says_each_step_that_you_are_not_in() {
    let mut world = World::clone(&EDITED);
    let steps = [1, 2, 3, 12].map(|step| StepNumber::new(step).unwrap());
    world.steps = steps.into();
    for (its, words) in [
        (&steps[..0], "package app, changed"),
        (&steps[1..2], "package app, changed, in step 2"),
        (&steps[1..3], "package app, changed, in steps 2 and 3"),
        (&steps[1..], "package app, changed, in steps 2, 3 and 12"),
        (&steps[..], "package app, changed, in this step"),
    ] {
        world.groups[0].thing.steps = its.into();
        let told = told_at(&Arc::new(world.clone()), on("system:"));
        assert_eq!(told.things[0].words, words);
    }
}

/// As its pin is grey: in the Step you are in and in no other.
#[test]
fn what_is_folded_says_so_in_its_own_step() {
    let folded = ["group:named:counterpoint", "group:root", "group:shared"];
    for (step, library, root) in [
        (1, "in this step, folded", "in step 3"),
        (3, "in steps 1 and 2", "in this step, folded"),
    ] {
        let mut zoom = zoom(&OF_565, on("system:"), Side::Head);
        zoom.go_to(StepNumber::new(step).unwrap());
        let told = told_without(zoom, PANE, folded.map(id).into());
        let words = words(&told);
        assert_eq!(
            words[4],
            format!("library Counterpoint, changed, {library}")
        );
        assert_eq!(
            words[12..],
            ["shared packages", &format!("root, changed, {root}")]
        );
    }
    let zoom = zoom(&EDITED, on("file:app/src/both.rs"), Side::Head);
    let gone = "function:app/src/both.rs//goes";
    let told = told_without(zoom, PANE, [id(gone)].into());
    let all = "function goes, removed, in this step, folded, not in this version";
    assert_eq!(words(&told)[2], all);
}

/// The one that is selected, if it stands on this floor, and else where you are.
#[test]
fn the_reader_is_on_the_selected_thing() {
    let calls = format!("file:{}", worlds::CALLS);
    let way = "You are in Polyphony › Counterpoint";
    let item = "file of code crates/counterpoint/src/calls.rs, its code changed, in this step";
    for (selected, on_it) in [
        (None, way),
        (Some(calls.as_str()), item),
        // The one you are in, one on the floor around it, and one inside another.
        (Some("group:named:counterpoint"), way),
        (Some("group:root"), way),
        (
            Some("function:crates/counterpoint/src/calls.rs//is_reserved"),
            way,
        ),
    ] {
        let mut zoom = zoom(&OF_565, on("group:named:counterpoint"), Side::Head);
        zoom.select(selected.map(id));
        let told = told_in(zoom, PANE);
        assert_eq!(told.on, on_it, "{selected:?}");
        let selected: Vec<_> = told.things.iter().filter(|it| it.is_selected).collect();
        assert_eq!(selected.len(), usize::from(on_it == item));
        assert!(selected.iter().all(|it| it.words == item));
    }
}

/// Around its solid, in the pane or not.
#[test]
fn each_thing_has_its_place() {
    for (world, thing, kind) in [
        (&*OF_565, "system:", "group:"),
        (&OF_565, "group:named:counterpoint", "file:"),
        (&EDITED, "file:app/src/both.rs", "function:"),
    ] {
        let camera = Camera {
            size: 1.3,
            ..on(thing)
        };
        let (all, screen) = solids(world, &camera, PANE);
        let told = told_at(world, camera);
        let mut places = 0;
        for item in &told.things {
            let is_at = |solid: &&Solid| {
                let low = solid.outline.iter().map(|corner| screen.at(*corner, 0.0));
                let corners: Vec<_> = low.chain(screen.top(solid)).collect();
                let around = Rect::from_points(&corners);
                around.min.distance(item.at.min) < 0.1 && around.max.distance(item.at.max) < 0.1
            };
            let solid = all.iter().filter(|it| it.id.to_string().starts_with(kind));
            let solid = solid.clone().find(is_at).expect("a solid is there");
            let id = solid.id.to_string();
            let name = id.rsplit(['/', ':']).next().unwrap().replace('-', " ");
            let name = name.to_lowercase();
            assert!(item.words.to_lowercase().contains(&name), "{id}: {item:?}");
            places += 1;
        }
        assert!(places >= 4);
    }
}

#[test]
fn odd_names_of_things_are_told_by_their_numbers() {
    let long = "x".repeat(100_000);
    let function = format!("a\u{202E}b{long}");
    let functions = [(function.as_str(), Edit::Changed)];
    let file = MadeFile::new(&format!("app/\u{200B}{long}.rs"), Edit::Changed, &functions);
    let package = format!("app\u{200B}{long}");
    let world = Arc::new(world_of(&[("app", &package, 900)], 10, &[file]));
    let group = &world.groups[0];
    let file = &group.files[0];
    let x = |count: usize| "x".repeat(count);
    for (on, words) in [
        (
            BlockId::system(),
            format!("package app[U+200B]{}…, changed", x(996)),
        ),
        (
            group.thing.id.clone(),
            format!("file of code app/[U+200B]{}…, its code changed", x(995)),
        ),
        (
            file.thing.id.clone(),
            format!("function a[U+202E]b{}…, its code changed", x(997)),
        ),
    ] {
        let mut zoom = Zoom::new(world.clone(), "Polyphony");
        zoom.look_from(Camera::in_front_of(on));
        let told = told_in(zoom, PANE);
        assert_eq!(told.things[0].words, format!("{words}, in this step"));
    }
}

#[test]
fn a_pane_without_room_tells_the_things_too() {
    let there = told_at(&EDITED, on("file:app/src/both.rs"));
    let zoom = zoom(&EDITED, on("file:app/src/both.rs"), Side::Head);
    let told = told_in(zoom, vec2(300.0, 30.0));
    assert_eq!((words(&told), told.words()), (words(&there), there.words()));
    assert_eq!(told.things.len(), 4);
}

/// The parts of the table, and an item with all of them.
#[test]
fn the_design_page_has_the_words_of_things() {
    for words in [
        "application Overture",
        "library Counterpoint",
        "package app",
        "shared packages",
        "root",
        "file of code crates/counterpoint/src/calls.rs",
        "file of tests crates/counterpoint/tests/calls_behaviour.rs",
        "document GLOSSARY.md",
        "function claims_for_routed",
        "test call_rules_apply",
        "new",
        "removed",
        "its code changed",
        "only the comment above it changed",
        "changed",
        "in this step",
        "in step 2",
        "in steps 2 and 3",
        "in steps 1, 2 and 3",
        "folded",
        "not in this version",
    ] {
        assert!(PAGE.contains(&format!("`{words}`")), "the page has {words}");
    }
}
