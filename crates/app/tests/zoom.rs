//! The new map, drawn with no display.
#![cfg(test)]

#[path = "../../core/tests/insides/after_565.rs"]
mod after_565;
#[path = "zoom/asking.rs"]
mod asking;
#[path = "zoom/below.rs"]
mod below;
#[path = "zoom/by_hand.rs"]
mod by_hand;
#[path = "zoom/calls.rs"]
mod calls;
#[path = "zoom/came_from.rs"]
mod came_from;
#[path = "zoom/empty.rs"]
mod empty;
#[path = "zoom/followed.rs"]
mod followed;
#[path = "zoom/hand.rs"]
mod hand;
#[path = "zoom/in_and_out.rs"]
mod in_and_out;
#[path = "zoom/inside.rs"]
mod inside;
#[path = "../../core/tests/insides/mod.rs"]
mod insides;
#[path = "zoom/key.rs"]
mod key;
#[path = "zoom/moved.rs"]
mod moved;
#[path = "zoom/named_parts.rs"]
mod named_parts;
#[path = "zoom/names.rs"]
mod names;
#[path = "zoom/only.rs"]
mod only;
#[path = "zoom/pins.rs"]
mod pins;
#[path = "zoom/selecting.rs"]
mod selecting;
#[path = "zoom/steps.rs"]
mod steps;
#[path = "zoom/told.rs"]
mod told;
#[path = "zoom/told_parts.rs"]
mod told_parts;
#[path = "../../core/tests/insides/tree.rs"]
mod tree;
#[path = "zoom/uses.rs"]
mod uses;
#[path = "zoom/way.rs"]
mod way;
#[path = "zoom/ways.rs"]
mod ways;
mod worlds;

use std::collections::{BTreeMap, BTreeSet};
use std::path::Path;
use std::sync::{Arc, LazyLock};

use app::look;
use app::zoom::{Camera, Pressed, ReadInside, Zoom};
use by_hand::{Solid, solids};
use core_rules::model::GroupKind;
use core_rules::world::World;
use egui::epaint::{ColorMode, PathShape};
use egui::{Color32, Context, Mesh, Pos2, RawInput, Rect, Shape, Vec2, pos2, vec2};
use egui_kittest::Harness;
use egui_kittest::wgpu::{WgpuTestRenderer, create_render_state, default_wgpu_setup};
use proptest::prelude::*;
use proptest::test_runner::TestCaseError;
use service::api::inside::OpenedFunction;
use service::api::queries::Side;
use service::world::BlockId;
use worlds::{Edit, MadeFile, world_of};

/// The pane of the acceptance.
const PANE: Vec2 = Vec2::new(580.0, 600.0);

static OF_565: LazyLock<Arc<World>> = LazyLock::new(|| Arc::new(worlds::pull_request_565()));

/// A small one, in which each thing that can be in one Commit alone is.
static EDITED: LazyLock<Arc<World>> = LazyLock::new(|| {
    let functions = [
        ("stays", Edit::Same),
        ("changes", Edit::Changed),
        ("comes", Edit::Added),
        ("goes", Edit::Removed),
    ];
    let files = [
        MadeFile::new("app/src/both.rs", Edit::Changed, &functions),
        MadeFile::new(
            "app/src/new.rs",
            Edit::Added,
            &[("one", Edit::Added), ("two", Edit::Added)],
        ),
        MadeFile::new("app/src/old.rs", Edit::Removed, &[("one", Edit::Removed)]),
        MadeFile::new("app/src/same.rs", Edit::Same, &functions[..1]),
        MadeFile::new("app/README.md", Edit::Removed, &[]),
    ];
    Arc::new(world_of(&[("app", "app", 900)], 10, &files))
});

fn id(text: &str) -> BlockId {
    BlockId::parse(text).unwrap()
}

fn on(text: &str) -> Camera {
    Camera::in_front_of(id(text))
}

