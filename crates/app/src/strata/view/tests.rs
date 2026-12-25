//! The view, worked out without drawing.

use egui::{pos2, vec2};
use service::map::{BlockState, PackageState, PlateName};

use super::super::scenes;
use super::*;

const PANES: [Vec2; 4] = [
    vec2(556.0, 686.0),
    vec2(1400.0, 90.0),
    vec2(90.0, 700.0),
    vec2(300.0, 300.0),
];

fn map(scene: &Scene, size: Vec2) -> Map<'_> {
    Map {
        scene,
        distance: Camera::distance(scene),
        pane: Rect::from_min_size(pos2(12.0, 52.0), size),
    }
}

fn one_block() -> Scene {
    scenes::one_block(BlockState::Package(PackageState::Untouched))
}

fn all_scenes() -> Vec<(&'static str, Scene)> {
    vec![
        ("#565", scenes::pull_request_565()),
        ("a Block a Plate", scenes::crowd(1, 1, 1)),
        ("300 Blocks", scenes::crowd(100, 100, 100)),
        ("one Block", one_block()),
        (
            "no Block",
            scenes::empty_sheets(&[PlateName::Packages, PlateName::Files]),
        ),
        ("no sheet", scenes::empty_sheets(&[])),
    ]
}

/// As far into the map as it goes, around this Block.
fn from_nearest(map: Map<'_>, block: &Block) -> View {
    let mut view = View::FIRST;
    view.zoom_around(map, 1e6, Some(block));
    view.settle(map, Some(block));
    view
}

/// The next of numbers that look like chance, and are the same in each run.
fn next(seed: &mut u64) -> f64 {
    *seed = seed
        .wrapping_mul(6_364_136_223_846_793_005)
        .wrapping_add(1_442_695_040_888_963_407);
    (*seed >> 33) as f64 / f64::from(1_u32 << 31)
}

#[test]
fn after_any_moves_the_map_fills_the_pane_and_the_selected_block_is_in_it() {
    let mut seed = 565;
    for (name, scene) in all_scenes() {
        for size in PANES {
            let map = map(&scene, size);
            let mut view = View::FIRST;
            for _ in 0..100 {
                let mut any = |from: f64, to: f64| from + (to - from) * next(&mut seed);
                let blocks = scene.blocks.len();
                let selected = scene.blocks.get(any(0.0, blocks as f64) as usize);
                let at = map.pane.min + vec2(any(0.0, 1.0) as f32, any(0.0, 1.0) as f32) * size;
                match any(0.0, 4.0) as usize {
                    0 => view.turn(map, any(-40.0, 40.0), any(-30.0, 30.0), selected),
                    1 => view.zoom_by(map, any(-2.0, 2.0).exp() as f32, at),
                    2 => view.zoom_around(map, any(-1.0, 2.0).exp() as f32, selected),
                    _ => {}
                }
                let camera = view.settle(map, selected);

                let Angle { turn, steepness } = view.angle;
                assert!((-45.0..=45.0).contains(&turn) && (20.0..=80.0).contains(&steepness));
                assert!((1.0..=map.nearest(view.angle)).contains(&view.zoom));
                if scene.plates.is_empty() {
                    continue;
                }
                let (all, pane) = (camera.outline_of_all(&scene), map.pane);
                for (map, pane) in [
                    (all.x_range(), pane.x_range()),
                    (all.y_range(), pane.y_range()),
                ] {
                    let covers = map.min <= pane.min + 0.1 && map.max >= pane.max - 0.1;
                    let is_in_the_middle = (map.center() - pane.center()).abs() < 0.1;
                    let is_larger = map.span() > pane.span();
                    assert!(
                        covers || (is_in_the_middle && !is_larger),
                        "{name} in {size}: {map:?} in {pane:?} of {view:?}"
                    );
                }
                if view.zoom == 1.0 {
                    assert!(
                        pane.expand(0.1).contains_rect(all),
                        "{name} in {size}: {all}"
                    );
                }
                if let Some(block) = selected {
                    let place = camera.outline_of(&scene, block);
                    assert!(
                        pane.expand(0.1).contains_rect(place),
                        "{name} in {size}: {place} of {view:?}"
                    );
                }
            }
        }
    }
}

