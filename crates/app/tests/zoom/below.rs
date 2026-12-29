//! What stands below the map: the words for one thing, the way to its Step and the keys (D-158).

use egui::accesskit::Role;
use egui_kittest::kittest::NodeT;
use service::api::StepNumber;

use super::empty::{with_same_tests, without_files};
use super::told::PAGE;
use super::*;

/// How large the window has it.
pub const SIZE: Vec2 = Vec2::new(580.0, 97.0);
const KEYS: &str = "Click or Return in   Esc out   Arrows select   Space fold   + − zoom   0 all   B before and after";

/// What is drawn and told there.
pub struct Below {
    pub words: String,
    pub button: Option<String>,
    /// Each text with its place, the size of its letters and whether it is cut at its end.
    texts: Vec<(String, Rect, f32, bool)>,
}

impl Below {
    /// Whether one of its texts has these words.
    pub fn says(&self, words: &str) -> bool {
        self.texts.iter().any(|(text, ..)| text.contains(words))
    }
}

pub fn below(zoom: &mut Zoom, size: Vec2) -> Below {
    drawn(zoom, size, &BTreeSet::new())
}

/// The same with these folded.
pub fn with(zoom: &mut Zoom, folded: &BTreeSet<BlockId>) -> Below {
    drawn(zoom, SIZE, folded)
}

fn drawn(zoom: &mut Zoom, size: Vec2, folded: &BTreeSet<BlockId>) -> Below {
    let mut harness = Harness::builder()
        .with_size(size)
        .with_context_setup(|context| context.set_fonts(look::fonts()))
        .build_ui(|ui| {
            let all = ui.ctx().content_rect();
            ui.scope_builder(egui::UiBuilder::new().max_rect(all), |ui| {
                assert_eq!(zoom.show_below(ui, folded), None);
            });
        });
    harness.run();
    let told = |role: Role| {
        let mut nodes = harness.root().children_recursive();
        let found = nodes.find(|node| node.accesskit_node().role() == role);
        found.and_then(|node| node.value().or_else(|| node.accesskit_node().label()))
    };
    let shapes = harness.output().shapes.iter();
    let texts = shapes.filter_map(|clipped| match &clipped.shape {
        Shape::Text(text) => {
            let galley = &text.galley;
            let at = galley.rect.translate(text.pos.to_vec2());
            let size = galley.job.sections[0].format.font_id.size;
            Some((galley.text().to_owned(), at, size, galley.elided))
        }
        _ => None,
    });
    let texts = texts.collect();
    Below {
        words: told(Role::Label).unwrap(),
        button: told(Role::Button),
        texts,
    }
}

/// Every thing of the World with what is around it, and the numbers of its Steps.
fn things(world: &World) -> Vec<(BlockId, BlockId, Vec<StepNumber>, bool)> {
    let mut all = vec![];
    for group in &world.groups {
        let of = &group.thing;
        all.push((of.id.clone(), BlockId::system(), of.steps.clone(), true));
        for file in &group.files {
            let its = &file.thing;
            all.push((its.id.clone(), of.id.clone(), its.steps.clone(), false));
            all.extend(file.functions.iter().map(|function| {
                let thing = &function.thing;
                (thing.id.clone(), its.id.clone(), thing.steps.clone(), false)
            }));
        }
    }
    all
}

/// What the line adds to that, if some of the thing isn't drawn, worked out from the World.
fn not_drawn(world: &World, thing: &BlockId) -> String {
    let files = |count: usize| if count == 1 { "file" } else { "files" };
    for group in &world.groups {
        let (tests, others) = (group.left_out.tests, group.left_out.without_functions);
        if group.thing.id == *thing {
            assert!(tests == 0 && others < 2, "no made-up World here has more");
            return if others == 1 {
                format!(", 1 {} didn't change and isn't drawn", files(1))
            } else {
                String::new()
            };
        }
    }
    let mut all = world.groups.iter().flat_map(|group| &group.files);
    let count = all.find(|file| file.thing.id == *thing);
    match count.map_or(0, |file| file.tests_left_out) {
        0 => String::new(),
        1 => ", 1 test didn't change and isn't drawn".to_owned(),
        count => format!(", {count} tests didn't change and aren't drawn"),
    }
}

