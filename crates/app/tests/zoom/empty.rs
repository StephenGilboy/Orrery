//! The line on a floor with nothing on it: what it says, where it stands and when it is there.

use core_rules::world::{Changed, Group, LeftOut};
use egui::FontFamily;
use egui::epaint::TextShape;

use super::*;

const GLOSSARY: &str = "file:GLOSSARY.md";
const NO_FUNCTIONS: &str = "No functions drawn here";

/// A line of our own words on screen.
#[derive(Debug, Clone)]
struct Line {
    text: String,
    /// Around each of its rows.
    rows: Vec<Rect>,
    size: f32,
    /// How much of its colour is there.
    there: f32,
}

impl Line {
    fn at(&self) -> Rect {
        self.rows.iter().fold(Rect::NOTHING, |all, row| all | *row)
    }
}

/// Names are in the letters of code, and numbers in bold ones.
fn lines(shapes: &[Shape]) -> Vec<Line> {
    let line = |shape: &Shape| {
        let Shape::Text(TextShape { pos, galley, .. }) = shape else {
            return None;
        };
        let format = &galley.job.sections[0].format;
        let rows = galley.rows.iter();
        (format.font_id.family == FontFamily::Proportional).then(|| {
            let full = look::ON_MAP;
            let there = f32::from(format.color.a()) / 255.0;
            assert_eq!(format.color, full.gamma_multiply(there));
            Line {
                text: galley.text().to_owned(),
                rows: rows
                    .map(|row| row.rect().translate(pos.to_vec2()))
                    .collect(),
                size: format.font_id.size,
                there,
            }
        })
    };
    shapes.iter().filter_map(line).collect()
}

fn lines_at(world: &Arc<World>, camera: Camera, pane: Vec2) -> Vec<Line> {
    lines(&shapes(&mut zoom(world, camera, Side::Head), pane))
}

/// The one line in front of this thing.
fn said(world: &Arc<World>, thing: &str) -> String {
    let lines = lines_at(world, on(thing), PANE);
    assert_eq!(lines.len(), 1, "{thing}: {lines:?}");
    lines[0].text.clone()
}

/// A System with nothing in it.
pub fn nothing() -> Arc<World> {
    Arc::new(World {
        changed: Changed::Nothing,
        steps: vec![],
        groups: vec![],
    })
}

/// A group in which no File is drawn, and so many are left out.
pub fn without_files(tests: usize, without_functions: usize) -> Arc<World> {
    let other = MadeFile::new("README.md", Edit::Changed, &[]);
    let mut world = world_of(&[("app", "app", 900)], 10, &[other]);
    let group: &mut Group = &mut world.groups[0];
    assert_eq!((group.kind, group.files.len()), (GroupKind::Alone, 0));
    group.left_out = LeftOut {
        tests,
        without_functions,
    };
    Arc::new(world)
}

/// A changed File of tests of which so many didn't change, and no other is there.
pub fn with_same_tests(count: usize) -> Arc<World> {
    let names: Vec<_> = (0..count).map(|at| format!("test_{at}")).collect();
    let functions: Vec<_> = names.iter().map(|it| (it.as_str(), Edit::Same)).collect();
    let file = MadeFile::new("app/tests/all.rs", Edit::Changed, &functions);
    Arc::new(world_of(&[("app", "app", 900)], 10, &[file]))
}

#[test]
fn a_system_without_groups_has_nothing_to_show() {
    assert_eq!(said(&nothing(), "system:"), "Nothing to show");
}

#[test]
fn an_empty_group_says_how_many_files_are_left_out() {
    for (tests, others, words) in [
        (0, 0, "No files drawn here"),
        (1, 0, "No files drawn here: 1 file of tests didn't change"),
        (
            12,
            0,
            "No files drawn here: 12 files of tests didn't change",
        ),
        (0, 1, "No files drawn here: 1 file didn't change"),
        (0, 3, "No files drawn here: 3 files didn't change"),
        (
            1,
            1,
            "No files drawn here: 1 file of tests and 1 other file didn't change",
        ),
        (
            12,
            3,
            "No files drawn here: 12 files of tests and 3 other files didn't change",
        ),
    ] {
        let world = without_files(tests, others);
        assert_eq!(said(&world, "group:alone:app"), words);
    }
}