fn zoom(world: &Arc<World>, camera: Camera, side: Side) -> Zoom {
    let ids: Vec<_> = solids(world, &camera, PANE)
        .0
        .into_iter()
        .map(|it| it.id)
        .collect();
    assert!(
        camera.on == BlockId::system() || ids.contains(&camera.on),
        "{:?}",
        ids
    );
    let mut zoom = Zoom::new(world.clone(), "Polyphony");
    zoom.look_from(camera);
    zoom.show_side(side);
    zoom
}

/// What egui is given to draw, without what is behind it all.
fn shapes(zoom: &mut Zoom, pane: Vec2) -> Vec<Shape> {
    shapes_without(zoom, pane, &BTreeSet::new())
}

/// The same with the changes in these things left out.
fn shapes_without(zoom: &mut Zoom, pane: Vec2, left_out: &BTreeSet<BlockId>) -> Vec<Shape> {
    let input = RawInput {
        screen_rect: Some(Rect::from_min_size(Pos2::ZERO, pane)),
        ..RawInput::default()
    };
    let context = Context::default();
    context.set_fonts(look::fonts());
    let mut output = context.run_ui(input, |ui| drop(zoom.show(ui, left_out)));
    let shapes = std::mem::take(&mut output.shapes);
    output.drop_without_applying_deltas();
    shapes.into_iter().skip(1).map(|it| it.shape).collect()
}

fn meshes(shapes: &[Shape]) -> impl DoubleEndedIterator<Item = &Mesh> {
    shapes.iter().filter_map(|shape| match shape {
        Shape::Mesh(mesh) => Some(&**mesh),
        _ => None,
    })
}

/// Whether the mesh has a corner at each of these places.
fn has_corners(mesh: &Mesh, corners: &[Pos2]) -> bool {
    let near = |corner: &Pos2| {
        mesh.vertices
            .iter()
            .any(|it| it.pos.distance(*corner) < 0.1)
    };
    corners.iter().all(near)
}

fn covers(mesh: &Mesh, point: Pos2) -> bool {
    mesh.indices.chunks(3).any(|triangle| {
        let [a, b, c] = [0, 1, 2].map(|i| mesh.vertices[triangle[i] as usize].pos);
        let turn = |a: Pos2, b: Pos2| (b - a).rot90().dot(point - a);
        let turns = [turn(a, b), turn(b, c), turn(c, a)];
        turns.iter().all(|turn| *turn >= 0.0) || turns.iter().all(|turn| *turn <= 0.0)
    })
}

fn assert_matches_stored(mut zoom: Zoom, name: &str) {
    assert_draws(move |ui| drop(zoom.show(ui, &BTreeSet::new())), name);
}

/// What the window's other thread makes of this answer.
fn read(function: &BlockId, opened: &OpenedFunction) -> ReadInside {
    ReadInside::of(function.clone(), Arc::new(opened.clone()))
}

/// Compares every pixel with the stored image, those that smooth an edge too (FU-0020). What was
/// drawn is left in the folder for that. Another driver than the gate's smooths edges its own way,
/// so there nothing is compared.
fn assert_draws(mut show: impl FnMut(&mut egui::Ui), name: &str) {
    let state = create_render_state(
        default_wgpu_setup(),
        egui_wgpu::RendererOptions::PREDICTABLE,
    );
    let is_the_gates = state.adapter.get_info().name.starts_with("llvmpipe");
    let mut harness = Harness::builder()
        .with_size(PANE)
        .with_pixels_per_point(1.0)
        .renderer(WgpuTestRenderer::from_render_state(state))
        .with_context_setup(|context| context.set_fonts(look::fonts()))
        .build_ui(move |ui| {
            // Without the margin that the harness puts around what it is given.
            let all = ui.ctx().content_rect();
            ui.scope_builder(egui::UiBuilder::new().max_rect(all), |ui| {
                ui.set_clip_rect(all);
                show(ui);
            });
        });
    let drawn = harness.render().unwrap();
    let left = Path::new(env!("CARGO_TARGET_TMPDIR")).join(format!("zoom-{name}.png"));
    drawn.save(&left).unwrap();
    if !is_the_gates {
        let in_gate = std::env::var_os("ORRERY_IN_GATE").is_some();
        assert!(
            !in_gate,
            "the gate has another driver, so {name} can't be compared"
        );
        println!("{name}: not compared, since this is not the gate's driver");
        return;
    }
    let stored = Path::new("tests/snapshots/zoom").join(format!("{name}.png"));
    let stored = image::open(stored)
        .expect("there is a stored image")
        .to_rgba8();
    assert_eq!(drawn.dimensions(), stored.dimensions(), "{name}");
    let off = drawn.pixels().zip(stored.pixels()).filter(|(a, b)| a != b);
    let off = off.count();
    assert_eq!(
        off,
        0,
        "{name}: so many pixels differ. Drawn: {}",
        left.display()
    );
}

