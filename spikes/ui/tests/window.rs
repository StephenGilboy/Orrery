//! What the spike has to show with no display attached.
use std::collections::BTreeSet;
use std::path::{Path, PathBuf};
use std::time::Duration;

use eframe::egui::{Vec2, accesskit::Role};
use egui_kittest::kittest::Queryable;
use egui_kittest::{Harness, SnapshotOptions, try_image_snapshot_options};
use ui_spike::data::{self, Line};
use ui_spike::measure::{Run, zoom_camera};
use ui_spike::scene::{Arrangement, PlateName, Scene};
use ui_spike::window::Window;

fn window(arrangement: Arrangement) -> Harness<'static, Window> {
    let mut harness = Harness::builder()
        .with_size(Vec2::new(1440.0, 900.0))
        .with_pixels_per_point(1.0)
        .wgpu()
        .build_eframe(move |cc| Window::new(cc, Scene::of_565(arrangement)));
    harness.run();
    harness
}

/// Compares with the image in `development/design/`, byte for byte. egui_kittest passes over pixels
/// that differ only in the smoothing of an edge, so it is asked just for how many others differ.
/// The checkout is read-only in the gate, so it works on a copy, beside what was drawn.
fn matches_stored(arrangement: Arrangement, name: &str) {
    let drawn = window(arrangement).render().unwrap();
    let folder = Path::new(env!("CARGO_TARGET_TMPDIR")).join(name);
    std::fs::create_dir_all(&folder).unwrap();
    drawn.save(folder.join("drawn.png")).unwrap();
    let stored = PathBuf::from(format!("../../development/design/{name}.png"));
    std::fs::copy(&stored, folder.join("window.png")).unwrap();
    if std::fs::read(folder.join("drawn.png")).unwrap() == std::fs::read(&stored).unwrap() {
        return;
    }
    let exact = SnapshotOptions::new().threshold(0.0).output_path(&folder);
    match try_image_snapshot_options(&drawn, "window", &exact) {
        Err(difference) => panic!("{name}: {difference}"),
        Ok(()) => panic!("{name}: only smoothed pixels differ"),
    }
}

#[test]
fn the_window_matches_the_stored_image() {
    matches_stored(Arrangement::AsDecided, "ui-spike-map");
}

#[test]
fn the_better_arrangement_matches_the_stored_image() {
    matches_stored(Arrangement::Better, "ui-spike-map-better");
}

#[test]
fn the_map_holds_565_on_the_grid_that_was_decided() {
    let scene = Scene::of_565(Arrangement::AsDecided);
    let on = |plate| {
        scene
            .blocks
            .iter()
            .filter(move |b| b.plate == plate)
            .collect::<Vec<_>>()
    };
    let packages = on(PlateName::Packages);
    let files = on(PlateName::Files);
    let functions = on(PlateName::Functions);
    assert_eq!((packages.len(), files.len(), functions.len()), (33, 10, 8));

    let seen = |b: &&ui_spike::scene::Block| (b.label.clone(), b.x, b.y, b.height);
    assert_eq!(
        seen(&packages[0]),
        ("(root)".into(), 0.0, 0.0, 1094.0 / 250.0)
    );
    assert_eq!(
        seen(&packages[5]),
        ("counterpoint".into(), 800.0, 0.0, 29957.0 / 250.0)
    );
    assert_eq!(
        seen(&packages[30]),
        (
            "@polyphony/motif-repert…".into(),
            960.0,
            300.0,
            5886.0 / 250.0
        )
    );
    assert_eq!(
        seen(&packages[32]),
        ("@polyphony/overture".into(), 0.0, 400.0, 16289.0 / 250.0)
    );
    assert_eq!(
        seen(&files[1]),
        ("FU-0878-claims-carry-on…".into(), 160.0, 0.0, 3.0)
    );
    assert_eq!(seen(&files[4]), ("calls.rs".into(), 640.0, 0.0, 52.6));
    assert_eq!(
        seen(&files[9]),
        ("security.test.ts".into(), 160.0, 100.0, 45.3)
    );
    assert_eq!(
        seen(&functions[1]),
        ("claims_for_routed".into(), 160.0, 0.0, 29.0)
    );
    assert_eq!(
        seen(&functions[2]),
        ("removed given_a_token_allowing_…".into(), 320.0, 0.0, 15.0)
    );
    let sheets: Vec<_> = scene
        .sheets
        .iter()
        .map(|s| (s.x, s.y, s.width, s.depth, s.elevation))
        .collect();
    let sheet = |elevation| (-10.0, -10.0, 1280.0, 500.0, elevation);
    assert_eq!(sheets, [sheet(400.0), sheet(200.0), sheet(0.0)]);
}

