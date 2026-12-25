//! The map, drawn with no display.
#![cfg(test)]

mod scenes;

use std::path::Path;

use app::look;
use app::strata::{self, Strata};
use core_rules::map::{BlockState, Kinds, PackageState, PlateName, Scene};
use core_rules::model::{FunctionEdit, Kind};
use egui::Color32;
use egui_kittest::Harness;
use egui_kittest::wgpu::{WgpuTestRenderer, create_render_state, default_wgpu_setup};
use image::RgbaImage;

/// The map pane of the design page, which is 580 of a window of 1440 by 900.
const PANE: [f32; 2] = [580.0, 840.0];

/// The map of this Scene in a window of its own.
struct Window {
    harness: Harness<'static, Strata>,
    /// Whether what it draws can be compared with a stored image.
    is_the_gates_driver: bool,
}

fn window(scene: Scene, size: [f32; 2], pixels_per_point: f32) -> Window {
    let state = create_render_state(
        default_wgpu_setup(),
        egui_wgpu::RendererOptions::PREDICTABLE,
    );
    let adapter = state.adapter.get_info();
    strata::set_up(&state);
    let harness = Harness::builder()
        .with_size(size)
        .with_pixels_per_point(pixels_per_point)
        .renderer(WgpuTestRenderer::from_render_state(state))
        .with_context_setup(|ctx| ctx.set_fonts(look::fonts()))
        .build_ui_state(in_all_of_the_window, Strata::new(scene));
    Window {
        harness,
        is_the_gates_driver: adapter.name.starts_with("llvmpipe"),
    }
}

/// Without the margin that the harness puts around what it is given.
fn in_all_of_the_window(ui: &mut egui::Ui, strata: &mut Strata) {
    let all = ui.ctx().content_rect();
    ui.scope_builder(egui::UiBuilder::new().max_rect(all), |ui| {
        ui.set_clip_rect(all);
        strata.show(ui);
    });
}

fn drawn(scene: Scene, size: [f32; 2]) -> RgbaImage {
    window(scene, size, 1.0).harness.render().unwrap()
}

/// Compares every pixel with the stored image, those that smooth an edge too (FU-0020). What was
/// drawn is left in the folder for that, since the gate can't write into the checkout. Another
/// driver than the gate's smooths edges its own way, so there nothing is compared.
fn assert_matches_stored(window: &mut Window, name: &str) {
    let drawn = window.harness.render().unwrap();
    let left = Path::new(env!("CARGO_TARGET_TMPDIR")).join(format!("{name}.png"));
    drawn.save(&left).unwrap();
    if !window.is_the_gates_driver {
        assert!(
            std::env::var_os("ORRERY_IN_GATE").is_none(),
            "the gate has another driver, so {name} can't be compared"
        );
        println!("{name}: not compared, since this is not the gate's driver");
        return;
    }
    let stored = Path::new("tests/snapshots/strata").join(format!("{name}.png"));
    let stored = image::open(&stored)
        .expect("there is a stored image")
        .to_rgba8();
    assert_eq!(drawn.dimensions(), stored.dimensions(), "{name}");
    let steps = |(a, b): (&image::Rgba<u8>, &image::Rgba<u8>)| {
        let parts = a.0.into_iter().zip(b.0);
        parts.map(|(a, b)| a.abs_diff(b)).max().unwrap_or(0)
    };
    let off: Vec<u8> = drawn
        .pixels()
        .zip(stored.pixels())
        .map(steps)
        .filter(|by| *by > 0)
        .collect();
    assert!(
        off.is_empty(),
        "{name}: {} pixels differ, by up to {} of 255. Drawn: {}",
        off.len(),
        off.iter().max().unwrap(),
        left.display()
    );
}

fn colour(picture: &RgbaImage, x: u32, y: u32) -> Color32 {
    let [r, g, b, a] = picture.get_pixel(x, y).0;
    Color32::from_rgba_premultiplied(r, g, b, a)
}

/// The smallest rectangle with everything that is drawn on the map's background below the
/// legend: left, top, right and bottom.
fn reach(picture: &RgbaImage, legend: u32) -> [u32; 4] {
    let (width, height) = picture.dimensions();
    let (mut least, mut most) = ([width, height], [0, 0]);
    for (x, y) in (legend..height).flat_map(|y| (0..width).map(move |x| (x, y))) {
        if colour(picture, x, y) != look::MAP {
            least = [least[0].min(x), least[1].min(y)];
            most = [most[0].max(x), most[1].max(y)];
        }
    }
    [least[0], least[1], most[0], most[1]]
}