#[test]
fn the_system_is_cubes() {
    let camera = Camera::in_front_of(BlockId::system());
    assert_matches_stored(zoom(&OF_565, camera, Side::Head), "system");
}

#[test]
fn an_application_is_its_packages_with_their_files() {
    let camera = on("group:named:counterpoint");
    assert_matches_stored(zoom(&OF_565, camera, Side::Head), "application");
}

#[test]
fn a_file_is_its_functions() {
    let camera = on(&format!("file:{}", worlds::CALLS));
    assert_matches_stored(zoom(&OF_565, camera, Side::Head), "file");
}

/// The solid fades while the floor and what stands on it come.
#[test]
fn a_thing_opens_bit_by_bit() {
    let camera = Camera {
        size: 0.54,
        ..on("group:named:counterpoint")
    };
    assert_matches_stored(zoom(&OF_565, camera, Side::Head), "opening");
}

/// At a size of 0.44 it is open to 0.15625: 0.469 of its floor is there, and nothing on it yet.
#[test]
fn a_floor_comes_before_what_stands_on_it() {
    let its = id("group:named:counterpoint");
    let camera = Camera {
        size: 0.44,
        ..Camera::in_front_of(its.clone())
    };
    let shapes = shapes(&mut zoom(&OF_565, camera.clone(), Side::Head), PANE);
    let (all, screen) = solids(&OF_565, &camera, PANE);
    let of_it = all.iter().find(|it| it.id == its).unwrap();
    let floor: Vec<_> = of_it.outline.iter().map(|at| screen.at(*at, 0.0)).collect();
    let mut fills = shapes.iter().filter_map(|shape| match shape {
        Shape::Path(path) if path.fill != Color32::TRANSPARENT => Some(path),
        _ => None,
    });
    let near = |path: &&PathShape| (0..4).all(|i| path.points[i].distance(floor[i]) < 0.1);
    let fill = fills.find(near).unwrap().fill;
    assert_eq!(
        fill,
        Color32::from_rgb(0x18, 0x2C, 0x4C).gamma_multiply(0.46875)
    );
    // The cubes in the pane, and no sheet.
    assert!(meshes(&shapes).all(|mesh| mesh.calc_bounds().width() > 100.0));
}

/// Of a sheet the corner is cut, and of its floor it isn't. A Function can stand there.
#[test]
fn a_file_is_there_as_long_as_you_are_in_it() {
    let files = OF_565.groups.iter().flat_map(|group| &group.files);
    let large = files.max_by_key(|file| file.functions.len()).unwrap();
    let floor = Color32::from_rgb(0x12, 0x38, 0x3C);
    for function in &large.functions {
        for size in [1.5, 3.0, 10.0] {
            let camera = Camera {
                size,
                ..Camera::in_front_of(function.thing.id.clone())
            };
            let shapes = shapes(&mut zoom(&OF_565, camera, Side::Head), PANE);
            let is_floor = |shape: &Shape| matches!(shape, Shape::Path(path) if path.fill == floor);
            assert!(shapes.iter().any(is_floor), "{} {size}", function.name);
        }
    }
}