/// The same words as a reader hears of the thing, whether it is selected or you are in it. The
/// button is there for a File or a Function of another Step, and for nothing else.
#[test]
fn it_says_what_a_reader_hears_and_leads_to_another_step() {
    for side in [Side::Base, Side::Head] {
        for step in &EDITED.steps {
            for (thing, around, steps, is_group) in things(&EDITED) {
                let on = |place: &BlockId, selected: Option<&BlockId>| {
                    let mut zoom = Zoom::new(EDITED.clone(), "Polyphony");
                    zoom.look_from(Camera::in_front_of(place.clone()));
                    zoom.show_side(side);
                    zoom.go_to(*step);
                    zoom.select(selected.cloned());
                    zoom
                };
                let mut heard = super::told::selected_in(on(&around, Some(&thing)));
                heard.push_str(&not_drawn(&EDITED, &thing));
                let is_elsewhere = !is_group && !steps.is_empty() && !steps.contains(step);
                let button = is_elsewhere.then(|| format!("Go to step {}", steps[0]));
                for mut zoom in [on(&around, Some(&thing)), on(&thing, None)] {
                    let below = below(&mut zoom, SIZE);
                    assert_eq!(below.words, heard);
                    assert_eq!(below.button, button, "{thing} in {step}");
                }
            }
        }
    }
}

#[test]
fn of_the_system_it_says_that_it_is_all_of_it() {
    for world in [&*OF_565, &empty::nothing()] {
        let mut zoom = zoom(world, on("system:"), Side::Head);
        let below = below(&mut zoom, SIZE);
        assert_eq!(below.words, "Polyphony, the whole system");
        assert_eq!(below.button, None);
    }
    for words in [
        "polyphony, the whole system",
        "12 files of tests and 3 other files didn't change and aren't drawn",
        "1 test didn't change and isn't drawn",
        "Go to step 2",
        KEYS,
    ] {
        assert!(PAGE.contains(&format!("`{words}`")), "the page has {words}");
    }
}

#[test]
fn it_says_what_is_not_drawn_in_a_group_or_a_file() {
    let of_group = |tests, others| (without_files(tests, others), "group:alone:app");
    let of_file = |count| (with_same_tests(count), "file:app/tests/all.rs");
    for ((world, thing), words) in [
        (of_group(0, 0), ""),
        (
            of_group(1, 0),
            ", 1 file of tests didn't change and isn't drawn",
        ),
        (
            of_group(2, 0),
            ", 2 files of tests didn't change and aren't drawn",
        ),
        (of_group(0, 1), ", 1 file didn't change and isn't drawn"),
        (of_group(0, 3), ", 3 files didn't change and aren't drawn"),
        (
            of_group(1, 1),
            ", 1 file of tests and 1 other file didn't change and aren't drawn",
        ),
        (
            of_group(12, 3),
            ", 12 files of tests and 3 other files didn't change and aren't drawn",
        ),
        (of_file(0), ""),
        (of_file(1), ", 1 test didn't change and isn't drawn"),
        (of_file(2), ", 2 tests didn't change and aren't drawn"),
    ] {
        let mut its = zoom(&world, on(thing), Side::Head);
        let heard = below(&mut its, SIZE).words;
        let (before, after) = heard.split_at(heard.len() - words.len());
        assert_eq!(after, words);
        assert!(!before.contains("drawn"), "{heard}");
    }
}