/// How many separate areas of this colour there are with at least so many pixels.
fn areas(picture: &RgbaImage, of: Color32, at_least: usize) -> usize {
    let (width, height) = picture.dimensions();
    let is_it = |x, y| colour(picture, x, y) == of;
    let mut seen = vec![false; (width * height) as usize];
    let mut count = 0;
    for start in 0..width * height {
        let mut size = 0;
        let mut next = vec![(start % width, start / width)];
        while let Some((x, y)) = next.pop() {
            let been = &mut seen[(y * width + x) as usize];
            if *been || !is_it(x, y) {
                continue;
            }
            *been = true;
            size += 1;
            next.extend([(x.saturating_sub(1), y), (x, y.saturating_sub(1))]);
            next.extend([((x + 1).min(width - 1), y), (x, (y + 1).min(height - 1))]);
        }
        count += usize::from(size >= at_least);
    }
    count
}

mod the_picture {
    use super::*;

    #[test]
    fn given_pull_request_565_when_drawn_then_it_matches_the_stored_image() {
        let mut window = window(scenes::pull_request_565(), PANE, 1.0);
        assert_matches_stored(&mut window, "pull-request-565");
    }

    #[test]
    fn given_two_pixels_a_point_when_drawn_then_the_map_is_twice_as_large() {
        let small = reach(&drawn(scenes::pull_request_565(), PANE), 44);
        let mut window = window(scenes::pull_request_565(), PANE, 2.0);
        let large = window.harness.render().unwrap();
        assert_eq!(large.dimensions(), (1160, 1680));
        for (small, large) in small.into_iter().zip(reach(&large, 88)) {
            assert!(large.abs_diff(2 * small) <= 2, "{small} and {large}");
        }
    }

    #[test]
    fn given_a_pane_that_changes_its_size_when_drawn_again_then_it_is_as_if_it_was_always_so() {
        let mut window = window(scenes::pull_request_565(), PANE, 1.0);
        window.harness.render().unwrap();
        window.harness.set_size(egui::vec2(700.0, 500.0));
        window.harness.run();
        let again = window.harness.render().unwrap();
        assert_eq!(again.dimensions(), (700, 500));
        assert!(again == drawn(scenes::pull_request_565(), [700.0, 500.0]));
    }

    #[test]
    fn the_map_is_as_large_as_its_pane_allows_and_in_the_middle_of_it() {
        let [left, top, right, bottom] = reach(&drawn(scenes::pull_request_565(), PANE), 44);
        // In a pane this narrow the width decides, with 12 free on both sides.
        assert!(
            left.abs_diff(12) <= 1 && right.abs_diff(567) <= 1,
            "{left} to {right}"
        );
        assert!(
            top.abs_diff(44) > 9 && top.abs_diff(44).abs_diff(756 - bottom) <= 2,
            "{top} to {bottom}"
        );
        let [left, top, right, bottom] =
            reach(&drawn(scenes::pull_request_565(), [900.0, 500.0]), 44);
        // In a flat one the height does, with 8 free above and below.
        assert!(
            top.abs_diff(52) <= 1 && bottom.abs_diff(407) <= 1,
            "{top} to {bottom}"
        );
        assert!(
            left > 13 && left.abs_diff(899 - right) <= 2,
            "{left} to {right}"
        );
    }
}

mod other_panes {
    use super::*;

    #[test]
    fn a_block_that_stands_above_its_sheet_is_in_the_pane_too() {
        let mut scene = scenes::one_block(BlockState::Package(PackageState::Untouched));
        scene.blocks[0].height = 300.0;
        let [_, top, _, bottom] = reach(&drawn(scene, [1800.0, 500.0]), 44);
        assert!(
            top.abs_diff(52) <= 1 && bottom.abs_diff(407) <= 1,
            "{top} to {bottom}"
        );
    }

    #[test]
    fn given_two_pixels_a_point_when_drawn_then_the_lines_are_twice_as_wide() {
        let lines = |pixels_per_point| {
            let mut window = window(scenes::pull_request_565(), PANE, pixels_per_point);
            let picture = window.harness.render().unwrap();
            [look::CHANGED_EDGE, look::SHEET_EDGE].map(|line| {
                let is_it = |pixel: &&image::Rgba<u8>| pixel.0 == line.to_array();
                picture.pixels().filter(is_it).count()
            })
        };
        let [one, two] = [lines(1.0), lines(2.0)];
        // Twice as wide and twice as long.
        assert!(two[0] > 3 * one[0], "{} and {}", one[0], two[0]);
        assert!(two[1] > 3 * one[1], "{} and {}", one[1], two[1]);
    }