/// What the other Commit alone has is a dashed outline: four Files, and then the floors of these
/// with their Functions.
#[test]
fn before_and_after_differ_in_what_is_dashed() {
    let near = Camera {
        x: 85.0,
        y: 62.0,
        size: 0.75,
        ..on("file:app/src/both.rs")
    };
    for (camera, name) in [(on("group:alone:app"), "files"), (near, "functions")] {
        for (side, when) in [(Side::Base, "before"), (Side::Head, "after")] {
            assert_matches_stored(
                zoom(&EDITED, camera.clone(), side),
                &format!("{name}-{when}"),
            );
        }
    }
}

#[test]
fn nothing_moves_between_before_and_after() {
    for (camera, solid) in [
        (on("group:alone:app"), "file:"),
        (on("file:app/src/both.rs"), "function:"),
    ] {
        let (all, screen) = solids(&EDITED, &camera, PANE);
        let all: Vec<_> = all
            .iter()
            .filter(|it| it.id.to_string().starts_with(solid))
            .collect();
        for (side, lacking) in [
            (Side::Base, &["new.rs", "comes"][..]),
            (Side::Head, &["old.rs", "goes", "README.md"]),
        ] {
            let shapes = shapes(&mut zoom(&EDITED, camera.clone(), side), PANE);
            let mut seen = 0;
            for it in &all {
                let id = it.id.to_string();
                let top = screen.top(it);
                let is_in_pane = top
                    .iter()
                    .all(|at| Rect::from_min_size(Pos2::ZERO, PANE).contains(*at));
                if !is_in_pane {
                    continue;
                }
                seen += 1;
                let is_solid = meshes(&shapes).any(|mesh| has_corners(mesh, &top));
                let is_lacking = lacking.iter().any(|name| id.ends_with(name));
                assert_eq!(is_solid, !is_lacking, "{id} {side:?}");
                assert_eq!(has_dashes_at(&shapes, &top), is_lacking, "{id} {side:?}");
            }
            assert!(seen >= 4, "{seen}");
        }
    }
}

/// Whether a dash begins at every corner of this outline.
fn has_dashes_at(shapes: &[Shape], outline: &[Pos2]) -> bool {
    let begins = |at: &Pos2| {
        shapes.iter().any(|shape| match shape {
            Shape::LineSegment { points, .. } => points[0].distance(*at) < 0.1,
            _ => false,
        })
    };
    outline.iter().all(begins)
}

/// The floor in a thing that the shown Commit lacks has no ground, and nothing on it is solid.
#[test]
fn a_thing_that_is_missing_opens_to_dashes() {
    let camera = on("file:app/src/new.rs");
    let fills = |side| {
        let shapes = shapes(&mut zoom(&EDITED, camera.clone(), side), PANE);
        let is_filled = |shape: &&Shape| match shape {
            Shape::Path(PathShape { fill, .. }) => *fill != Color32::TRANSPARENT,
            _ => false,
        };
        (shapes.iter().filter(is_filled).count(), shapes)
    };
    let ((before, missing), (after, there)) = (fills(Side::Base), fills(Side::Head));
    assert_eq!(before + 1, after);
    let (all, screen) = solids(&EDITED, &camera, PANE);
    let its: Vec<_> = all
        .iter()
        .filter(|it| {
            let id = it.id.to_string();
            id.starts_with("function:") && id.contains("new.rs")
        })
        .collect();
    assert_eq!(its.len(), 2);
    for it in its {
        let top = screen.top(it);
        assert!(has_dashes_at(&missing, &top));
        assert!(meshes(&there).any(|mesh| has_corners(mesh, &top)));
    }
}