#[test]
fn every_block_is_in_the_accessibility_tree_by_its_full_name_and_state() {
    for arrangement in [Arrangement::AsDecided, Arrangement::Better] {
        let harness = window(arrangement);
        let names: BTreeSet<_> = harness
            .state()
            .scene
            .blocks
            .iter()
            .map(|b| b.spoken.clone())
            .collect();
        assert_eq!(names.len(), 51);
        for name in &names {
            harness.get_by_label(name);
        }
        harness.get_by_label("claims_for_routed, body changed");
        harness.get_by_label("crates/counterpoint/src/calls.rs, changed");
    }
}

#[test]
fn the_next_step_button_is_found_in_the_accessibility_tree_and_pressed() {
    let mut harness = window(Arrangement::AsDecided);
    harness.get_by_label("Step 1 of 3");
    harness
        .get_by_role_and_label(Role::Button, "Next step")
        .click_accesskit();
    harness.run();
    harness.get_by_label("Step 2 of 3");
    assert!(harness.query_by_label("Step 1 of 3").is_none());
}

#[test]
fn the_diff_has_200_lines() {
    let lines = data::diff();
    let count = |kind| lines.iter().filter(|line| line.kind == kind).count();
    assert_eq!(
        (
            count(Line::Added),
            count(Line::Removed),
            count(Line::Context)
        ),
        (71, 31, 98)
    );
}

#[test]
fn no_two_labels_of_the_better_arrangement_are_the_same() {
    let better = Scene::of_565(Arrangement::Better);
    let labels: BTreeSet<_> = better.blocks.iter().map(|b| &b.label).collect();
    assert_eq!(labels.len(), 51);
}

#[test]
fn the_better_arrangement_loses_no_label() {
    let mut harness = window(Arrangement::Better);
    harness.step();
    let lost = harness.state().lost;
    assert_eq!(
        (
            lost.drawn,
            lost.wider,
            lost.taller,
            lost.touching,
            lost.floating
        ),
        (51, 0, 0, 0, 0)
    );
}

#[test]
fn the_decided_arrangement_loses_most_of_them() {
    let mut harness = window(Arrangement::AsDecided);
    harness.step();
    let lost = harness.state().lost;
    assert_eq!(
        (
            lost.drawn,
            lost.wider,
            lost.taller,
            lost.touching,
            lost.floating
        ),
        (51, 49, 51, 45, 13)
    );
}

#[test]
fn a_run_prints_its_95th_percentile_and_a_run_with_a_frame_not_shown_has_none() {
    let frames: Vec<_> = (1..=600).rev().map(Duration::from_millis).collect();
    let run = |not_shown| Run {
        frames: frames.clone(),
        labels: vec![60; 600],
        not_shown,
    };
    assert_eq!(run(0).p95(), Some(Duration::from_millis(570)));
    assert_eq!(run(1).p95(), None);
}

#[test]
fn the_measured_maps_are_as_the_plan_says() {
    let still = Scene::crowd(100, 10, 5);
    assert_eq!(still.blocks.len(), 300);
    assert_eq!(still.blocks.iter().filter(|b| b.labelled).count(), 60);

    let zoom = Scene::crowd(1000, 40, 1);
    let pane = eframe::egui::Rect::from_min_size(Default::default(), Vec2::new(580.0, 700.0));
    let in_view = |frame| zoom.labels_in_view(&zoom_camera(&zoom, pane, frame), pane);
    assert_eq!(in_view(0), 3000);
    assert!((1..60).contains(&in_view(599)), "{}", in_view(599));
}