    #[test]
    fn given_two_pixels_a_point_when_drawn_then_an_outline_has_the_same_dashes() {
        let wide = PANE.map(|size| 4.0 * size);
        let dashes = |pixels_per_point| {
            let removed = BlockState::Package(PackageState::Removed(Kinds::of(Kind::Code)));
            let mut window = window(scenes::one_block(removed), wide, pixels_per_point);
            areas(&window.harness.render().unwrap(), look::BROKEN_EDGE, 1)
        };
        let [one, two] = [dashes(1.0), dashes(2.0)];
        assert!(one > 10 && one.abs_diff(two) * 20 < one, "{one} and {two}");
    }

    #[test]
    fn given_a_map_beside_something_else_when_drawn_then_it_is_the_same_map_there() {
        let state = create_render_state(
            default_wgpu_setup(),
            egui_wgpu::RendererOptions::PREDICTABLE,
        );
        strata::set_up(&state);
        let place = egui::Rect::from_min_size(egui::pos2(300.0, 40.0), PANE.into());
        let mut harness = Harness::builder()
            .with_size([900.0, 900.0])
            .renderer(WgpuTestRenderer::from_render_state(state))
            .build_ui_state(
                |ui, strata: &mut Strata| {
                    ui.set_clip_rect(place);
                    ui.scope_builder(egui::UiBuilder::new().max_rect(place), |ui| strata.show(ui));
                },
                Strata::new(scenes::pull_request_565()),
            );
        let picture = harness.render().unwrap();
        let there = image::imageops::crop_imm(&picture, 300, 40, 580, 840).to_image();
        let alone = drawn(scenes::pull_request_565(), PANE);
        // The numbers for another place round another way, which can turn a pixel on an edge.
        let differ = there.pixels().zip(alone.pixels()).filter(|(a, b)| a != b);
        assert!(differ.count() < 10);
    }

    #[test]
    fn given_a_window_too_small_for_a_map_when_drawn_then_only_the_background_is() {
        for size in [[580.0, 140.0], [20.0, 840.0], [10.0, 10.0]] {
            let picture = drawn(scenes::pull_request_565(), size);
            let is_background = |pixel: &image::Rgba<u8>| pixel.0 == look::MAP.to_array();
            assert!(picture.pixels().all(is_background), "{size:?}");
        }
    }
}

mod the_sheets {
    use super::*;
    use PlateName::{Files, Functions, Packages};

    #[test]
    fn the_sheets_drawn_are_the_ones_the_scene_lists() {
        for names in [
            &[Packages, Files, Functions][..],
            &[Packages, Files],
            &[Functions],
            &[],
        ] {
            let picture = drawn(scenes::empty_sheets(names), PANE);
            assert_eq!(areas(&picture, look::SHEET, 1000), names.len(), "{names:?}");
        }
    }

    #[test]
    fn every_block_of_the_scene_is_drawn() {
        let picture = drawn(scenes::crowd(30, 30, 30), [1160.0, 1680.0]);
        // Code changed in all Files and Functions, and in the root alone of the Packages.
        assert_eq!(areas(&picture, look::CHANGED, 100), 61);
        assert_eq!(areas(&picture, look::UNTOUCHED, 100), 29);
    }
}

mod the_look_of_a_block {
    use super::*;

    const CODE: BlockState = BlockState::File {
        kind: Kind::Code,
        is_removed: false,
    };
    const TESTS: BlockState = BlockState::File {
        kind: Kind::Tests,
        is_removed: false,
    };
    const PAPER_TRAIL: BlockState = BlockState::File {
        kind: Kind::PaperTrail,
        is_removed: false,
    };
    const REMOVED: BlockState = BlockState::File {
        kind: Kind::Code,
        is_removed: true,
    };
    const UNTOUCHED: BlockState = BlockState::Package(PackageState::Untouched);

    fn picture(state: BlockState) -> RgbaImage {
        drawn(scenes::one_block(state), PANE)
    }

    fn function(edit: FunctionEdit, is_test: bool) -> BlockState {
        BlockState::Function { edit, is_test }
    }