/// Whether its code changed or not is seen before it opens and after.
#[test]
fn what_is_missing_is_dashed_in_its_own_colour() {
    let is_dashed_in = |camera, file: &str, colour| {
        let (all, screen) = solids(&EDITED, &camera, PANE);
        let it = all.iter().find(|it| it.id == id(file)).unwrap();
        // The floor of an open one lies on the ground.
        let up = if camera.on == it.id { 0.0 } else { it.height };
        let corner = screen.at(it.outline[0], up);
        let shapes = shapes(&mut zoom(&EDITED, camera, Side::Head), PANE);
        shapes.iter().any(|shape| match shape {
            Shape::LineSegment { points, stroke } => {
                points[0].distance(corner) < 0.1 && stroke.color == colour
            }
            _ => false,
        })
    };
    for (file, colour) in [
        ("file:app/README.md", look::FILE),
        ("file:app/src/old.rs", look::CHANGED_EDGE),
    ] {
        assert!(is_dashed_in(on("group:alone:app"), file, colour), "{file}");
        assert!(is_dashed_in(on(file), file, colour), "{file} open");
    }
}

/// Orange means that code changed. A changed document is a change too, but not of code.
#[test]
fn a_changed_document_is_not_orange() {
    let file = "file:development/threat-model.md";
    let group = OF_565.groups.iter().find(|group| {
        let mut ids = group.files.iter().map(|it| &it.thing.id);
        ids.any(|it| *it == id(file))
    });
    for camera in [
        Camera::in_front_of(group.unwrap().thing.id.clone()),
        on(file),
    ] {
        // Near enough that no other thing is in the pane.
        let shapes = shapes(&mut zoom(&OF_565, camera, Side::Head), PANE);
        let lines = shapes.iter().filter_map(|shape| match shape {
            Shape::Path(path) => Some(path.stroke.color.clone()),
            _ => None,
        });
        let lines: Vec<_> = lines.collect();
        assert!(lines.contains(&ColorMode::Solid(look::SHEET_EDGE)));
        assert!(!lines.contains(&ColorMode::Solid(look::CHANGED_EDGE)));
    }
}

/// A place that can't be gone to leaves everything as it was.
#[test]
fn what_the_world_lacks_changes_nothing() {
    // Nothing in it is changed or wide enough for a name, and egui's own text differs each time.
    let start = on("group:named:fermata");
    let mut zoom = zoom(&OF_565, start.clone(), Side::Head);
    let before = shapes(&mut zoom, PANE);
    let with = |change: fn(&mut Camera)| {
        let mut camera = Camera::in_front_of(BlockId::system());
        change(&mut camera);
        camera
    };
    for camera in [
        on("group:named:nobody"),
        on("file:nowhere.rs"),
        with(|it| it.size = 0.0),
        with(|it| it.size = -1.0),
        with(|it| it.size = f64::NAN),
        with(|it| it.x = f64::INFINITY),
        with(|it| it.y = f64::NAN),
        // From so near there is nothing to see, and egui can't draw with numbers so large.
        with(|it| it.size = 1e200),
        with(|it| it.x = -1e200),
    ] {
        zoom.look_from(camera.clone());
        assert_eq!(shapes(&mut zoom, PANE), before, "{camera:?}");
    }
    zoom.look_from(Camera::in_front_of(BlockId::system()));
    assert_ne!(shapes(&mut zoom, PANE), before);
}

#[test]
fn what_cannot_be_seen_is_not_drawn() {
    // Far away from everything on the floor.
    let away = Camera {
        x: 5000.0,
        ..Camera::in_front_of(BlockId::system())
    };
    assert_eq!(shapes(&mut zoom(&OF_565, away, Side::Head), PANE), []);
    // A cube is 15 of 100 wide, so here less than a point, and here a little more.
    for (size, cubes) in [(0.0136, 0), (0.0138, 14)] {
        let camera = Camera {
            size,
            ..Camera::in_front_of(BlockId::system())
        };
        let shapes = shapes(&mut zoom(&OF_565, camera, Side::Head), PANE);
        assert_eq!(meshes(&shapes).count(), cubes, "{size}");
    }
    // No room for a map.
    let whole = Camera::in_front_of(BlockId::system());
    assert_eq!(
        shapes(&mut zoom(&OF_565, whole, Side::Head), vec2(300.0, 30.0)),
        []
    );
}