#[test]
fn an_empty_file_says_how_many_tests_are_left_out() {
    let its = "file:app/tests/all.rs";
    for (count, words) in [
        (0, NO_FUNCTIONS),
        (1, "No functions drawn here: 1 test didn't change"),
        (12, "No functions drawn here: 12 tests didn't change"),
    ] {
        assert_eq!(said(&with_same_tests(count), its), words);
    }
    assert_eq!(said(&OF_565, GLOSSARY), NO_FUNCTIONS);
    // It is there, and dashed, but that Commit has nothing in it either.
    assert_eq!(said(&EDITED, "file:app/README.md"), NO_FUNCTIONS);
}

#[test]
fn a_function_has_nothing_here_yet() {
    let function = "function:app/src/both.rs//changes";
    assert_eq!(said(&EDITED, function), "Nothing here yet");
}

/// Also where that is only dashed outlines, or what is left out besides.
#[test]
fn a_floor_with_something_on_it_has_no_line() {
    for (world, thing) in [
        (&*OF_565, "system:"),
        (&OF_565, "group:named:counterpoint"),
        (&OF_565, &format!("file:{}", worlds::CALLS)),
        (&EDITED, "file:app/src/old.rs"),
    ] {
        let lines = lines_at(world, on(thing), PANE);
        assert!(lines.is_empty(), "{thing}: {lines:?}");
    }
}

/// The floor of a thing on screen.
fn floor(world: &World, camera: &Camera, thing: &str, pane: Vec2) -> [Pos2; 4] {
    let (all, screen) = solids(world, camera, pane);
    let its = all.iter().find(|it| it.id == id(thing)).unwrap();
    let outline = its.with_all_corners().outline;
    [0, 1, 2, 3].map(|at| screen.at(outline[at], 0.0))
}

/// How far inside of an outline a point is, at least.
fn inside(outline: &[Pos2; 4], point: Pos2) -> f32 {
    let sides = (0..4).map(|at| (outline[at], outline[(at + 1) % 4]));
    let far = sides.map(|(from, to)| (to - from).normalized().rot90().dot(point - from));
    far.map(|it| it.abs() * it.signum() * -1.0)
        .fold(f32::INFINITY, f32::min)
}

/// In front of the whole floor its middle is that of the floor.
#[test]
fn it_stands_in_the_middle_of_its_floor() {
    let camera = on(GLOSSARY);
    let line = lines_at(&OF_565, camera.clone(), PANE).remove(0);
    let floor = floor(&OF_565, &camera, GLOSSARY, PANE);
    let middle = floor[0].lerp(floor[2], 0.5);
    assert!(
        line.at().center().distance(middle) < 1.0,
        "{line:?} {middle}"
    );
    assert_eq!((line.rows.len(), line.size, line.there), (1, 13.0, 1.0));
}

/// Dragged and zoomed to all sides, the line is on what is in view of its floor, in the middle of
/// the rectangle around that. It is there wherever the whole pane is floor, or the whole floor is
/// in the pane.
#[test]
fn it_goes_with_the_part_of_the_floor_that_is_in_view() {
    let pane = Rect::from_min_size(Pos2::ZERO, PANE);
    let document = "function:app/src/both.rs//changes";
    let (mut there, mut whole, mut gone) = (0, 0, 0);
    for size in [0.6, 1.0, 1.7, 4.0] {
        for x in [-10.0, 0.0, 20.0, 50.0, 80.0, 100.0, 110.0] {
            for y in [-10.0, 0.0, 30.0, 60.0, 70.0] {
                let on = id(document);
                let camera = Camera { on, x, y, size };
                let shapes = shapes(&mut zoom(&EDITED, camera.clone(), Side::Head), PANE);
                let floor = floor(&EDITED, &camera, document, PANE);
                let lines = lines(&shapes);
                let lines: Vec<_> = lines
                    .iter()
                    .filter(|line| inside(&floor, line.at().center()) > 0.0)
                    .collect();
                let corners = |rect: Rect| {
                    [
                        rect.left_top(),
                        rect.right_top(),
                        rect.right_bottom(),
                        rect.left_bottom(),
                    ]
                };
                let must = floor.iter().all(|at| pane.contains(*at))
                    || corners(pane).iter().all(|at| inside(&floor, *at) > 0.0);
                whole += usize::from(must);
                let [line] = lines[..] else {
                    assert!(lines.is_empty() && !must, "{lines:?} at {camera:?}");
                    gone += 1;
                    continue;
                };
                there += 1;
                let at = line.at();
                assert!(pane.contains_rect(at), "{line:?} at {camera:?}");
                for corner in corners(at) {
                    assert!(inside(&floor, corner) > -0.5, "{line:?} at {camera:?}");
                }
                let middle = around_what_is_in(&floor, pane).center();
                assert!(at.center().distance(middle) < 1.0, "{line:?} {middle}");
                for pin in pins::pins(&shapes) {
                    let shared = (pin.head | Rect::from_pos(pin.foot)).intersect(at);
                    assert!(shared.width() < 0.5 || shared.height() < 0.5, "{pin:?}");
                }
            }
        }
    }
    assert!(
        there > 120 && whole > 20 && gone > 5,
        "{there} {whole} {gone}"
    );
}