/// In the letters of 12, 10 or 8 points that have room, and else in the last without the start of
/// its name.
#[test]
fn the_words_are_as_large_as_there_is_room_and_end_with_what_happened() {
    let paths = [0, 3, 20, 40, 140].map(|count| format!("app/{}end.rs", "folder/".repeat(count)));
    let files = paths
        .each_ref()
        .map(|path| MadeFile::new(path, Edit::Changed, &[]));
    let document = MadeFile::new("README.md", Edit::Changed, &[]);
    let world = [&files[..], &[document]].concat();
    let world = Arc::new(world_of(&[("app", "app", 900)], 10, &world));
    let [whole, cut] = [|size| (size, false), |size| (size, true)];
    for (width, expected) in [
        (
            580.0,
            [whole(12.0), whole(12.0), whole(10.0), whole(8.0), cut(8.0)],
        ),
        (
            300.0,
            [whole(12.0), whole(10.0), cut(8.0), cut(8.0), cut(8.0)],
        ),
        (200.0, [whole(10.0), cut(8.0), cut(8.0), cut(8.0), cut(8.0)]),
    ] {
        for (path, expected) in paths.iter().zip(expected) {
            let mut zoom = Zoom::new(world.clone(), "Polyphony");
            zoom.look_from(on(&format!("file:{path}")));
            // The Step of the document, so that there is a button.
            zoom.go_to(StepNumber::new(2).unwrap());
            let below = below(&mut zoom, vec2(width, SIZE.y));
            let words = format!("file of code {path}, its code changed, in step 1");
            assert_eq!(below.words, words);

            let mut texts = below.texts.iter();
            let thing = texts.find(|text| text.0.starts_with("file of code "));
            let (drawn, _, size, _) = thing.unwrap();
            let is_cut = *drawn != words;
            assert_eq!((*size, is_cut), expected, "{} in {width}", path.len());
            if is_cut {
                let (_, end) = drawn.split_once("file of code …").unwrap();
                assert!(words.ends_with(end) && end.len() > 45, "{end}");
            }
            let place = Rect::from_min_size(Pos2::ZERO, vec2(width, SIZE.y));
            let places: Vec<_> = below.texts.iter().map(|text| text.1).collect();
            assert_eq!(places.len(), 3);
            for (at, one) in places.iter().enumerate() {
                assert!(
                    place
                        .shrink2(vec2(16.0, 6.0))
                        .expand(0.5)
                        .contains_rect(*one)
                );
                assert!(!places[at + 1..].iter().any(|other| other.intersects(*one)));
            }
            // The keys are whole on two rows, unless those are too narrow. No name has lost its end.
            let cut = below.texts.iter().filter(|text| text.3);
            let cut: Vec<_> = cut.map(|text| text.0.as_str()).collect();
            let expected = if width < 300.0 { vec![KEYS] } else { vec![] };
            assert_eq!(cut, expected, "in {width}");
        }
    }
}

/// The name loses no more than it has to.
#[test]
fn the_start_that_is_left_out_is_as_short_as_it_can_be() {
    let path = format!("app/{}end.rs", "folder/".repeat(20));
    let files = [MadeFile::new(&path, Edit::Changed, &[])];
    let world = Arc::new(world_of(&[("app", "app", 900)], 10, &files));
    let mut zoom = Zoom::new(world, "Polyphony");
    zoom.look_from(on(&format!("file:{path}")));
    let below = below(&mut zoom, vec2(200.0, SIZE.y));
    // Looked at: these five rows are full, and there is no room for a sixth.
    let end = format!(
        "…older/{}end.rs, its code changed, in this step",
        "folder/".repeat(13)
    );
    let expected = format!("file of code {end}");
    assert!(below.texts.iter().any(|text| text.0 == expected));
}

/// Marks that turn text around and names without end, as in D-149.
#[test]
fn odd_names_are_written_with_numbers_and_an_end() {
    let long = "x".repeat(100_000);
    let path = format!("app/\u{202E}{long}.rs");
    let files = [MadeFile::new(&path, Edit::Changed, &[])];
    let world = Arc::new(world_of(&[("app", "app", 900)], 10, &files));
    let mut zoom = Zoom::new(world, &format!("a\nb{long}"));
    let system = below(&mut zoom, SIZE);
    let expected = format!("a[U+000A]b{}…, the whole system", "x".repeat(997));
    assert_eq!(system.words, expected);
    zoom.look_from(on(&format!("file:{path}")));
    let file = below(&mut zoom, SIZE).words;
    assert!(file.starts_with("file of code app/[U+202E]xxx"), "{file}");
    assert!(file.ends_with("xxx…, its code changed, in this step"));
    assert!(file.len() < 1_100, "{}", file.len());
}

#[test]
fn a_place_of_any_size_is_drawn_in() {
    for size in [
        [1.0, 1.0],
        [40.0, 97.0],
        [580.0, 20.0],
        [100.0, 40.0],
        [30.0, 300.0],
    ] {
        for thing in ["system:", "file:GLOSSARY.md"] {
            let mut zoom = zoom(&OF_565, on(thing), Side::Head);
            let mut harness = Harness::builder()
                .with_size(size)
                .with_context_setup(|context| context.set_fonts(look::fonts()))
                .build_ui(|ui| drop(zoom.show_below(ui, &BTreeSet::new())));
            harness.run();
        }
    }
}