/// A Package of a made-up System: its group and its place in that, its lines, and how many
/// Functions each of its Files has.
type Made = ((usize, usize), u64, Vec<usize>);

/// A few applications with up to three Packages each, of very different sizes.
fn made() -> impl Strategy<Value = Vec<Made>> {
    let functions = prop::collection::vec(0..9_usize, 1..7);
    let package = ((0..4_usize, 0..3_usize), 10..30_000_u64, functions);
    prop::collection::vec(package, 1..9)
}

/// The World of these, or that of #565 if there are none.
fn world(packages: &[Made]) -> Arc<World> {
    if packages.is_empty() {
        return OF_565.clone();
    }
    let packages: BTreeMap<_, _> = packages
        .iter()
        .map(|(at, lines, files)| (at, (lines, files)))
        .collect();
    let name = |(group, part): (usize, usize)| {
        ["mail", "shop", "tide", "wood"][group].to_owned() + ["-core", "-wasm", ""][part]
    };
    let files = packages.iter().flat_map(|(at, (_, files))| {
        files
            .iter()
            .enumerate()
            .map(|(number, functions)| MadeFile {
                path: format!("{}/src/file_{number}.rs", name(**at)),
                edit: Edit::Changed,
                functions: (0..*functions)
                    .map(|f| (format!("f{f}"), Edit::Changed))
                    .collect(),
            })
    });
    let files: Vec<_> = files.collect();
    let named: Vec<_> = packages
        .iter()
        .map(|(at, (lines, _))| (name(**at), **lines))
        .collect();
    let named: Vec<_> = named
        .iter()
        .map(|(name, lines)| (&**name, &**name, *lines))
        .collect();
    Arc::new(world_of(&named, 10, &files))
}

/// Which solid you see at this point: the one that a ray through it meets first. None if the ray
/// passes close to an edge, or through a thing that is just opening and lets others through.
fn seen_at<'a>(
    point: Pos2,
    (opening, whole): (&[Solid], &[&'a Solid]),
    screen: &by_hand::Screen,
) -> Option<Option<&'a Solid>> {
    let mut first = None;
    for (at, by) in [
        vec2(0.0, 0.0),
        vec2(0.4, 0.4),
        vec2(-0.4, 0.4),
        vec2(0.4, -0.4),
        vec2(-0.4, -0.4),
    ]
    .into_iter()
    .enumerate()
    {
        let ray = point + by;
        if opening.iter().any(|it| screen.meets(ray, it).is_some()) {
            return None;
        }
        let met = whole
            .iter()
            .filter_map(|it| Some((screen.meets(ray, it)?, *it)));
        let met = met
            .max_by(|one, other| one.0.total_cmp(&other.0))
            .map(|(_, it)| it);
        if at == 0 {
            first = met;
        } else if first.map(|it| &it.id) != met.map(|it| &it.id) {
            return None;
        }
    }
    Some(first)
}