/// The rectangle around the part of a floor that is in the pane, from many points of both.
fn around_what_is_in(floor: &[Pos2; 4], pane: Rect) -> Rect {
    let parts = || (0..=1000).map(|at| at as f32 / 1000.0);
    let mut found = Rect::NOTHING;
    let edges = |corners: [Pos2; 4]| {
        (0..4).flat_map(move |at| {
            parts().map(move |part| corners[at].lerp(corners[(at + 1) % 4], part))
        })
    };
    for at in edges(*floor).filter(|at| pane.contains(*at)) {
        found.extend_with(at);
    }
    let pane = [
        pane.left_top(),
        pane.right_top(),
        pane.right_bottom(),
        pane.left_bottom(),
    ];
    for at in edges(pane).filter(|at| inside(floor, *at) >= 0.0) {
        found.extend_with(at);
    }
    found
}

/// More rows first, then smaller letters, and then none. It never loses its end.
#[test]
fn it_has_the_room_that_its_floor_gives() {
    let world = without_files(12, 3);
    let of = |width: f32| {
        let lines = lines_at(&world, on("group:alone:app"), vec2(width, 600.0));
        let line = lines.first()?;
        assert!(line.text.ends_with("didn't change"));
        // The floor is as wide as this, and 0.2 of its depth more with its slant.
        let floor = f64::from(width) * 0.94;
        for row in &line.rows {
            assert!(f64::from(row.width()) <= 0.9 * floor, "{line:?}");
        }
        Some((line.rows.len(), line.size))
    };
    let found = [560.0, 400.0, 230.0, 100.0].map(of);
    assert_eq!(found[0], Some((1, 13.0)));
    assert_eq!(found[1], Some((2, 13.0)));
    let (rows, size) = found[2].unwrap();
    assert!(rows == 3 && (10.0..13.0).contains(&size), "{found:?}");
    assert_eq!(found[3], None);
}

/// It comes with the names inside: from a size of 0.54 on, and all of it at 0.74.
#[test]
fn it_comes_while_the_thing_opens() {
    let at = |size: f64| {
        let camera = Camera {
            size,
            ..on(GLOSSARY)
        };
        let lines = lines_at(&OF_565, camera, PANE);
        lines.first().map_or(0.0, |line| line.there)
    };
    // How open it is: 0.5, then 0.71825 at 0.6, twice that less 1 being there.
    for (size, there) in [
        (0.5, 0.0),
        (0.54, 0.0),
        (0.6, 0.43650),
        (0.74, 1.0),
        (1.0, 1.0),
    ] {
        assert!((at(size) - there).abs() < 0.01, "{size}: {}", at(size));
    }
}

/// The full name of what you selected comes first, and then there is no room for the line here.
#[test]
fn the_selected_name_comes_before_it() {
    let path = format!("app/{}.md", "long-name-".repeat(20));
    let file = MadeFile::new(&path, Edit::Changed, &[]);
    let world = Arc::new(world_of(&[("app", "app", 900)], 10, &[file]));
    let its = format!("file:{path}");
    let low = vec2(300.0, 100.0);
    let camera = Camera {
        size: 4.0,
        ..on(&its)
    };
    let mut zoom = zoom(&world, camera, Side::Head);
    assert_eq!(lines(&shapes(&mut zoom, low)).len(), 1);
    zoom.select(Some(id(&its)));
    assert!(lines(&shapes(&mut zoom, low)).is_empty());
}

#[test]
fn a_document_says_that_no_function_is_drawn() {
    assert_matches_stored(zoom(&OF_565, on(GLOSSARY), Side::Head), "document");
}

#[test]
fn a_system_without_groups_is_a_floor_with_a_line() {
    let camera = Camera::in_front_of(BlockId::system());
    assert_matches_stored(zoom(&nothing(), camera, Side::Head), "nothing");
}