    #[test]
    fn a_top_has_the_colour_of_the_design_page_and_a_removed_one_none() {
        for (state, top) in [
            (CODE, Color32::from_rgb(0xFF, 0xB9, 0x8A)),
            (TESTS, Color32::from_rgb(0x4C, 0x62, 0x7F)),
            (PAPER_TRAIL, Color32::from_rgb(0x4C, 0x62, 0x7F)),
            (UNTOUCHED, Color32::from_rgb(0x4C, 0x62, 0x7F)),
            (REMOVED, Color32::from_rgb(0x16, 0x26, 0x3B)),
        ] {
            assert!(areas(&picture(state), top, 500) >= 1, "{state:?}");
        }
        assert_eq!(areas(&picture(REMOVED), look::UNTOUCHED, 1), 0);
    }

    #[test]
    fn the_front_and_the_side_are_darker_than_the_top() {
        let darkened = |by: f32| {
            let [r, g, b, _] = look::CHANGED
                .to_array()
                .map(|part| (f32::from(part) * by).round() as u8);
            Color32::from_rgb(r, g, b)
        };
        // The camera stands almost before the map, so that the side is narrow.
        let picture = drawn(scenes::one_block(CODE), PANE.map(|size| 4.0 * size));
        assert_eq!(areas(&picture, darkened(0.74), 100), 1);
        assert_eq!(areas(&picture, darkened(0.58), 20), 1);
    }

    #[test]
    fn every_state_is_drawn_as_one_of_the_five_looks() {
        let package = |kinds| BlockState::Package(PackageState::Changed(kinds));
        let [code, tests, paper] = [Kind::Code, Kind::Tests, Kind::PaperTrail].map(Kinds::of);
        let removed_file = |kind| BlockState::File {
            kind,
            is_removed: true,
        };
        let looks = [
            (
                CODE,
                vec![
                    package(code),
                    package(tests.with(Kind::PaperTrail).with(Kind::Code)),
                    function(FunctionEdit::Added, false),
                    function(FunctionEdit::Signature, false),
                    function(FunctionEdit::Body, false),
                    function(FunctionEdit::DocOnly, false),
                ],
            ),
            (
                TESTS,
                vec![
                    package(tests),
                    package(paper.with(Kind::Tests)),
                    function(FunctionEdit::Added, true),
                    function(FunctionEdit::Signature, true),
                    function(FunctionEdit::Body, true),
                    function(FunctionEdit::DocOnly, true),
                ],
            ),
            (PAPER_TRAIL, vec![package(paper)]),
            (
                REMOVED,
                vec![
                    BlockState::Package(PackageState::Removed(code)),
                    BlockState::Package(PackageState::Removed(tests)),
                    removed_file(Kind::Tests),
                    removed_file(Kind::PaperTrail),
                    function(FunctionEdit::Removed, false),
                    function(FunctionEdit::Removed, true),
                ],
            ),
        ];
        // The name of the Plate stands below its sheet and is another for each.
        let block = |state| {
            let picture = picture(state);
            image::imageops::crop_imm(&picture, 200, 340, 180, 100).to_image()
        };
        for (like, states) in &looks {
            let like = block(*like);
            for state in states {
                assert!(block(*state) == like, "{state:?}");
            }
        }
        let looks = [CODE, TESTS, PAPER_TRAIL, REMOVED, UNTOUCHED].map(block);
        for (i, one) in looks.iter().enumerate() {
            assert!(looks[i + 1..].iter().all(|other| other != one), "{i}");
        }
    }
}

#[test]
fn text_code_and_titles_are_each_in_the_font_of_the_design_page() {
    let fonts = look::fonts();
    for (font, name) in [
        (look::text(13.0), "Inter"),
        (look::code(13.0), "JetBrains Mono"),
        (look::title(23.0), "Space Grotesk"),
    ] {
        assert_eq!(fonts.families[&font.family][0], name);
    }
}

#[test]
fn each_of_the_three_fonts_has_the_signs_the_window_uses() {
    // The harness panics when it lays out a sign that no font has.
    let ui = |ui: &mut egui::Ui| {
        for font in [look::text(13.0), look::code(13.0), look::title(23.0)] {
            ui.label(egui::RichText::new("Aa0 …“”→+−�#[_]").font(font));
        }
    };
    let mut harness = Harness::builder()
        .with_context_setup(|ctx| ctx.set_fonts(look::fonts()))
        .build_ui(ui);
    harness.run();
}