/// The solid that is drawn last at each of 900 points is the one you see there.
fn is_in_order(world: &Arc<World>, camera: Camera) -> Result<(), TestCaseError> {
    let shapes = shapes(&mut zoom(world, camera.clone(), Side::Head), PANE);
    let (all, screen) = solids(world, &camera, PANE);
    let (mut opening, mut whole) = standing(world, &all);
    opening.retain(|it| screen.shows(it, PANE));
    whole.retain(|it| screen.shows(it, PANE));
    let points = (0..30).flat_map(|x| (0..30).map(move |y| (x, y)));
    for (x, y) in points {
        let point = pos2(x as f32 * 19.6 + 0.3, y as f32 * 20.3 + 0.7);
        let Some(expected) = seen_at(point, (&opening, &whole), &screen) else {
            continue;
        };
        let drawn = meshes(&shapes).rev().find(|mesh| covers(mesh, point));
        let is_it = match (drawn, expected) {
            (Some(mesh), Some(solid)) => has_corners(mesh, &screen.top(solid)),
            (drawn, expected) => drawn.is_none() && expected.is_none(),
        };
        let should = expected.map(|solid| solid.id.to_string());
        let is = drawn.map(Mesh::calc_bounds);
        prop_assert!(
            is_it,
            "at {point} {should:?} should be seen, and there is {is:?}"
        );
    }
    Ok(())
}

/// The World with cubes that hide more than the Core makes them hide.
fn with_taller_cubes(mut world: Arc<World>, times: f64) -> Arc<World> {
    for group in &mut Arc::make_mut(&mut world).groups {
        group.thing.place.height *= times;
    }
    world
}

/// Those behind a cube and those next to it, all of which it hides in part.
#[test]
fn tall_cubes_hide_what_is_behind_them() {
    let mut world = with_taller_cubes(OF_565.clone(), 10.0);
    is_in_order(&world, Camera::in_front_of(BlockId::system())).unwrap();
    // A group that keeps its slot can stand behind one that comes before it in the list.
    Arc::make_mut(&mut world).groups.reverse();
    is_in_order(&world, Camera::in_front_of(BlockId::system())).unwrap();
    // The floor begins below the pane, and the first cubes stand up into it.
    let above = Camera {
        y: -80.0,
        ..Camera::in_front_of(BlockId::system())
    };
    let shapes = shapes(&mut zoom(&world, above.clone(), Side::Head), PANE);
    assert!(meshes(&shapes).count() > 0);
    is_in_order(&world, above).unwrap();
}

proptest! {
    #![proptest_config(ProptestConfig {
        failure_persistence: None,
        ..ProptestConfig::with_cases(64)
    })]

    /// So the order from the back to the front needs no depth on the GPU (D-147).
    #[test]
    fn what_is_drawn_last_is_what_is_in_front(
        packages in prop_oneof![1 => Just(vec![]), 4 => made()],
        group in any::<prop::sample::Index>(),
        level in 0..4_usize,
        x in 0.0..100.0,
        y in 0.0..60.0,
        // Half of them so far away that what the camera is on is a solid.
        size in prop_oneof![0.1..0.34, 0.34..2.5],
        taller in prop_oneof![Just(1.0), 1.0..15.0],
    ) {
        let world = with_taller_cubes(world(&packages), taller);
        let group = group.get(&world.groups);
        let file = group.files.first();
        let function = file.and_then(|file| file.functions.last());
        let on = match (level, file, function) {
            (0, ..) => BlockId::system(),
            (3, _, Some(function)) => function.thing.id.clone(),
            (2 | 3, Some(file), _) => file.thing.id.clone(),
            _ => group.thing.id.clone(),
        };
        is_in_order(&world, Camera { on, x, y, size, step: None })?;
    }
}

/// The things that are opening, and those that are whole solids and stand on something open. Of
/// the first the whole floor, on which a Function can stand where the corner of the sheet is cut.
fn standing<'a>(world: &World, all: &'a [Solid]) -> (Vec<Solid>, Vec<&'a Solid>) {
    let mut all = all.iter();
    let (mut opening, mut whole) = (vec![], vec![]);
    let mut add = |is_on_open: bool, solid: &'a Solid| {
        if is_on_open && solid.size <= 0.34 {
            whole.push(solid);
        } else if is_on_open && solid.size < 0.74 {
            opening.push(solid.with_all_corners());
        }
        is_on_open && solid.size >= 0.74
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
    (opening, whole)
}