#[test]
fn the_camera_turns_and_tilts_as_far_as_its_limits() {
    let scene = one_block();
    let map = map(&scene, PANES[0]);
    for ([right, down], [turn, steepness]) in [
        ([0.0, 0.0], [5.0, 50.0]),
        ([-5.0, -5.0], [10.0, 45.0]),
        ([-40.0, 30.0], [45.0, 80.0]),
        ([-41.0, 31.0], [45.0, 80.0]),
        ([50.0, -30.0], [-45.0, 20.0]),
        ([51.0, -31.0], [-45.0, 20.0]),
    ] {
        let mut view = View::FIRST;
        view.turn(map, right, down, None);
        assert_eq!(view.angle, Angle { turn, steepness });
    }
}

#[test]
fn from_nearest_the_largest_block_takes_up_half_the_pane() {
    let scene = scenes::pull_request_565();
    for size in [PANES[0], PANES[1], PANES[2]] {
        let map = map(&scene, size);
        for block in scene.blocks.iter().step_by(10) {
            let camera = from_nearest(map, block).settle(map, Some(block));
            let parts = scene.blocks.iter().map(|block| {
                let part = camera.outline_of(&scene, block).size() / size;
                part.max_elem()
            });
            let largest = parts.fold(0.0, f32::max);
            assert!((largest - 0.5).abs() < 0.001, "{size}: {largest}");
        }
    }
}

#[test]
fn where_a_block_is_as_large_as_that_already_all_of_the_map_is_the_only_view() {
    let scene = one_block();
    let map = map(&scene, vec2(1400.0, 90.0));
    let mut view = View::FIRST;
    view.zoom_around(map, 8.0, scene.blocks.first());
    assert_eq!(view.zoom(), 1.0);
}

#[test]
fn zooming_leaves_what_is_under_the_pointer_where_it_is() {
    let scene = scenes::pull_request_565();
    let map = map(&scene, PANES[0]);
    // In the middle of the map, so that no edge comes near.
    let block = &scene.blocks[20];
    let mut view = from_nearest(map, block);
    let before = view.settle(map, Some(block)).middle_of(&scene, block);
    for times in [0.9, 0.8, 1.2] {
        let width = view.zoom();
        view.zoom_by(map, times, before);
        assert!((view.zoom() / width - times).abs() < 1e-4);
        let after = view.settle(map, None).middle_of(&scene, block);
        assert!((after - before).length() < 0.1, "{before} to {after}");
    }
}

#[test]
fn turning_leaves_the_selected_block_where_it_is() {
    let scene = scenes::pull_request_565();
    let map = map(&scene, PANES[0]);
    let block = &scene.blocks[20];
    let mut view = from_nearest(map, block);
    let before = view.settle(map, Some(block)).middle_of(&scene, block);
    for (right, down) in [(10.0, 0.0), (0.0, 10.0), (-20.0, -15.0)] {
        view.turn(map, right, down, Some(block));
        let after = view.settle(map, Some(block)).middle_of(&scene, block);
        assert!((after - before).length() < 0.1, "{before} to {after}");
    }
}

#[test]
fn turning_from_nearest_leaves_it_there_too_when_the_map_gets_smaller_by_it() {
    let scene = scenes::pull_request_565();
    let map = map(&scene, PANES[0]);
    let mut smaller = 0;
    // The Blocks well inside the map, where no edge comes near.
    for block in [&scene.blocks[11], &scene.blocks[12], &scene.blocks[16]] {
        for (right, down) in [(5.0, 0.0), (-5.0, 0.0), (0.0, 5.0), (0.0, -5.0)] {
            let mut view = from_nearest(map, block);
            let (zoom, camera) = (view.zoom(), view.settle(map, Some(block)));
            let before = camera.middle_of(&scene, block);
            view.turn(map, right, down, Some(block));
            let after = view.settle(map, Some(block)).middle_of(&scene, block);
            assert!((after - before).length() < 0.1, "{before} to {after}");
            smaller += usize::from(view.zoom() < zoom);
        }
    }
    assert!(smaller > 0);
}

#[test]
fn the_selected_block_comes_in_by_as_little_as_it_takes() {
    let scene = scenes::pull_request_565();
    let map = map(&scene, PANES[0]);
    let mut view = from_nearest(map, &scene.blocks[0]);
    let before = view;
    // It is in the pane already, so nothing moves.
    view.settle(map, Some(&scene.blocks[0]));
    assert_eq!(view, before);
    let last = scene.blocks.last().unwrap();
    let place = view.settle(map, Some(last)).outline_of(&scene, last);
    let aside = [
        place.min.x - map.pane.min.x,
        map.pane.max.x - place.max.x,
        place.min.y - map.pane.min.y,
        map.pane.max.y - place.max.y,
    ];
    assert!(aside.iter().any(|room| room.abs() < 0.1), "{aside:?}");
}
