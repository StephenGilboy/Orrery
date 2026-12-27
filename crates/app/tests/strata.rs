//! The map, drawn with no display.
#![cfg(test)]

mod scenes;

use std::collections::BTreeSet;
use std::path::Path;

use app::look;
use app::strata::{self, CurrentStep, Strata};
use core_rules::map::{BlockId, BlockState, Kinds, Label, PackageState, PlateName, Scene};
use core_rules::model::{FunctionEdit, Kind};
use core_rules::steps::StepNumber;
use egui::accesskit::Role;
use egui::{Color32, Key, Modifiers};
use egui_kittest::Harness;
use egui_kittest::kittest::NodeT;
use egui_kittest::wgpu::{WgpuTestRenderer, create_render_state, default_wgpu_setup};
use image::RgbaImage;

const CALLS: &str = "crates/counterpoint/src/calls.rs";

/// The map pane of the design page, which is 580 of a window of 1440 by 900.
const PANE: [f32; 2] = [580.0, 840.0];

/// What the window holds: the map, which changes are folded, and what it said was pressed.
struct Shown {
    strata: Strata,
    folded: BTreeSet<BlockId>,
    clicked: Vec<BlockId>,
    activated: Vec<BlockId>,
    switched: Vec<BlockId>,
}

/// The map of this Scene in a window of its own.
struct Window {
    harness: Harness<'static, Shown>,
    /// Whether what it draws can be compared with a stored image.
    is_the_gates_driver: bool,
}

/// The Files Blocks of these paths, as the Step of this number.
fn step(number: u32, paths: &[&str]) -> CurrentStep {
    CurrentStep {
        number: StepNumber::new(number).unwrap(),
        files: paths.iter().map(|path| scenes::file_id(path)).collect(),
    }
}

/// The first Step of #565 has its code, the second its tests and the third its paper trail.
fn step_of_565(number: u32) -> CurrentStep {
    let of = [Kind::Code, Kind::Tests, Kind::PaperTrail][number as usize - 1];
    let blocks = scenes::pull_request_565().blocks.into_iter();
    let files =
        blocks.filter(|block| matches!(block.state, BlockState::File { kind, .. } if kind == of));
    CurrentStep {
        number: StepNumber::new(number).unwrap(),
        files: files.map(|block| block.id).collect(),
    }
}

/// With a Step that holds no File, so that a Scene without Packages has nothing selected.
fn window(scene: Scene, size: [f32; 2], pixels_per_point: f32) -> Window {
    window_at(scene, step(1, &[]), size, pixels_per_point)
}

/// While you read the code of the Block of [`scenes::one_block`], which isn't selected.
fn window_reading(scene: Scene, size: [f32; 2]) -> Window {
    window_at(scene, step(1, &["b.rs"]), size, 1.0)
}

fn window_at(scene: Scene, step: CurrentStep, size: [f32; 2], pixels_per_point: f32) -> Window {
    let state = create_render_state(
        default_wgpu_setup(),
        egui_wgpu::RendererOptions::PREDICTABLE,
    );
    let adapter = state.adapter.get_info();
    strata::set_up(&state);
    let harness = Harness::builder()
        .with_size(size)
        .with_pixels_per_point(pixels_per_point)
        .with_step_dt(1.0 / 60.0)
        .renderer(WgpuTestRenderer::from_render_state(state))
        .with_context_setup(|ctx| ctx.set_fonts(look::fonts()))
        // As in the app: a letter that no font has is a box, and not the end of the process.
        .allow_missing_glyphs()
        .build_ui_state(
            in_all_of_the_window,
            Shown {
                strata: Strata::new(scene, step),
                folded: BTreeSet::new(),
                clicked: vec![],
                activated: vec![],
                switched: vec![],
            },
        );
    Window {
        harness,
        is_the_gates_driver: adapter.name.starts_with("llvmpipe"),
    }
}

/// Without the margin that the harness puts around what it is given.
fn in_all_of_the_window(ui: &mut egui::Ui, shown: &mut Shown) {
    let all = ui.ctx().content_rect();
    ui.scope_builder(egui::UiBuilder::new().max_rect(all), |ui| {
        ui.set_clip_rect(all);
        let pressed = shown.strata.show(ui, &shown.folded);
        shown.clicked.extend(pressed.clicked);
        shown.activated.extend(pressed.activated);
        shown.switched.extend(pressed.switched);
    });
}

fn drawn(scene: Scene, size: [f32; 2]) -> RgbaImage {
    window(scene, size, 1.0).harness.render().unwrap()
}

/// How high the legend is at most in a pane so wide, with one to six rows.
fn legend(width: u32) -> u32 {
    match width {
        ..280 => 144,
        280..560 => 104,
        560..800 => 64,
        800.. => 44,
    }
}

/// The picture without the legend and what is written below the map.
fn without_the_texts_around(picture: &RgbaImage, pixels_per_point: u32) -> RgbaImage {
    let (width, height) = picture.dimensions();
    let legend = legend(width / pixels_per_point) * pixels_per_point;
    let pane = height.saturating_sub(legend + 84 * pixels_per_point);
    image::imageops::crop_imm(picture, 0, legend, width, pane).to_image()
}

fn map(scene: Scene, size: [f32; 2]) -> RgbaImage {
    without_the_texts_around(&drawn(scene, size), 1)
}

/// Compares every pixel with the stored image, those that smooth an edge too (FU-0020). What was
/// drawn is left in the folder for that, since the gate can't write into the checkout. Another
/// driver than the gate's smooths edges its own way, so there nothing is compared.
fn assert_matches_stored(drawn: &RgbaImage, is_the_gates_driver: bool, name: &str) {
    let left = Path::new(env!("CARGO_TARGET_TMPDIR")).join(format!("{name}.png"));
    drawn.save(&left).unwrap();
    if !is_the_gates_driver {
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

/// Whether two pictures are the same but for a few pixels, and those hardly. Where egui keeps a
/// letter on the GPU, and where on screen something is, make the numbers round another way.
fn are_alike(one: &RgbaImage, other: &RgbaImage) -> bool {
    let pairs = one.pixels().zip(other.pixels());
    let differ = pairs.filter(|(a, b)| a.0.iter().zip(b.0).any(|(a, b)| a.abs_diff(b) > 2));
    one.dimensions() == other.dimensions() && differ.count() < 10
}

fn colour(picture: &RgbaImage, x: u32, y: u32) -> Color32 {
    let [r, g, b, a] = picture.get_pixel(x, y).0;
    Color32::from_rgba_premultiplied(r, g, b, a)
}

/// The smallest rectangle with every sheet and Block that is drawn below the legend, names left
/// out: left, top, right and bottom.
fn reach(picture: &RgbaImage, legend: u32) -> [u32; 4] {
    let (width, height) = picture.dimensions();
    let (mut least, mut most) = ([width, height], [0, 0]);
    for (x, y) in (legend..height).flat_map(|y| (0..width).map(move |x| (x, y))) {
        let is_drawn = [
            look::SHEET,
            look::SHEET_EDGE,
            look::UNTOUCHED,
            look::CHANGED,
        ];
        if is_drawn.contains(&colour(picture, x, y)) {
            least = [least[0].min(x), least[1].min(y)];
            most = [most[0].max(x), most[1].max(y)];
        }
    }
    [least[0], least[1], most[0], most[1]]
}

/// The Plate that a Block in this state is on.
fn plate_of(state: BlockState) -> PlateName {
    match state {
        BlockState::Package(_) => PlateName::Packages,
        BlockState::File { .. } => PlateName::Files,
        BlockState::Function { .. } => PlateName::Functions,
    }
}

/// Every text in the window with its place, in the order they are drawn. One that is cut off has
/// a sign after it.
fn texts(window: &Window) -> Vec<(String, egui::Rect)> {
    let shapes = window.harness.output().shapes.iter();
    let text = shapes.filter_map(|clipped| match &clipped.shape {
        egui::Shape::Text(text) => {
            let place = text.galley.rect.translate(text.pos.to_vec2());
            let cut = if text.galley.elided { "…" } else { "" };
            Some((format!("{}{cut}", text.galley.text()), place))
        }
        _ => None,
    });
    text.collect()
}

/// The size of the letters of this text, if the window has it.
fn size_of(window: &Window, label: &str) -> Option<f32> {
    let mut shapes = window.harness.output().shapes.iter();
    shapes.find_map(|clipped| match &clipped.shape {
        egui::Shape::Text(text) if text.galley.text() == label => {
            Some(text.galley.job.sections[0].format.font_id.size)
        }
        _ => None,
    })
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
        let first = step(1, &[CALLS]);
        let mut window = window_at(scenes::pull_request_565(), first, PANE, 1.0);
        let picture = window.harness.render().unwrap();
        assert_matches_stored(&picture, window.is_the_gates_driver, "pull-request-565");
    }

    #[test]
    fn given_two_pixels_a_point_when_drawn_then_the_map_is_twice_as_large() {
        let small = reach(&drawn(scenes::pull_request_565(), PANE), 64);
        let mut window = window(scenes::pull_request_565(), PANE, 2.0);
        let large = window.harness.render().unwrap();
        assert_eq!(large.dimensions(), (1160, 1680));
        for (small, large) in small.into_iter().zip(reach(&large, 128)) {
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
        let always = drawn(scenes::pull_request_565(), [700.0, 500.0]);
        assert!(are_alike(&again, &always));
    }

    #[test]
    fn the_map_is_as_large_as_its_pane_allows_and_in_the_middle_of_it() {
        let [left, top, right, bottom] =
            reach(&drawn(scenes::pull_request_565(), [500.0, 840.0]), 64);
        // In a pane this narrow the width decides, with 12 free on both sides.
        assert!(
            left.abs_diff(12) <= 1 && right.abs_diff(487) <= 1,
            "{left} to {right}"
        );
        assert!(
            top.abs_diff(64) > 9 && top.abs_diff(64).abs_diff(746 - bottom) <= 2,
            "{top} to {bottom}"
        );
        let [left, top, right, bottom] =
            reach(&drawn(scenes::pull_request_565(), [900.0, 500.0]), 44);
        // In a flat one the height does, with 8 free above and 18 below, for a name.
        assert!(
            top.abs_diff(52) <= 1 && bottom.abs_diff(397) <= 1,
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
            top.abs_diff(52) <= 1 && bottom.abs_diff(397) <= 1,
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
            let picture = window.harness.render().unwrap();
            let picture = without_the_texts_around(&picture, pixels_per_point as u32);
            areas(&picture, look::BROKEN_EDGE, 1)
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
            .with_context_setup(|ctx| ctx.set_fonts(look::fonts()))
            .build_ui_state(
                |ui, strata: &mut Strata| {
                    ui.set_clip_rect(place);
                    ui.scope_builder(egui::UiBuilder::new().max_rect(place), |ui| {
                        strata.show(ui, &BTreeSet::new());
                    });
                },
                Strata::new(scenes::pull_request_565(), step(1, &[])),
            );
        let picture = harness.render().unwrap();
        let there = image::imageops::crop_imm(&picture, 300, 40, 580, 840).to_image();
        let alone = drawn(scenes::pull_request_565(), PANE);
        assert!(are_alike(&there, &alone));
    }

    #[test]
    fn in_a_narrow_pane_the_legend_is_whole_and_the_map_begins_below_it() {
        let mut window = window(scenes::pull_request_565(), [280.0, 400.0], 1.0);
        let texts = texts(&window);
        for (words, place) in &texts[..6] {
            assert!(place.right() <= 264.0, "{words}: {place}");
        }
        assert!(texts[5].1.bottom() < 92.0);
        let [_, top, ..] = reach(&window.harness.render().unwrap(), 104);
        assert!((112..150).contains(&top), "{top}");
    }

    #[test]
    fn given_a_window_too_small_for_a_map_when_drawn_then_there_is_no_map() {
        for size in [[580.0, 140.0], [20.0, 840.0], [10.0, 10.0]] {
            let picture = map(scenes::pull_request_565(), size);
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
            let picture = map(scenes::empty_sheets(names), PANE);
            assert_eq!(areas(&picture, look::SHEET, 1000), names.len(), "{names:?}");
        }
    }

    #[test]
    fn every_block_of_the_scene_is_drawn() {
        let picture = map(scenes::crowd(30, 30, 30), [1160.0, 1680.0]);
        // Code changed in all Files and Functions, and in the root alone of the Packages.
        assert_eq!(areas(&picture, look::CHANGED_EDGE, 100), 61);
        assert_eq!(areas(&picture, look::UNTOUCHED, 100), 90);
    }
}

mod large_maps {
    use super::*;

    #[test]
    fn a_scene_of_300_blocks_draws_each_of_them() {
        let picture = map(scenes::crowd(100, 100, 100), [1600.0, 4800.0]);
        // None of the code is in the current Step.
        assert_eq!(areas(&picture, look::CHANGED_EDGE, 100), 201);
        assert_eq!(areas(&picture, look::UNTOUCHED, 100), 300);
    }

    /// So many rows on each Plate, all of low Blocks, in a picture so tall that each has room.
    fn low_blocks_stand_clear_of_their_sheet(rows: u32) {
        let mut scene = scenes::crowd(5 * rows, 3 * rows, 3 * rows);
        for block in &mut scene.blocks {
            block.height = 0.75;
        }
        let picture = map(scene, [800.0, 8000.0]);
        assert_eq!(areas(&picture, look::UNTOUCHED, 50) as u32, 11 * rows);
    }

    #[test]
    fn sixty_rows_of_low_blocks_stand_clear_of_their_sheet() {
        low_blocks_stand_clear_of_their_sheet(60);
    }

    #[test]
    fn two_hundred_rows_of_low_blocks_stand_clear_of_their_sheet() {
        low_blocks_stand_clear_of_their_sheet(200);
    }
}

mod names {
    use super::*;
    use PlateName::{Files, Functions, Packages};

    const PACKAGE: BlockState = BlockState::Package(PackageState::Untouched);

    /// One Block with this name, so wide and so deep. It is not selected.
    fn named(state: BlockState, name: &str, room: [f64; 2]) -> Window {
        named_on(Files, state, name, room)
    }

    fn named_on(plate: PlateName, state: BlockState, name: &str, room: [f64; 2]) -> Window {
        let mut scene = scenes::one_block(state);
        scene.plates[0].name = plate;
        let block = &mut scene.blocks[0];
        block.plate = plate;
        block.label = Label::new(plate, name, name);
        [block.width, block.depth] = room;
        window(scene, PANE, 1.0)
    }

    fn removed() -> [BlockState; 3] {
        [
            BlockState::Package(PackageState::Removed(Kinds::of(Kind::Code))),
            BlockState::File {
                kind: Kind::Tests,
                is_removed: true,
            },
            BlockState::Function {
                edit: FunctionEdit::Removed,
                is_test: false,
            },
        ]
    }

    #[test]
    fn each_plate_has_its_name_and_an_empty_one_says_so() {
        let has = |scene: Scene, names: &[&str]| {
            let texts = texts(&window(scene, PANE, 1.0));
            for name in names {
                assert!(texts.iter().any(|(text, _)| text == name), "{name}");
            }
        };
        has(
            scenes::pull_request_565(),
            &["PACKAGES", "FILES", "FUNCTIONS IN RUST AND TYPESCRIPT"],
        );
        let empty = [Packages, Files, Functions];
        let none = [
            "PACKAGES: NONE",
            "FILES: NONE",
            "FUNCTIONS IN RUST AND TYPESCRIPT: NONE CHANGED",
        ];
        has(scenes::empty_sheets(&empty), &none);
    }

    #[test]
    fn in_the_narrowest_window_the_name_of_the_functions_plate_is_whole_in_the_first_view() {
        let without_functions = || {
            let mut scene = scenes::pull_request_565();
            scene.blocks.retain(|block| block.plate != Functions);
            scene
        };
        for (scene, name, size) in [
            (
                scenes::pull_request_565(),
                "FUNCTIONS IN RUST AND TYPESCRIPT",
                10.0,
            ),
            (
                without_functions(),
                "FUNCTIONS IN RUST AND TYPESCRIPT: NONE CHANGED",
                8.0,
            ),
        ] {
            // The map of a window 820 wide.
            let window = window(scene, [280.0, 840.0], 1.0);
            let texts = texts(&window);
            let (_, place) = texts.iter().find(|(text, _)| text == name).unwrap();
            assert!(place.min.x >= 0.0 && place.max.x <= 280.0, "{place}");
            assert_eq!(size_of(&window, name), Some(size));
        }
    }

    #[test]
    fn a_plates_name_that_would_be_on_a_block_at_either_end_is_left_out_of_the_first_view() {
        for (size, is_there) in [(PANE, true), ([280.0, 840.0], false)] {
            let window = window(scenes::pull_request_565(), size, 1.0);
            let texts = texts(&window);
            assert_eq!(texts.iter().any(|(text, _)| text == "FILES"), is_there);
            let plates = window.map().children().count();
            assert_eq!(plates, 3);
        }
    }

    #[test]
    fn the_outline_of_changed_code_is_narrower_where_its_name_has_no_room_beside_the_wide_one() {
        let code = BlockState::Package(PackageState::Changed(Kinds::of(Kind::Code)));
        // How many points of the outline's colour stand above each other in the middle of it.
        let line = |depth: f64| {
            let mut scene = scenes::one_block(code);
            let block = &mut scene.blocks[0];
            block.label = Label::new(Files, "bach", "bach");
            [block.width, block.depth] = [200.0, depth];
            let mut window = window(scene, PANE, 4.0);
            let picture = window.harness.render().unwrap();
            let (width, height) = picture.dimensions();
            let edge = |y: &u32| colour(&picture, width / 2, *y) == look::CHANGED_EDGE;
            let line = (64 * 4..height - 84 * 4).filter(edge).count();
            (size_of(&window, "bach"), line as f32 / 4.0 / 2.0)
        };
        let depths = (0..80).map(|i| 40.0 - 0.4 * f64::from(i));
        let lines: Vec<_> = depths.map(line).collect();
        let (with, without): (Vec<_>, Vec<_>) =
            lines.into_iter().partition(|(size, _)| size.is_some());
        let is_wide = |line: &f32| (2.5..=3.2).contains(line);
        let narrow = with.iter().filter(|(_, line)| !is_wide(line));
        let narrow: Vec<_> = narrow.collect();
        assert!(!narrow.is_empty() && narrow.len() < with.len());
        for (size, line) in narrow {
            assert!((1.5..=2.2).contains(line), "{line}");
            // It is there for small letters alone.
            assert!(*size <= Some(9.0), "{size:?}");
        }
        assert!(is_wide(&without[0].1), "{without:?}");
    }

    #[test]
    fn every_name_of_pull_request_565_is_on_the_map() {
        let scene = scenes::pull_request_565();
        let window = window(scene.clone(), PANE, 1.0);
        let texts = texts(&window);
        for block in &scene.blocks {
            let name = block.label.lines().collect::<Vec<_>>().join("\n");
            let is_there = |(text, _): &&(String, egui::Rect)| {
                let words = ["", "removed\n", "comment\n"];
                words.iter().any(|word| *text == format!("{word}{name}"))
            };
            assert!(texts.iter().any(|text| is_there(&text)), "{name}");
        }
    }

    #[test]
    fn a_name_is_in_the_middle_of_its_block() {
        let window = named(PACKAGE, "git", [100.0, 60.0]);
        let texts = texts(&window);
        let (_, place) = texts.iter().find(|(text, _)| text == "git").unwrap();
        let picture = { window }.harness.render().unwrap();
        // The top of the Block, whose colour is nowhere else below the legend.
        let block = |at: &(u32, u32)| at.1 > 64 && colour(&picture, at.0, at.1) == look::UNTOUCHED;
        let all = (0..840).flat_map(|y| (0..580).map(move |x| (x, y)));
        let points: Vec<_> = all.filter(block).collect();
        let middle = |of: fn(&(u32, u32)) -> u32| {
            let (least, most) = (points.iter().map(of).min(), points.iter().map(of).max());
            (least.unwrap() + most.unwrap()) as f32 / 2.0
        };
        let block = egui::pos2(middle(|at| at.0), middle(|at| at.1));
        assert!((place.center() - block).length() < 3.0, "{place} {block}");
    }

    #[test]
    fn a_name_is_as_large_as_it_fits_and_left_out_when_it_fits_at_no_size() {
        let sizes = |rooms: &mut dyn Iterator<Item = [f64; 2]>| {
            let mut sizes: Vec<_> = rooms
                .map(|room| size_of(&named(PACKAGE, "polyphony", room), "polyphony"))
                .collect();
            sizes.dedup();
            sizes
        };
        let all = [Some(11.0), Some(10.0), Some(9.0), Some(8.0), None];
        assert_eq!(
            sizes(&mut (0..30).map(|i| [100.0 - 2.0 * f64::from(i), 60.0])),
            all
        );
        assert_eq!(
            sizes(&mut (0..30).map(|i| [150.0, 30.0 - f64::from(i)])),
            all
        );
    }

    #[test]
    fn a_name_is_only_as_large_as_the_room_that_is_drawn() {
        // The smallest Block on which it is 11 high, once in width and once in depth.
        let smallest = |room: fn(f64) -> [f64; 2]| {
            let rooms = (0..180).map(|i| room(100.0 - 0.5 * f64::from(i)));
            let windows = rooms.map(|room| named(PACKAGE, "polyphony", room));
            let large = windows.take_while(|window| size_of(window, "polyphony") == Some(11.0));
            let mut window = large.last().unwrap();
            let (_, label) = texts(&window)
                .into_iter()
                .find(|(text, _)| text == "polyphony")
                .unwrap();
            (window.harness.render().unwrap(), label)
        };
        let is_top = |picture: &RgbaImage, x: f32, y: f32| {
            colour(picture, x as u32, y as u32) == look::UNTOUCHED
        };
        let (picture, label) = smallest(|width| [width, 60.0]);
        let above = label.top() - 4.0;
        let wide = (0..580).filter(|x| is_top(&picture, *x as f32, above));
        let to_spare = wide.count() as f32 - label.width();
        assert!((-1.0..3.0).contains(&to_spare), "{to_spare} in width");

        let (picture, label) = smallest(|size| [200.0, 0.3 * size]);
        let beside = label.left() - 8.0;
        let deep = (64..750).filter(|y| is_top(&picture, beside, *y as f32));
        let to_spare = deep.count() as f32 - label.height();
        assert!((-1.0..3.0).contains(&to_spare), "{to_spare} in depth");
    }

    #[test]
    fn a_name_keeps_clear_of_the_line_around_its_block() {
        let size_on = |state, depth| size_of(&named(state, "bach", [200.0, depth]), "bach");
        let depths = (0..60).map(|i| 30.0 - 0.5 * f64::from(i));
        let large = depths.take_while(|depth| size_on(PACKAGE, *depth) == Some(11.0));
        let just_enough = large.last().unwrap();
        // The line around code that changed is wider.
        let code = BlockState::Package(PackageState::Changed(Kinds::of(Kind::Code)));
        assert!(size_on(code, just_enough) < Some(11.0));
        assert_eq!(size_on(code, just_enough + 9.0), Some(11.0));
    }

    #[test]
    fn a_removed_block_says_so_on_a_line_above_its_name() {
        for state in removed() {
            for name in ["bach", "server/scope_claims_of_a_routed_call.rs"] {
                let mut label = "removed".to_owned();
                let plate = plate_of(state);
                for line in Label::new(plate, name, name).lines() {
                    label = format!("{label}\n{line}");
                }
                let window = named_on(plate, state, name, [400.0, 70.0]);
                assert!(size_of(&window, &label).is_some(), "{state:?}, {label}");
            }
        }
        let window = named(PACKAGE, "bach", [400.0, 70.0]);
        assert!(texts(&window).iter().any(|(text, _)| text == "bach"));
    }

    #[test]
    fn only_a_function_of_code_with_a_changed_comment_has_the_word_comment_above_its_name() {
        for is_test in [false, true] {
            for (edit, words) in [
                (FunctionEdit::Added, "bach"),
                (FunctionEdit::Body, "bach"),
                (
                    FunctionEdit::DocOnly,
                    if is_test { "bach" } else { "comment\nbach" },
                ),
                (FunctionEdit::Removed, "removed\nbach"),
            ] {
                let state = BlockState::Function { edit, is_test };
                let window = named_on(Functions, state, "bach", [400.0, 70.0]);
                assert!(size_of(&window, words).is_some(), "{edit:?}, {is_test}");
            }
        }
    }

    #[test]
    fn a_name_stands_without_comment_where_both_have_no_room_and_never_without_removed_or_folded() {
        let texts = |edit, is_folded, depth| {
            let state = BlockState::Function {
                edit,
                is_test: false,
            };
            let mut window = named_on(Functions, state, "bach", [400.0, depth]);
            if is_folded {
                window.fold(&[scenes::file_id("a.rs")]);
            }
            ["bach", "comment\nbach"].map(|text| size_of(&window, text).is_some())
        };
        let depths = [15.0, 20.0, 25.0, 30.0, 35.0, 40.0, 60.0];
        let comment = depths.map(|depth| texts(FunctionEdit::DocOnly, false, depth));
        for stage in [[false, false], [true, false], [false, true]] {
            assert!(comment.contains(&stage), "{comment:?}");
        }
        for (edit, is_folded) in [
            (FunctionEdit::Removed, false),
            (FunctionEdit::Removed, true),
            (FunctionEdit::DocOnly, true),
        ] {
            let all = depths.map(|depth| texts(edit, is_folded, depth));
            assert_eq!(all, [[false; 2]; 7], "{edit:?}, {is_folded}");
        }
    }

    #[test]
    fn a_folded_function_has_the_word_on_one_line_above_its_name() {
        for (edit, word) in [
            (FunctionEdit::Body, "folded"),
            (FunctionEdit::DocOnly, "folded"),
            (FunctionEdit::Removed, "removed, folded"),
        ] {
            let state = BlockState::Function {
                edit,
                is_test: false,
            };
            let mut window = named_on(Functions, state, "bach", [400.0, 70.0]);
            window.fold(&[scenes::file_id("a.rs")]);
            let mut shapes = window.harness.output().shapes.iter();
            let color = shapes.find_map(|clipped| match &clipped.shape {
                egui::Shape::Text(text) if text.galley.text() == format!("{word}\nbach") => {
                    Some(text.galley.job.sections[0].format.color)
                }
                _ => None,
            });
            assert_eq!(color, Some(Color32::from_rgb(0xC6, 0xD0, 0xDC)), "{word}");
        }
    }

    #[test]
    fn the_legend_has_every_look_in_words() {
        let words = [
            "code changed, in this step",
            "code changed, in another step",
            "tests changed",
            "paper trail",
            "removed",
            "untouched",
        ];
        let texts = texts(&window(scenes::empty_sheets(&[]), PANE, 1.0));
        let legend: Vec<_> = texts.iter().map(|(text, _)| text.as_str()).collect();
        assert_eq!(legend[..6], words);
    }
}

mod security {
    use super::*;

    #[test]
    fn a_mark_in_a_name_is_a_sign_on_its_block_and_adds_no_line() {
        for state in [
            BlockState::Package(PackageState::Untouched),
            BlockState::File {
                kind: Kind::Code,
                is_removed: false,
            },
            BlockState::Function {
                edit: FunctionEdit::Body,
                is_test: false,
            },
        ] {
            for mark in [
                '\n',
                '\r',
                '\t',
                '\u{0}',
                '\u{85}',
                '\u{AD}',
                '\u{34F}',
                '\u{61C}',
                '\u{115F}',
                '\u{17B4}',
                '\u{180E}',
                '\u{200B}',
                '\u{200F}',
                '\u{2028}',
                '\u{2029}',
                '\u{202E}',
                '\u{2066}',
                '\u{2069}',
                '\u{3164}',
                '\u{FE0F}',
                '\u{FEFF}',
                '\u{FFA0}',
                '\u{FFF0}',
                '\u{1BCA0}',
                '\u{1D173}',
                '\u{E0041}',
            ] {
                let mut scene = scenes::one_block(state);
                let name = format!("ab{mark}cd");
                scene.plates[0].name = plate_of(state);
                let block = &mut scene.blocks[0];
                block.plate = plate_of(state);
                block.label = Label::new(block.plate, &name, &name);
                assert_eq!(block.label.lines().count(), 1);
                let mut window = focused(scene, step(1, &["a.rs"]));
                for _ in 0..2 {
                    let texts = texts(&window);
                    let is_there = texts.iter().any(|(text, _)| text == "ab\u{FFFD}cd");
                    assert!(is_there, "{state:?}, {mark:?}: {texts:?}");
                    // And once more on a turned map from nearer.
                    window
                        .harness
                        .key_press_modifiers(Modifiers::SHIFT, Key::ArrowLeft);
                    window.harness.key_press(Key::Plus);
                    window.harness.run();
                }
            }
        }
    }

    #[test]
    fn a_mark_in_a_name_is_its_number_below_the_map_and_in_the_tree() {
        for plate in [PlateName::Packages, PlateName::Files, PlateName::Functions] {
            for (mark, number) in [
                ('\n', "[U+000A]"),
                ('\u{200B}', "[U+200B]"),
                ('\u{2028}', "[U+2028]"),
                ('\u{202E}', "[U+202E]"),
                ('\u{E0041}', "[U+E0041]"),
            ] {
                let mut scene = scenes::one_block(BlockState::Package(PackageState::Untouched));
                let name = format!("ab{mark}cd");
                scene.plates[0].name = plate;
                scene.blocks[0].plate = plate;
                scene.blocks[0].label = Label::new(plate, &name, &name);
                let window = window_at(scene, step(1, &["a.rs"]), PANE, 1.0);
                let words = format!("ab{number}cd, untouched, in this step");
                let below = format!("{plate}: {words}");
                assert_eq!(window.items(), [(words, true)]);
                assert!(texts(&window).iter().any(|(text, _)| *text == below));
            }
        }
    }

    #[test]
    fn letters_and_signs_of_any_script_stay_as_they_are() {
        let name = "é_ß-ж.中/😀";
        let mut scene = scenes::one_block(BlockState::Package(PackageState::Untouched));
        scene.blocks[0].label = Label::new(PlateName::Packages, name, name);
        let texts = texts(&window(scene, PANE, 1.0));
        assert!(texts.iter().any(|(text, _)| text == name), "{texts:?}");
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

    /// How a Function that changed or was removed is drawn while its change is folded.
    const FOLDED: [FunctionEdit; 2] = [FunctionEdit::Body, FunctionEdit::Removed];

    fn picture(state: BlockState) -> RgbaImage {
        let mut window = window_reading(scenes::one_block(state), PANE);
        without_the_texts_around(&window.harness.render().unwrap(), 1)
    }

    /// The same while the change with its id is folded.
    fn folded(state: BlockState) -> RgbaImage {
        let mut window = window_reading(scenes::one_block(state), PANE);
        window.fold(&["a.rs"].map(scenes::file_id));
        without_the_texts_around(&window.harness.render().unwrap(), 1)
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
        let [changed, removed] = FOLDED.map(|edit| folded(function(edit, false)));
        let top = Color32::from_rgb(0x33, 0x44, 0x5C);
        assert!(areas(&changed, top, 500) >= 1);
        assert_eq!(areas(&removed, top, 1), 0);
        // Both have the dotted outline.
        let edge = Color32::from_rgb(0x7F, 0x91, 0xA8);
        for picture in [changed, removed] {
            assert!(areas(&picture, edge, 1) > 20);
            assert_eq!(areas(&picture, look::BROKEN_EDGE, 1), 0);
        }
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
        let wide = PANE.map(|size| 4.0 * size);
        let mut window = window_reading(scenes::one_block(CODE), wide);
        let picture = without_the_texts_around(&window.harness.render().unwrap(), 1);
        assert_eq!(areas(&picture, darkened(0.74), 100), 1);
        assert_eq!(areas(&picture, darkened(0.58), 20), 1);
    }

    #[test]
    fn the_ten_looks_differ_in_grey_too() {
        let looks = [CODE, TESTS, PAPER_TRAIL, REMOVED, UNTOUCHED].map(picture);
        let folded = FOLDED.map(|edit| folded(function(edit, false)));
        // The changed ones in another Step, and those of a comment alone.
        let elsewhere = |state| map(scenes::one_block(state), PANE);
        let comment = function(FunctionEdit::DocOnly, false);
        let more = [elsewhere(CODE), picture(comment), elsewhere(comment)];
        let looks = looks.into_iter().chain(folded).chain(more);
        let grey: Vec<_> = looks
            .map(|look| image::imageops::grayscale(&look))
            .collect();
        for (i, one) in grey.iter().enumerate() {
            for (j, other) in grey.iter().enumerate().skip(i + 1) {
                let pairs = one.pixels().zip(other.pixels());
                let clear = pairs.filter(|(a, b)| a.0[0].abs_diff(b.0[0]) > 60);
                let clear = clear.count();
                assert!(clear > 100, "{i} and {j} differ in {clear} pixels");
            }
        }
    }

    #[test]
    fn the_looks_side_by_side_in_grey_match_the_stored_image() {
        // The upper sheet and the first four of the lowest are in the Step, and the last two of
        // those are folded. The sheet between has the Functions of another Step.
        let plates = [PlateName::Packages, PlateName::Files, PlateName::Functions];
        let mut scene = scenes::empty_sheets(&plates);
        let [body, removed] = FOLDED.map(|edit| function(edit, false));
        let comment = function(FunctionEdit::DocOnly, false);
        let rows = [
            (
                PlateName::Packages,
                vec![CODE, TESTS, PAPER_TRAIL, REMOVED, UNTOUCHED],
            ),
            (PlateName::Files, vec![body, comment, removed]),
            (
                PlateName::Functions,
                vec![body, comment, body, removed, UNTOUCHED],
            ),
        ];
        for (plate, looks) in rows {
            for (state, place) in looks.into_iter().zip(0..) {
                let mut block = scenes::one_block(state).blocks.remove(0);
                block.id = scenes::file_id(&format!("{plate} {place}"));
                block.plate = plate;
                if plate == PlateName::Files {
                    block.parent = None;
                }
                block.x = 5.0 + 158.0 * f64::from(place);
                block.width = 145.0;
                scene.blocks.push(block);
            }
        }
        let mut window = window_reading(scene, PANE);
        window.fold(&["Functions 2", "Functions 3"].map(scenes::file_id));
        let picture = window.harness.render().unwrap();
        let grey = image::DynamicImage::from(image::imageops::grayscale(&picture)).to_rgba8();
        assert_matches_stored(&grey, window.is_the_gates_driver, "looks-in-grey");
    }

    #[test]
    fn every_state_is_drawn_as_one_of_the_looks() {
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
            image::imageops::crop_imm(&picture, 200, 306, 180, 100).to_image()
        };
        for (like, states) in &looks {
            let like = block(*like);
            for state in states {
                assert!(block(*state) == like, "{state:?}");
            }
        }
        let cut =
            |picture: RgbaImage| image::imageops::crop_imm(&picture, 200, 306, 180, 100).to_image();
        let folded = |edit, is_test| cut(folded(function(edit, is_test)));
        let [changed, removed] = FOLDED.map(|edit| folded(edit, false));
        for edit in [
            FunctionEdit::Added,
            FunctionEdit::Signature,
            FunctionEdit::DocOnly,
        ] {
            assert!(folded(edit, false) == changed, "{edit:?}");
            assert!(folded(edit, true) == changed, "{edit:?}, a test");
        }
        assert!(folded(FunctionEdit::Removed, true) == removed);
        // The id of a File is that of its lines outside every Function too.
        for state in [CODE, REMOVED, UNTOUCHED] {
            assert!(
                cut(super::the_look_of_a_block::folded(state)) == block(state),
                "{state:?}"
            );
        }
        let looks = [CODE, TESTS, PAPER_TRAIL, REMOVED, UNTOUCHED].map(block);
        let looks: Vec<_> = looks.into_iter().chain([changed, removed]).collect();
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

/// #565 at Step 1, with the focus on the map.
fn focused(scene: Scene, step: CurrentStep) -> Window {
    let mut window = window_at(scene, step, PANE, 1.0);
    window.map().focus();
    window.harness.run();
    window
}

impl Window {
    fn node(&self, is_it: impl Fn(&egui_kittest::Node<'_>) -> bool) -> egui_kittest::Node<'_> {
        let mut nodes = self.harness.root().children_recursive();
        nodes.find(is_it).expect("it is in the tree")
    }

    fn map(&self) -> egui_kittest::Node<'_> {
        self.node(|node| node.accesskit_node().role() == Role::ListBox)
    }

    /// The items of the list with this said of them.
    fn items(&self) -> Vec<(String, bool)> {
        let nodes = self.harness.root().children_recursive();
        let items = nodes.filter(|node| node.accesskit_node().role() == Role::ListBoxOption);
        let said = items.map(|node| {
            let node = node.accesskit_node();
            (node.label().unwrap(), node.is_selected().unwrap())
        });
        said.collect()
    }

    /// The one item that is said to be selected.
    fn selected(&self) -> String {
        let mut selected = self
            .items()
            .into_iter()
            .filter(|(_, is_selected)| *is_selected);
        let (words, _) = selected.next().expect("one is selected");
        assert_eq!(selected.next(), None);
        words
    }

    /// Where each Block is, by its words.
    fn places(&self) -> Vec<(String, egui::Rect)> {
        let nodes = self.harness.root().children_recursive();
        let items = nodes.filter(|node| node.accesskit_node().role() == Role::ListBoxOption);
        let place =
            |node: egui_kittest::Node<'_>| (node.accesskit_node().label().unwrap(), node.rect());
        items.map(place).collect()
    }

    fn press(&mut self, key: Key) {
        self.harness.key_press(key);
        self.harness.run();
    }

    /// The changes with these ids are folded now, and no other.
    fn fold(&mut self, ids: &[BlockId]) {
        self.harness.state_mut().folded = ids.iter().cloned().collect();
        self.harness.run();
    }

    /// Where the middle of this Block's top is.
    fn place_of(&self, words: &str) -> egui::Pos2 {
        let item = self.node(|node| node.accesskit_node().label().as_deref() == Some(words));
        item.rect().center()
    }

    /// Clicks so many times, fast.
    fn click(&mut self, at: egui::Pos2, times: usize) {
        self.clicks(&vec![at; times]);
    }

    /// Clicks at each of these points, fast.
    fn clicks(&mut self, points: &[egui::Pos2]) {
        for at in points {
            self.harness.hover_at(*at);
            for pressed in [true, false] {
                self.harness.event(press_at(*at, pressed));
            }
        }
        self.harness.run();
    }

    /// On the way down from here, the last point of what is drawn, the first one of the sheet, and
    /// one a little inside of what comes then.
    fn edges_below(&mut self, from: egui::Pos2) -> [egui::Pos2; 3] {
        let picture = self.harness.render().unwrap();
        let points = (1..60).map(|i| from + egui::vec2(0.0, i as f32));
        let is_sheet = |at: &egui::Pos2| colour(&picture, at.x as u32, at.y as u32) == look::SHEET;
        let mut below = points.skip_while(|at| !is_sheet(at));
        let beside = below.next().unwrap();
        let next = below.find(|at| !is_sheet(at)).unwrap();
        let little = egui::vec2(0.0, 1.0);
        [beside - 2.0 * little, beside, next + little]
    }
}

/// The words of the first Block that has this in them.
fn said_of(window: &Window, part: &str) -> String {
    let mut items = window.items().into_iter();
    items.find(|(words, _)| words.contains(part)).unwrap().0
}

/// The main button goes down or up.
fn press_at(pos: egui::Pos2, pressed: bool) -> egui::Event {
    egui::Event::PointerButton {
        pos,
        button: egui::PointerButton::Primary,
        pressed,
        modifiers: Modifiers::NONE,
    }
}

/// A key that goes down.
fn key(key: Key, modifiers: Modifiers) -> egui::Event {
    egui::Event::Key {
        key,
        physical_key: None,
        pressed: true,
        repeat: false,
        modifiers,
    }
}

mod the_current_step {
    use super::*;

    /// The Blocks of #565 that are in each of its Steps, by the ends of their full names.
    const BLOCKS: [&[&str]; 3] = [
        &[
            "counterpoint",
            "calls.rs",
            "claims_for_call",
            "claims_for_routed",
        ],
        &[
            "counterpoint",
            "counterpoint-wasm",
            "@polyphony/counterpoint",
            "calls_behaviour.rs",
            "entry_points.rs",
            "acceptance.test.ts",
            "policy.test.ts",
            "security.test.ts",
            "the_scope_is_the_tools",
            "_scopes_and_times_are_the_routed_motifs",
            "their_audience_follows_the_tool",
            "their_audience_and_scope_follow_the_tool",
            "a_write_tool_refuses_them",
            "counterpoints_call_rules_apply",
        ],
        &[
            "(root)",
            "GLOSSARY.md",
            "FU-0878-claims-carry-only-the-tools-scope.md",
            "CTR-0011.md",
            "threat-model.md",
        ],
    ];

    fn at_step(number: u32) -> Window {
        window_at(scenes::pull_request_565(), step_of_565(number), PANE, 1.0)
    }

    /// The places of the numbers and dots of a Step.
    fn grounds(window: &Window) -> Vec<egui::Rect> {
        let shapes = window.harness.output().shapes.iter();
        let grounds = shapes.filter_map(|clipped| match &clipped.shape {
            egui::Shape::Rect(rect) if rect.fill == look::MAIN_BUTTON => Some(rect.rect),
            _ => None,
        });
        grounds.collect()
    }

    /// Whether this Block is among those of the Step.
    fn is_of(names: &[&str], name: &str) -> bool {
        // `counterpoint` is the end of other names too.
        let is_it = |end: &&str| match *end {
            "counterpoint" => name == "counterpoint",
            end => name.ends_with(end),
        };
        names.iter().any(is_it)
    }

    #[test]
    fn every_block_of_the_step_has_its_number_on_its_corner_and_no_other_block() {
        // One window that the Marker leads from Step to Step.
        let mut window = at_step(1);
        for (number, names) in (1..).zip(BLOCKS) {
            if number > 1 {
                window.harness.state_mut().strata.go_to(step_of_565(number));
                window.harness.run();
            }
            let texts = texts(&window);
            let is_number = |(text, _): &&(String, egui::Rect)| *text == number.to_string();
            let numbers: Vec<_> = texts.iter().filter(is_number).collect();
            assert_eq!(numbers.len(), names.len(), "{number}");
            for block in &scenes::pull_request_565().blocks {
                let label = block.label.lines().collect::<Vec<_>>().join("\n");
                let (_, label) = texts
                    .iter()
                    .find(|(text, _)| text.ends_with(&label))
                    .unwrap();
                let is_beside = |at: egui::Rect| {
                    let way = label.center() - at.center();
                    way.x > 35.0 && way.x < 85.0 && way.y > 2.0 && way.y < 30.0
                };
                let has_it = numbers.iter().any(|(_, at)| is_beside(*at));
                let name = block.label.full();
                assert_eq!(has_it, is_of(names, name), "{name} in Step {number}");
            }
            let grounds = grounds(&window);
            assert_eq!(grounds.len(), numbers.len());
            for (ground, (_, number)) in grounds.iter().zip(numbers) {
                assert!((ground.height() - 14.0).abs() < 0.001);
                assert!(ground.shrink2(egui::vec2(3.0, 0.0)).contains_rect(*number));
            }
        }
    }

    /// The labels of the Blocks of changed code.
    const CODE: [&str; 4] = [
        "counterpoint",
        "calls.rs",
        "comment\nclaims_for_call",
        "claims_for_routed",
    ];

    /// The map in this Step with `(root)` selected, so that nothing but the Step differs.
    fn on_the_root(number: u32) -> Window {
        let mut window = focused(scenes::pull_request_565(), step_of_565(number));
        window.press(Key::PageUp);
        assert!(window.selected().starts_with("(root), "));
        window
    }

    #[test]
    fn code_is_filled_in_its_own_step_and_looks_untouched_but_for_its_outline_in_another() {
        // One window that the Marker leads from Step to Step and back.
        let mut window = on_the_root(1);
        for (number, top, letters) in [
            (1, look::CHANGED, look::TEXT),
            (2, look::UNTOUCHED, look::ON_MAP),
            (3, look::UNTOUCHED, look::ON_MAP),
            (1, look::CHANGED, look::TEXT),
        ] {
            window.harness.state_mut().strata.go_to(step_of_565(number));
            window.harness.run();
            let shapes = window.harness.output().shapes.clone();
            let picture = window.harness.render().unwrap();
            for name in CODE {
                let mut shapes = shapes.iter();
                let (at, colour_of_text) = shapes
                    .find_map(|clipped| match &clipped.shape {
                        egui::Shape::Text(text) if text.galley.text() == name => {
                            let place = text.galley.rect.translate(text.pos.to_vec2());
                            let colour = text.galley.job.sections[0].format.color;
                            Some((place.center_bottom(), colour))
                        }
                        _ => None,
                    })
                    .unwrap_or_else(|| panic!("{name} in Step {number}"));
                assert_eq!(colour_of_text, letters, "{name} in Step {number}");
                let under = colour(&picture, at.x as u32, at.y as u32);
                assert_eq!(under, top, "{name} in Step {number}");
            }
            // At Step 1 that is all of it, as the next test shows.
            let filled = areas(&without_the_texts_around(&picture, 1), look::CHANGED, 1);
            assert_eq!(filled > 0, number == 1);
        }
    }

    #[test]
    fn nothing_else_on_the_map_differs_from_step_to_step_but_the_numbers() {
        let of = |number| {
            let mut window = on_the_root(number);
            let code = window.items().into_iter().map(|(words, _)| words);
            let code = code.filter(|words| {
                let is_code = |name: &&str| words.contains(name.rsplit('\n').next().unwrap());
                CODE[1..].iter().any(is_code) || words.starts_with("counterpoint,")
            });
            let places = code.map(|words| {
                let is_it = |node: &egui_kittest::Node<'_>| {
                    node.accesskit_node().label().as_deref() == Some(&words)
                };
                window.node(is_it).rect().expand(1.0)
            });
            let places: Vec<_> = places.collect();
            assert_eq!(places.len(), 4);
            let numbers = grounds(&window);
            (window.harness.render().unwrap(), places, numbers)
        };
        let (first, code, numbers) = of(1);
        for number in [2, 3] {
            let (other, _, others) = of(number);
            let numbers: Vec<_> = numbers.iter().chain(&others).collect();
            for (x, y, pixel) in first.enumerate_pixels() {
                let at = egui::pos2(x as f32 + 0.5, y as f32 + 0.5);
                let is_a_number = numbers.iter().any(|ground| ground.expand(1.0).contains(at));
                // Below the map it says what is selected.
                if !(legend(580)..756).contains(&y) || is_a_number {
                    continue;
                }
                let is = other.get_pixel(x, y);
                if code.iter().any(|place| place.contains(at)) {
                    // The outline is the same.
                    let edge = look::CHANGED_EDGE.to_array();
                    assert_eq!(pixel.0 == edge, is.0 == edge, "Step {number}, {at}");
                } else {
                    let mut parts = pixel.0.iter().zip(is.0);
                    let is_alike = parts.all(|(one, other)| one.abs_diff(other) <= 2);
                    assert!(is_alike, "Step {number}, {at}: {pixel:?} and {is:?}");
                }
            }
        }
    }

    #[test]
    fn a_change_of_the_comment_alone_is_called_so_unless_it_is_folded() {
        for number in 1..=3 {
            let texts = texts(&at_step(number));
            let of = |name: &str| -> Vec<String> {
                let its = texts.iter().filter(|(text, _)| text.ends_with(name));
                let its = its.map(|(text, _)| text.clone());
                its.filter(|text| !text.contains(':')).collect()
            };
            assert_eq!(of("claims_for_call"), ["comment\nclaims_for_call"]);
            assert_eq!(of("claims_for_routed"), ["claims_for_routed"]);
        }
        let mut window = focused(scenes::pull_request_565(), step_of_565(1));
        window.press(Key::PageDown);
        window.fold(&[window.harness.state().strata.selected().cloned().unwrap()]);
        let texts = texts(&window);
        assert!(
            texts
                .iter()
                .any(|(text, _)| text == "folded\nclaims_for_call")
        );
        assert!(!texts.iter().any(|(text, _)| text.contains("comment\n")));
    }

    /// Six Functions of code, told apart by what needs no colour: the number, and how large a
    /// dash is, three pixels to the point.
    #[test]
    fn each_function_is_told_by_its_number_and_the_style_of_its_line_where_it_has_no_name() {
        let function = |edit| BlockState::Function {
            edit,
            is_test: false,
        };
        // From a Block with room for word and name to one with room for no letter.
        for depth in [60.0, 24.0, 12.0] {
            let told = |edit, number: &[&str], is_folded| {
                let mut scene = scenes::one_block(function(edit));
                [scene.blocks[0].width, scene.blocks[0].depth] = [200.0, depth];
                let mut window = window_at(scene, step(1, number), PANE, 3.0);
                if is_folded {
                    window.fold(&[scenes::file_id("a.rs")]);
                }
                let has_number = !grounds(&window).is_empty();
                let picture = window.harness.render().unwrap();
                let picture = without_the_texts_around(&picture, 3);
                let lines = [look::CHANGED_EDGE, look::BROKEN_EDGE, look::FOLDED_EDGE];
                let pixels = |line: &Color32| {
                    let of_it = |pixel: &&image::Rgba<u8>| pixel.0 == line.to_array();
                    picture.pixels().filter(of_it).count()
                };
                let line = lines.into_iter().max_by_key(pixels).unwrap();
                (has_number, pixels(&line) / areas(&picture, line, 12))
            };
            let (here, elsewhere) = (&["b.rs"][..], &[][..]);
            let body = told(FunctionEdit::Body, here, false);
            let comment = told(FunctionEdit::DocOnly, here, false);
            let folded = told(FunctionEdit::Body, here, true);
            let body_elsewhere = told(FunctionEdit::Body, elsewhere, false);
            let comment_elsewhere = told(FunctionEdit::DocOnly, elsewhere, false);
            let removed = told(FunctionEdit::Removed, elsewhere, false);
            let numbers = [
                body,
                comment,
                folded,
                body_elsewhere,
                comment_elsewhere,
                removed,
            ];
            let numbers = numbers.map(|(has_number, _)| has_number);
            assert_eq!(numbers, [true, true, true, false, false, false], "{depth}");
            // A line without a gap, and then ever smaller dashes.
            for (whole, long) in [(body.1, comment.1), (body_elsewhere.1, comment_elsewhere.1)] {
                assert!(whole > 10 * long, "{depth}: {whole} and {long}");
                assert!(4 * long > 5 * removed.1, "{depth}: {long} and {removed:?}");
            }
            assert!(
                removed.1 > 2 * folded.1,
                "{depth}: {removed:?} and {folded:?}"
            );
        }
    }

    #[test]
    fn a_number_of_two_digits_has_a_wider_ground() {
        let mut step = step_of_565(3);
        step.number = StepNumber::new(12).unwrap();
        let window = window_at(scenes::pull_request_565(), step, PANE, 1.0);
        let texts = texts(&window);
        let numbers: Vec<_> = texts.iter().filter(|(text, _)| text == "12").collect();
        assert_eq!(numbers.len(), 5);
        for (ground, (_, number)) in grounds(&window).iter().zip(numbers) {
            assert!(ground.shrink2(egui::vec2(3.0, 0.0)).contains_rect(*number));
        }
    }

    /// The words below the map aren't those of a label, so they are left out.
    #[test]
    fn a_name_has_the_same_place_and_size_with_and_without_a_number() {
        let names = |number: u32| -> Vec<_> {
            let scene = scenes::pull_request_565();
            let labels = scene.blocks.iter().map(|block| {
                let lines: Vec<_> = block.label.lines().map(str::to_owned).collect();
                lines.join("\n")
            });
            let labels: Vec<_> = labels.collect();
            let all = texts(&at_step(number)).into_iter();
            all.filter(|(text, _)| labels.iter().any(|label| text.ends_with(label)))
                .collect()
        };
        let first = names(1);
        assert_eq!(first.len(), 51);
        for number in [2, 3] {
            assert_eq!(names(number), first, "{number}");
        }
    }

    /// The small Blocks of a large Step can still be seen.
    #[test]
    fn a_small_block_has_a_dot_and_the_selected_one_its_number() {
        for functions in [100, 400] {
            let files = (0..40).map(|i| scenes::file_id(&format!("src/file_{i:03}.rs")));
            let step = CurrentStep {
                number: StepNumber::new(2).unwrap(),
                files: files.collect(),
            };
            let window = window_at(scenes::crowd(30, 60, functions), step, PANE, 1.0);
            let texts = texts(&window);
            let numbers: Vec<_> = texts.iter().filter(|(text, _)| text == "2").collect();
            assert_eq!(numbers.len(), 1);
            let grounds = grounds(&window);
            let (number, dots) = grounds.split_last().unwrap();
            assert!(number.contains_rect(numbers[0].1), "drawn over the dots");
            assert!(dots.len() > functions as usize, "{}", dots.len());
            for dot in dots {
                assert!(
                    dot.width() < 14.0 && (dot.width() - dot.height()).abs() < 0.01,
                    "{dot}"
                );
            }
        }
    }

    #[test]
    fn the_words_of_every_block_say_whether_it_is_in_this_step() {
        for (number, names) in (1..).zip(BLOCKS) {
            let window = at_step(number);
            let blocks = scenes::pull_request_565().blocks;
            assert_eq!(window.items().len(), blocks.len());
            for ((words, _), block) in window.items().iter().zip(&blocks) {
                let name = block.label.full();
                let is_in_it = words.ends_with(", in this step");
                assert_eq!(is_in_it, is_of(names, name), "{words} in Step {number}");
            }
        }
    }

    #[test]
    fn below_the_map_it_says_so_of_a_package_and_of_a_function_too() {
        let mut window = focused(scenes::pull_request_565(), step_of_565(1));
        let below = |window: &Window, plate: &str| {
            let mut texts = texts(window).into_iter();
            texts.find(|(text, _)| text.starts_with(plate)).unwrap().0
        };
        window.press(Key::PageDown);
        assert_eq!(
            below(&window, "Functions: "),
            "Functions: claims_for_call, only the comment above it changed, in this step"
        );
        window.press(Key::ArrowRight);
        window.fold(&[window.harness.state().strata.selected().cloned().unwrap()]);
        assert_eq!(
            below(&window, "Functions: "),
            "Functions: claims_for_routed, its code changed, folded, in this step"
        );
        window.press(Key::PageUp);
        window.press(Key::PageUp);
        assert_eq!(
            below(&window, "Packages: "),
            "Packages: (root), changed: paper trail"
        );
        window.press(Key::ArrowDown);
        assert_eq!(
            below(&window, "Packages: "),
            "Packages: counterpoint, changed: code, tests, in this step"
        );
        window.fold(&[]);
        window.harness.state_mut().strata.go_to(step_of_565(3));
        window.harness.run();
        window.press(Key::PageDown);
        assert_eq!(
            below(&window, "Functions: "),
            "Functions: claims_for_routed, its code changed"
        );
    }

    #[test]
    fn a_removed_file_brings_its_functions_and_its_package_into_the_step() {
        let mut scene = scenes::pull_request_565();
        for block in &mut scene.blocks {
            match &mut block.state {
                BlockState::File { is_removed, .. } if block.label.full().ends_with(CALLS) => {
                    *is_removed = true;
                }
                BlockState::Function { edit, .. }
                    if block.parent == Some(scenes::file_id(CALLS)) =>
                {
                    *edit = FunctionEdit::Removed;
                }
                _ => {}
            }
        }
        let window = window_at(scene, step(1, &[CALLS]), PANE, 1.0);
        let words = window.items().into_iter().map(|(words, _)| words);
        let in_it: Vec<_> = words
            .filter(|words| words.ends_with(", in this step"))
            .collect();
        assert_eq!(
            in_it,
            [
                "counterpoint, changed: code, tests, in this step",
                "crates/counterpoint/src/calls.rs, removed: code, in this step",
                "claims_for_call, function removed, in this step",
                "claims_for_routed, function removed, in this step",
            ]
        );
        assert_eq!(grounds(&window).len(), 4);
    }

    #[test]
    fn a_step_without_files_has_no_block() {
        let window = window_at(scenes::pull_request_565(), step(1, &[]), PANE, 1.0);
        assert_eq!(grounds(&window), []);
        let is_in_it = |(words, _): &(String, bool)| words.contains("in this step");
        assert!(!window.items().iter().any(is_in_it));
    }
}

mod the_selection {
    use super::scenes::file_id;
    use super::*;

    fn at_calls() -> Window {
        focused(scenes::pull_request_565(), step(1, &[CALLS]))
    }

    #[test]
    fn the_keys_move_it_while_the_map_has_the_focus() {
        let mut window = at_calls();
        assert!(window.selected().contains("calls.rs"));
        let mut walk = vec![];
        for key in [
            Key::ArrowRight,
            Key::ArrowDown,
            Key::ArrowLeft,
            Key::ArrowUp,
            Key::PageDown,
            Key::PageUp,
            Key::PageUp,
        ] {
            window.press(key);
            walk.push(window.selected());
        }
        let tests = |path: &str| format!("{path}, changed: tests");
        let calls = format!("{CALLS}, changed: code, in this step");
        let expected = [
            tests("crates/counterpoint/tests/calls_behaviour.rs"),
            tests("edge/packages/counterpoint/test/policy.test.ts"),
            tests("edge/packages/counterpoint/test/acceptance.test.ts"),
            calls.clone(),
            "claims_for_call, only the comment above it changed, in this step".to_owned(),
            calls,
            "(root), changed: paper trail".to_owned(),
        ];
        assert_eq!(walk, expected);
        for with in [
            Modifiers::SHIFT,
            Modifiers::ALT,
            Modifiers::CTRL,
            Modifiers::COMMAND,
        ] {
            for key in [Key::ArrowDown, Key::PageDown, Key::Enter] {
                window.harness.key_press_modifiers(with, key);
                window.harness.run();
                assert_eq!(window.selected(), walk[6], "{with:?}");
            }
        }
        assert_eq!(window.harness.state().activated, []);
    }

    #[test]
    fn without_the_focus_no_key_does_anything() {
        let mut window = window_at(scenes::pull_request_565(), step(1, &[CALLS]), PANE, 1.0);
        for key in [Key::ArrowRight, Key::PageUp, Key::Enter, Key::Space] {
            window.press(key);
        }
        assert!(window.selected().contains("calls.rs"));
        assert_eq!(window.harness.state().activated, []);
    }

    /// The map with a button above, below, left and right of it.
    fn among_buttons() -> Harness<'static, Strata> {
        let state = create_render_state(
            default_wgpu_setup(),
            egui_wgpu::RendererOptions::PREDICTABLE,
        );
        strata::set_up(&state);
        Harness::builder()
            .with_size([580.0, 900.0])
            .renderer(WgpuTestRenderer::from_render_state(state))
            .with_context_setup(|ctx| ctx.set_fonts(look::fonts()))
            .build_ui_state(
                |ui, strata: &mut Strata| {
                    _ = ui.button("before");
                    let left = ui.cursor().min;
                    let at = |x| left + egui::vec2(x, 0.0);
                    let map = egui::Rect::from_min_size(at(60.0), egui::vec2(440.0, 700.0));
                    ui.scope_builder(egui::UiBuilder::new().max_rect(map), |ui| {
                        strata.show(ui, &BTreeSet::new());
                        assert!(
                            ui.cursor().min.y >= map.max.y,
                            "the next thing is below the map"
                        );
                    });
                    _ = ui.button("after");
                    for (x, name) in [(0.0, "left"), (510.0, "right")] {
                        let place = egui::Rect::from_min_size(at(x), egui::vec2(50.0, 700.0));
                        ui.put(place, egui::Button::new(name));
                    }
                },
                Strata::new(scenes::pull_request_565(), step(1, &[CALLS])),
            )
    }

    /// What has the focus after this key.
    fn focus_after(harness: &mut Harness<'_, Strata>, key: Key) -> String {
        harness.key_press(key);
        harness.run();
        let mut nodes = harness.root().children_recursive();
        let focused = nodes.find(egui_kittest::Node::is_focused).unwrap();
        focused.accesskit_node().label().unwrap()
    }

    #[test]
    fn tab_takes_the_focus_to_the_map_as_a_whole_and_away_from_it() {
        let mut harness = among_buttons();
        let walk = [Key::Tab; 3].map(|key| focus_after(&mut harness, key));
        // The list has the focus, and says so of its selected item.
        let item = format!("{CALLS}, changed: code, in this step");
        assert_eq!(walk, ["before", &item, "after"]);
    }

    #[test]
    fn no_arrow_takes_the_focus_away_from_the_map() {
        for key in [
            Key::ArrowLeft,
            Key::ArrowRight,
            Key::ArrowUp,
            Key::ArrowDown,
        ] {
            let mut harness = among_buttons();
            harness.run();
            focus_after(&mut harness, Key::Tab);
            focus_after(&mut harness, Key::Tab);
            for _ in 0..8 {
                let focused = focus_after(&mut harness, key);
                assert!(focused.contains(", changed: "), "{key:?} went to {focused}");
            }
        }
    }

    #[test]
    fn the_map_with_the_focus_has_a_line_around_it() {
        let corner = |window: &mut Window| colour(&window.harness.render().unwrap(), 0, 400);
        let mut window = window(scenes::pull_request_565(), PANE, 1.0);
        assert_eq!(corner(&mut window), look::MAP);
        window.press(Key::Tab);
        assert_eq!(corner(&mut window), look::SELECTED);
    }

    #[test]
    fn return_gives_the_selected_block_once_a_press() {
        let mut window = at_calls();
        let key = |pressed, repeat| egui::Event::Key {
            key: Key::Enter,
            physical_key: None,
            pressed,
            repeat,
            modifiers: Modifiers::NONE,
        };
        for event in [
            key(true, false),
            key(true, true),
            key(true, true),
            key(false, false),
        ] {
            window.harness.event(event);
            window.harness.run();
        }
        assert_eq!(window.harness.state().activated, [file_id(CALLS)]);
        window.press(Key::ArrowRight);
        window.press(Key::Enter);
        let selected = window.harness.state().strata.selected().cloned().unwrap();
        assert_ne!(selected, file_id(CALLS));
        assert_eq!(window.harness.state().activated, [file_id(CALLS), selected]);
    }

    #[test]
    fn space_on_a_file_or_a_package_does_nothing() {
        let mut window = at_calls();
        for words in ["calls.rs", "(root)"] {
            window.press(Key::Space);
            assert!(window.selected().contains(words));
            window.press(Key::PageUp);
        }
        assert_eq!(window.harness.state().activated, []);
        assert_eq!(window.harness.state().switched, []);
    }

    #[test]
    fn space_gives_the_function_once_a_press_in_the_order_of_the_keys() {
        let mut window = at_calls();
        window.press(Key::PageDown);
        let id = |window: &Window| window.harness.state().strata.selected().cloned().unwrap();
        let call = id(&window);
        assert!(window.selected().starts_with("claims_for_call, "));
        let key = |pressed, repeat| egui::Event::Key {
            key: Key::Space,
            physical_key: None,
            pressed,
            repeat,
            modifiers: Modifiers::NONE,
        };
        for event in [
            key(true, false),
            key(true, true),
            key(true, true),
            key(false, false),
        ] {
            window.harness.event(event);
            window.harness.run();
        }
        assert_eq!(window.harness.state().switched, std::slice::from_ref(&call));
        // In one slow frame: it, the one beside it, and that one again.
        let keys = [Key::Space, Key::ArrowRight, Key::Space, Key::Space];
        let up = |key| egui::Event::Key {
            key,
            physical_key: None,
            pressed: false,
            repeat: false,
            modifiers: Modifiers::NONE,
        };
        let events = keys.map(|key| [super::key(key, Modifiers::NONE), up(key)]);
        let events = events.into_iter().flatten();
        window.harness.input_mut().events.extend(events);
        window.harness.run();
        let routed = id(&window);
        assert!(window.selected().starts_with("claims_for_routed, "));
        let expected = [call.clone(), call, routed.clone(), routed];
        assert_eq!(window.harness.state().switched, expected);
        for with in [Modifiers::SHIFT, Modifiers::ALT, Modifiers::CTRL] {
            window.harness.key_press_modifiers(with, Key::Space);
            window.harness.run();
        }
        assert_eq!(window.harness.state().switched, expected);
        assert_eq!(window.harness.state().activated, []);
    }

    /// Nothing else on the map moves or changes when a change is folded.
    #[test]
    fn a_folded_function_keeps_its_place_and_says_so_everywhere() {
        let mut window = at_calls();
        window.press(Key::PageDown);
        let places = |window: &Window| -> Vec<_> {
            let nodes = window.harness.root().children_recursive();
            let items = nodes.filter(|node| node.accesskit_node().role() == Role::ListBoxOption);
            items.map(|item| item.rect()).collect()
        };
        let before = (places(&window), window.items());
        let call = window.harness.state().strata.selected().cloned().unwrap();
        // The lines outside every Function have the id of the File.
        window.fold(&[call, file_id(CALLS)]);
        assert_eq!(places(&window), before.0);
        let words = "claims_for_call, only the comment above it changed, folded, in this step";
        assert_eq!(window.selected(), words);
        let texts: Vec<_> = texts(&window).into_iter().map(|(text, _)| text).collect();
        assert!(texts.contains(&format!("Functions: {words}")), "{texts:?}");
        assert!(
            texts.contains(&"folded\nclaims_for_call".to_owned()),
            "{texts:?}"
        );
        assert!(texts.contains(&"calls.rs".to_owned()), "{texts:?}");
        let changed: Vec<_> = window
            .items()
            .into_iter()
            .zip(before.1)
            .filter(|(now, before)| now != before)
            .collect();
        assert_eq!(changed.len(), 1, "{changed:?}");
        window.fold(&[]);
        let words = "claims_for_call, only the comment above it changed, in this step";
        assert_eq!(window.selected(), words);
    }

    #[test]
    fn a_click_only_selects_and_takes_the_focus() {
        let mut window = window_at(scenes::pull_request_565(), step(1, &[CALLS]), PANE, 1.0);
        for (i, (words, _)) in window.items().into_iter().enumerate().step_by(5) {
            let at = window.place_of(&words);
            window.click(at, 1);
            assert_eq!(window.selected(), words, "{i}");
            // Long enough for the next not to be a double click.
            window.harness.run_steps(40);
        }
        assert!(window.map().accesskit_node().is_focused_in_tree());
        assert_eq!(window.harness.state().activated, []);

        let before = (window.selected(), window.harness.state().clicked.clone());
        window.click(egui::pos2(300.0, 800.0), 2);
        let after = (window.selected(), window.harness.state().clicked.clone());
        assert_eq!(after, before);
        assert_eq!(window.harness.state().activated, []);
    }

    /// Also if it was selected before. A key that selects is no click, and neither is Return.
    #[test]
    fn a_click_gives_its_block_and_a_key_gives_none() {
        let mut window = at_calls();
        for key in [Key::PageDown, Key::ArrowRight, Key::Enter, Key::Space] {
            window.press(key);
        }
        assert_eq!(window.harness.state().clicked, []);
        let routed = window.harness.state().strata.selected().cloned().unwrap();
        let at = window.place_of(&window.selected());
        for count in 1..=3 {
            // Quick clicks are one choice, whether there are two or three.
            window.click(at, count);
            let expected = vec![routed.clone(); count];
            assert_eq!(window.harness.state().clicked, expected);
            window.harness.run_steps(40);
        }
    }

    #[test]
    fn a_key_after_a_click_in_one_frame_goes_from_the_block_that_was_clicked() {
        let mut window = at_calls();
        let pos =
            window.place_of("claims_for_call, only the comment above it changed, in this step");
        window.harness.hover_at(pos);
        window.harness.run();
        let events = &mut window.harness.input_mut().events;
        events.extend([
            press_at(pos, true),
            press_at(pos, false),
            key(Key::ArrowRight, Modifiers::NONE),
        ]);
        window.harness.run();
        let words = "claims_for_routed, its code changed, in this step";
        assert_eq!(window.selected(), words);
        // The one that was clicked is still told, and not the one beside it.
        let shown = window.harness.state();
        assert_eq!(shown.clicked.len(), 1);
        assert_ne!(shown.clicked.first(), shown.strata.selected());
    }

    #[test]
    fn a_double_click_gives_the_block_once() {
        let mut window = window_at(scenes::pull_request_565(), step(1, &[]), PANE, 1.0);
        let (words, _) = window
            .items()
            .into_iter()
            .find(|(words, _)| words.contains("calls.rs"))
            .unwrap();
        let at = window.place_of(&words);
        window.click(at, 2);
        assert_eq!(window.harness.state().activated, [file_id(CALLS)]);
    }

    #[test]
    fn only_the_first_of_quick_clicks_selects() {
        // Small, so that the next Block is near enough for a double click.
        let small = [340.0, 520.0];
        let mut window = window_at(scenes::pull_request_565(), step(1, &[]), small, 1.0);
        let first = said_of(&window, "calls.rs");
        let [own, _, other] = window.edges_below(window.place_of(&first));
        assert!((other - own).length() < 6.0, "{own} {other}");
        window.click(other, 1);
        assert_ne!(window.selected(), first);
        window.harness.run_steps(40);

        window.clicks(&[own, other]);
        assert_eq!(window.selected(), first);
        assert_eq!(window.harness.state().activated, [file_id(CALLS)]);

        window.harness.run_steps(40);
        window.clicks(&[own, own, other]);
        assert_eq!(window.selected(), first);
        assert_eq!(window.harness.state().activated.len(), 2);
    }

    #[test]
    fn a_second_click_that_is_all_in_one_frame_selects_nothing_either() {
        // Small, so that the next Block is near enough for a double click.
        let small = [340.0, 520.0];
        let mut window = window_at(scenes::pull_request_565(), step(1, &[]), small, 1.0);
        let first = said_of(&window, "calls.rs");
        let [own, _, other] = window.edges_below(window.place_of(&first));
        window.clicks(&[own]);
        window.harness.hover_at(other);
        window.harness.step();
        let presses = [true, false].map(|pressed| press_at(other, pressed));
        window.harness.input_mut().events.extend(presses);
        window.harness.run();
        assert_eq!(window.selected(), first);
        assert_eq!(window.harness.state().activated, [file_id(CALLS)]);
    }

    #[test]
    fn a_double_click_that_began_beside_the_blocks_gives_nothing() {
        let mut window = at_calls();
        let before = window.selected();
        let calls = window.place_of(&before);
        let [own, beside, _] = window.edges_below(calls);
        window.clicks(&[beside, own]);
        assert_eq!(window.selected(), before);
        assert_eq!(window.harness.state().activated, []);
        window.harness.run_steps(40);
        window.clicks(&[own, own]);
        assert_eq!(window.harness.state().activated, [file_id(CALLS)]);
    }

    #[test]
    fn two_clicks_in_one_slow_frame_are_a_double_click() {
        let mut window = window_at(scenes::pull_request_565(), step(1, &[]), PANE, 1.0);
        let words = said_of(&window, "calls.rs");
        let pos = window.place_of(&words);
        window.harness.hover_at(pos);
        window.harness.run();
        let presses = [true, false, true, false].map(|pressed| press_at(pos, pressed));
        window.harness.input_mut().events.extend(presses);
        window.harness.run();
        assert_eq!(window.selected(), words);
        assert_eq!(window.harness.state().activated, [file_id(CALLS)]);
    }

    #[test]
    fn with_nothing_selected_nothing_is_given_and_it_says_so() {
        let mut window = focused(scenes::empty_sheets(&[PlateName::Files]), step(1, &[]));
        for key in [Key::ArrowDown, Key::PageUp, Key::Enter, Key::Space] {
            window.press(key);
        }
        window.click(egui::pos2(300.0, 400.0), 2);
        assert_eq!(window.harness.state().activated, []);
        assert_eq!(window.harness.state().strata.selected(), None);
        assert!(
            texts(&window)
                .iter()
                .any(|(text, _)| text == "Nothing is selected")
        );
        window.node(|node| {
            let node = node.accesskit_node();
            node.value().as_deref() == Some("Nothing is selected")
        });
    }

    #[test]
    fn when_the_marker_moves_it_goes_to_the_first_file_of_the_step() {
        let mut window = at_calls();
        let policy = "edge/packages/counterpoint/test/policy.test.ts";
        let security = "edge/packages/counterpoint/test/security.test.ts";
        let go = |window: &mut Window, step| {
            window.harness.state_mut().strata.go_to(step);
            window.harness.run();
        };
        go(&mut window, step(2, &[security, policy]));
        // The first in the diff, which isn't the first on the map.
        let words = format!("{security}, changed: tests, in this step");
        assert_eq!(window.selected(), words);
        go(&mut window, step(3, &[policy, CALLS, security]));
        assert_eq!(window.selected(), words);
        go(&mut window, step(1, &[policy, CALLS]));
        assert!(window.selected().starts_with(policy));
        go(&mut window, step(4, &[]));
        assert_eq!(window.selected(), "(root), changed: paper trail");
    }

    #[test]
    fn the_selected_block_has_a_white_line_around_it() {
        let white = |files: &[&str], pixels_per_point: u32| {
            let state = BlockState::File {
                kind: Kind::Code,
                is_removed: false,
            };
            let scene = scenes::one_block(state);
            let mut window = window_at(scene, step(1, files), PANE, pixels_per_point as f32);
            let picture = window.harness.render().unwrap();
            let picture = without_the_texts_around(&picture, pixels_per_point);
            let is_it = |pixel: &&image::Rgba<u8>| pixel.0 == look::SELECTED.to_array();
            let count = picture.pixels().filter(is_it).count();
            (areas(&picture, look::SELECTED, 300), count)
        };
        assert_eq!(white(&[], 1).0, 0);
        let [one, two] = [1, 2].map(|pixels_per_point| white(&["a.rs"], pixels_per_point));
        assert_eq!([one.0, two.0], [1, 1]);
        // Twice as wide and twice as long.
        assert!(two.1 > 3 * one.1, "{} and {}", one.1, two.1);
    }

    #[test]
    fn on_a_top_that_is_nearly_a_line_the_white_one_still_shows_and_so_does_its_colour() {
        let state = BlockState::Package(PackageState::Untouched);
        let count = |of: Color32, depth: f64| {
            let mut scene = scenes::one_block(state);
            [scene.blocks[0].depth, scene.blocks[0].height] = [depth, 1.0];
            let picture = window_at(scene, step(1, &["a.rs"]), PANE, 1.0)
                .harness
                .render()
                .unwrap();
            let all = picture.pixels();
            all.filter(|pixel| pixel.0 == of.to_array()).count()
        };
        for depth in [3.0, 4.0, 5.0, 6.0, 8.0, 10.0] {
            let white = count(look::SELECTED, depth);
            assert!(white > 40, "{depth}: {white}");
        }
        // The legend has some of it too.
        let fills = [3.0, 5.0, 6.0, 8.0].map(|depth| count(look::UNTOUCHED, depth));
        assert!(fills.is_sorted_by(|one, next| one < next), "{fills:?}");
    }

    /// What is written of a Block with so long a name below a map in a window so wide.
    fn below(letters: usize, width: f32) -> (String, f32) {
        let name = "x".repeat(letters);
        let mut scene = scenes::one_block(BlockState::Package(PackageState::Untouched));
        scene.blocks[0].label = Label::new(PlateName::Files, "x", &name);
        let window = window_at(scene, step(1, &["a.rs"]), [width, 840.0], 1.0);
        let texts = texts(&window);
        let is_it = |(text, _): &&(String, egui::Rect)| text.contains("untouched, in this step");
        let (words, place) = texts.iter().find(is_it).unwrap();
        let size = size_of(&window, words).unwrap();
        assert!(place.top() >= 756.0 && place.bottom() <= 818.0, "{place}");
        assert!(
            place.left() >= 16.0 && place.right() <= width - 16.0,
            "{place}"
        );
        (words.clone(), size)
    }

    #[test]
    fn its_full_name_and_state_stand_below_the_map() {
        for (letters, width, size) in [
            (115, 580.0, 12.0),
            (127, 580.0, 12.0),
            (128, 580.0, 10.0),
            (200, 580.0, 10.0),
            (400, 580.0, 8.0),
            (150, 300.0, 8.0),
        ] {
            let whole = format!("Files: {}, untouched, in this step", "x".repeat(letters));
            assert_eq!(below(letters, width), (whole, size));
        }
    }

    #[test]
    fn of_a_name_too_long_for_the_smallest_letters_the_end_and_the_state_stand_there() {
        for (letters, width, least) in [
            (700, 580.0, 400),
            (4000, 580.0, 400),
            (4000, 300.0, 150),
            (4000, 120.0, 20),
        ] {
            let (words, size) = below(letters, width);
            assert_eq!(size, 8.0);
            // The Plate stays when the name loses its start.
            let end = words.strip_prefix("Files: …").unwrap();
            let left = end.strip_suffix(", untouched, in this step").unwrap();
            assert!(
                left.len() >= least && left.len() < letters,
                "{}",
                left.len()
            );
        }
    }

    /// The longest words there are. The design page promises the narrower width.
    #[test]
    fn the_longest_state_is_whole_below_the_map_and_so_is_the_end_of_the_name() {
        let edit = FunctionEdit::Signature;
        let state = BlockState::Function {
            edit,
            is_test: true,
        };
        let words =
            ", how it is called, or what it gives back, changed, test, folded, in this step";
        for (width, least) in [(280.0, 60), (160.0, 20)] {
            let mut scene = scenes::one_block(state);
            let name = format!("{}the_end", "x".repeat(300));
            scene.blocks[0].label = Label::new(PlateName::Functions, "x", &name);
            scene.blocks[0].plate = PlateName::Functions;
            scene.plates[0].name = PlateName::Functions;
            let id = scene.blocks[0].id.clone();
            let mut window = window_at(scene, step(1, &["b.rs"]), [width, 840.0], 1.0);
            window.fold(&[id]);
            let place = window.place_of(&window.items()[0].0);
            window.click(place, 1);
            let texts = texts(&window);
            let mut below = texts.iter().filter(|(text, _)| text.ends_with(words));
            let (text, place) = below.next().unwrap();
            assert!(place.left() >= 16.0 && place.right() <= width - 16.0);
            let left = text.strip_prefix("Functions: …").unwrap();
            let left = left.strip_suffix(words).unwrap();
            assert!(
                left.len() >= least && name.ends_with(left),
                "{width}: {left}"
            );
        }
    }
}

mod turning {
    use super::*;

    /// How many times Shift and this arrow are pressed.
    type Presses = (Key, usize);

    fn turn(window: &mut Window, presses: &[Presses]) {
        for (key, times) in presses {
            for _ in 0..*times {
                window.harness.key_press_modifiers(Modifiers::SHIFT, *key);
            }
        }
        window.harness.run();
    }

    /// #565 with the focus on it, turned like this.
    fn turned(presses: &[Presses]) -> Window {
        let mut window = focused(scenes::pull_request_565(), step(1, &[CALLS]));
        turn(&mut window, presses);
        window
    }

    fn drag(window: &mut Window, from: egui::Pos2, way: egui::Vec2) {
        window.harness.hover_at(from);
        window.harness.drag_at(from);
        // The first part is less than egui takes for a drag.
        for part in [0.005, 0.5, 1.0] {
            window.harness.hover_at(from + part * way);
        }
        window.harness.drop_at(from + way);
        window.harness.run();
    }

    fn picture(window: &mut Window) -> RgbaImage {
        window.harness.render().unwrap()
    }

    #[test]
    fn tilted_low_the_changed_package_of_pull_request_565_still_has_its_name() {
        let window = turned(&[(Key::ArrowRight, 3), (Key::ArrowUp, 4)]);
        assert_eq!(size_of(&window, "counterpoint"), Some(9.0));
    }

    #[test]
    fn a_click_selects_the_block_that_is_there_on_the_turned_map() {
        for sideways in [Key::ArrowLeft, Key::ArrowRight] {
            let mut window = turned(&[(sideways, 8)]);
            for part in ["given_a_token", "/tonic,", "CTR-0011.md"] {
                let words = said_of(&window, part);
                let at = window.place_of(&words);
                window.click(at, 1);
                assert_eq!(window.selected(), words, "{sideways:?}");
                // Long enough for the next not to be a double click.
                window.harness.run_steps(40);
            }
        }
    }

    #[test]
    fn a_click_selects_what_is_in_front_and_not_what_is_behind_it() {
        let mut window = turned(&[(Key::ArrowLeft, 8), (Key::ArrowDown, 3)]);
        let calls = window.selected();
        let at = window.place_of(&calls);
        window.click(at, 1);
        assert_eq!(window.selected(), "@polyphony/cadence, untouched");
    }

    #[test]
    fn given_pull_request_565_turned_and_from_steeper_then_it_matches_the_stored_image() {
        let mut window = turned(&[(Key::ArrowLeft, 8), (Key::ArrowDown, 3)]);
        let picture = picture(&mut window);
        assert_matches_stored(
            &picture,
            window.is_the_gates_driver,
            "pull-request-565-turned",
        );
    }

    #[test]
    fn shift_and_an_arrow_moves_the_near_side_of_the_map_that_way() {
        // Both are in the first column of the Packages.
        let [far, near] = [
            "(root), changed: paper trail",
            "@polyphony/motif-repertoire, untouched",
        ];
        let way = |key| {
            let window = turned(&[(key, 2)]);
            window.place_of(near) - window.place_of(far)
        };
        let first = turned(&[]);
        let first = first.place_of(near) - first.place_of(far);
        assert!(way(Key::ArrowRight).x > first.x + 20.0);
        assert!(way(Key::ArrowLeft).x < first.x - 20.0);
        assert!(way(Key::ArrowDown).y > first.y + 10.0);
        assert!(way(Key::ArrowUp).y < first.y - 10.0);
    }

    #[test]
    fn a_drag_turns_as_far_as_the_keys_do_and_the_same_way() {
        for (key, way) in [
            (Key::ArrowRight, [40.0, 0.0]),
            (Key::ArrowLeft, [-40.0, 0.0]),
            (Key::ArrowDown, [0.0, 40.0]),
            (Key::ArrowUp, [0.0, -40.0]),
        ] {
            let by_key = picture(&mut turned(&[(key, 2)]));
            let mut window = turned(&[]);
            drag(&mut window, egui::pos2(300.0, 300.0), way.into());
            assert!(are_alike(&by_key, &picture(&mut window)), "{key:?}");
            // And it selects nothing.
            assert!(window.selected().contains("calls.rs"));
        }
    }

    #[test]
    fn a_drag_with_another_button_does_nothing_and_one_with_the_main_button_takes_the_focus() {
        let mut window = window(scenes::pull_request_565(), PANE, 1.0);
        let first = picture(&mut window);
        let at = egui::pos2(300.0, 300.0);
        for (pos, pressed) in [(at, true), (at + egui::vec2(90.0, 0.0), false)] {
            window.harness.hover_at(pos);
            window.harness.event(egui::Event::PointerButton {
                pos,
                button: egui::PointerButton::Secondary,
                pressed,
                modifiers: Modifiers::NONE,
            });
        }
        window.harness.remove_cursor();
        window.harness.run();
        assert!(are_alike(&first, &picture(&mut window)));
        assert!(!window.map().accesskit_node().is_focused_in_tree());
        drag(&mut window, at, egui::vec2(90.0, 0.0));
        assert!(window.map().accesskit_node().is_focused_in_tree());
    }

    #[test]
    fn zero_brings_the_first_view_back() {
        let first = picture(&mut turned(&[]));
        for with in [Modifiers::NONE, Modifiers::SHIFT] {
            let mut window = turned(&[(Key::ArrowLeft, 5), (Key::ArrowUp, 4)]);
            assert!(!are_alike(&first, &picture(&mut window)));
            window.harness.key_press_modifiers(with, Key::Num0);
            window.harness.run();
            assert!(are_alike(&first, &picture(&mut window)), "{with:?}");
        }
    }

    #[test]
    fn with_ctrl_alt_or_cmd_no_key_turns_the_map_or_brings_the_first_view_back() {
        let mut window = turned(&[(Key::ArrowLeft, 5)]);
        let before = picture(&mut window);
        for with in [Modifiers::ALT, Modifiers::CTRL, Modifiers::COMMAND] {
            for key in [Key::Num0, Key::ArrowLeft, Key::ArrowUp] {
                window.harness.key_press_modifiers(with, key);
                window
                    .harness
                    .key_press_modifiers(with | Modifiers::SHIFT, key);
            }
        }
        // egui makes all of the window another size with Ctrl and 0.
        window.harness.run();
        assert!(are_alike(&before, &picture(&mut window)));
    }

    #[test]
    fn a_move_is_complete_in_the_next_frame() {
        let mut window = turned(&[]);
        let first = picture(&mut window);
        // Straight into the next frame. An event that is queued gets frames of its own.
        let events = &mut window.harness.input_mut().events;
        events.push(key(Key::ArrowLeft, Modifiers::SHIFT));
        window.harness.step();
        let next = picture(&mut window);
        assert!(!are_alike(&first, &next));
        window.harness.run_steps(30);
        assert!(are_alike(&next, &picture(&mut window)));
    }

    #[test]
    fn another_step_leaves_the_view_as_it_is() {
        let mut window = turned(&[(Key::ArrowLeft, 8)]);
        // Its words are the same in both Steps.
        let place = |window: &Window| window.place_of("antiphon-core, untouched");
        let before = place(&window);
        let other = step(2, &["GLOSSARY.md"]);
        window.harness.state_mut().strata.go_to(other);
        window.harness.run();
        assert!(window.selected().contains("GLOSSARY.md"));
        assert_eq!(place(&window), before);
    }

    #[test]
    fn a_map_with_no_block_turns_too() {
        let mut window = focused(scenes::empty_sheets(&[PlateName::Files]), step(1, &[]));
        let first = picture(&mut window);
        turn(&mut window, &[(Key::ArrowLeft, 4)]);
        assert!(!are_alike(&first, &picture(&mut window)));
        window.press(Key::Num0);
        assert!(are_alike(&first, &picture(&mut window)));
    }

    /// From 80 degrees up, the eye is behind the front rows of a map that is deep enough.
    #[test]
    fn of_a_block_that_is_nearer_than_the_eye_the_far_side_is_drawn() {
        let mut scene = scenes::one_block(BlockState::Package(PackageState::Untouched));
        scene.plates[0].sheet.depth = 10_000.0;
        let block = &mut scene.blocks[0];
        (block.y, block.depth) = (8_500.0, 1_000.0);
        (block.x, block.width, block.height) = (0.0, 700.0, 1_500.0);
        let mut window = focused(scene, step(1, &[]));
        turn(&mut window, &[(Key::ArrowDown, 6), (Key::ArrowLeft, 8)]);
        let [r, g, b, _] = look::UNTOUCHED
            .to_array()
            .map(|part| (f32::from(part) * 0.74).round() as u8);
        let side = areas(&picture(&mut window), Color32::from_rgb(r, g, b), 30);
        assert_eq!(side, 1);
    }
}

mod zooming {
    use super::*;
    use egui::{Event, MouseWheelUnit, TouchPhase, Vec2, vec2};

    const FUNCTION: &str = "claims_for_call, only the comment above it changed, in this step";

    fn at_calls() -> Window {
        focused(scenes::pull_request_565(), step(1, &[CALLS]))
    }

    fn picture(window: &mut Window) -> RgbaImage {
        window.harness.remove_cursor();
        window.harness.run();
        window.harness.render().unwrap()
    }

    fn wheel(unit: MouseWheelUnit, delta: Vec2, modifiers: Modifiers) -> Event {
        Event::MouseWheel {
            unit,
            delta,
            phase: TouchPhase::Move,
            source: egui::MouseWheelSource::Unknown,
            modifiers,
        }
    }

    /// Zooms with this at this point.
    fn send(window: &mut Window, at: egui::Pos2, event: Event) {
        window.harness.hover_at(at);
        window.harness.run();
        window.harness.event(event);
        // egui spreads the wheel over some frames for others.
        window.harness.run_steps(30);
    }

    /// How large the top of this Block is on screen.
    fn size(window: &Window, words: &str) -> Vec2 {
        let item = window.node(|node| node.accesskit_node().label().as_deref() == Some(words));
        item.rect().size()
    }

    fn assert_times(before: Vec2, after: Vec2, times: f32) {
        let ratio = after / before;
        let is_it = (ratio - Vec2::splat(times)).abs().max_elem() < 0.01;
        assert!(is_it, "{ratio} instead of {times}");
    }

    #[test]
    fn plus_makes_it_a_quarter_larger_and_minus_smaller_around_the_selected_block() {
        let mut window = at_calls();
        let words = window.selected();
        let first = size(&window, &words);
        let place = window.place_of(&words);
        for (key, times) in [
            (Key::Plus, 1.25),
            (Key::Equals, 1.25 * 1.25),
            (Key::Minus, 1.25),
            (Key::Minus, 1.0),
            (Key::Minus, 1.0),
        ] {
            window.press(key);
            assert_times(first, size(&window, &words), times);
        }
        // With Shift as well, for the keyboards that need it.
        for (key, times) in [(Key::Plus, 1.25), (Key::Minus, 1.0), (Key::Equals, 1.25)] {
            window.harness.key_press_modifiers(Modifiers::SHIFT, key);
            window.harness.run();
            assert_times(first, size(&window, &words), times);
        }
        assert!((window.place_of(&words) - place).length() < 1.0);
    }

    #[test]
    fn zero_brings_the_first_view_back() {
        let mut window = at_calls();
        let first = picture(&mut window);
        for key in [Key::Plus, Key::Plus, Key::PageDown, Key::PageUp] {
            window.press(key);
        }
        assert!(!are_alike(&first, &picture(&mut window)));
        window.press(Key::Num0);
        assert!(are_alike(&first, &picture(&mut window)));
    }

    #[test]
    fn with_ctrl_or_cmd_or_without_the_focus_the_keys_do_not_zoom() {
        let mut window = at_calls();
        let first = picture(&mut window);
        for with in [Modifiers::CTRL, Modifiers::COMMAND, Modifiers::ALT] {
            for key in [Key::Plus, Key::Equals, Key::Minus] {
                window.harness.key_press_modifiers(with, key);
                window.harness.run();
                window.harness.ctx.set_zoom_factor(1.0);
            }
        }
        window.harness.run();
        assert!(are_alike(&first, &picture(&mut window)));

        let mut window = window_at(scenes::pull_request_565(), step(1, &[CALLS]), PANE, 1.0);
        let first = picture(&mut window);
        window.press(Key::Plus);
        assert!(are_alike(&first, &picture(&mut window)));
    }

    #[test]
    fn the_wheel_and_a_pinch_zoom_around_the_pointer() {
        for (event, times) in [
            (
                wheel(MouseWheelUnit::Point, vec2(0.0, 100.0), Modifiers::NONE),
                0.5_f32.exp(),
            ),
            (
                wheel(MouseWheelUnit::Line, vec2(0.0, 2.0), Modifiers::NONE),
                0.5_f32.exp(),
            ),
            (
                wheel(MouseWheelUnit::Page, vec2(0.0, 0.1), Modifiers::NONE),
                0.346_f32.exp(),
            ),
            (
                wheel(MouseWheelUnit::Point, vec2(0.0, 100.0), Modifiers::CTRL),
                0.5_f32.exp(),
            ),
            (
                wheel(MouseWheelUnit::Point, vec2(300.0, 0.0), Modifiers::NONE),
                1.0,
            ),
            (
                wheel(MouseWheelUnit::Point, vec2(0.0, -100.0), Modifiers::NONE),
                1.0,
            ),
            (Event::Zoom(1.5), 1.5),
            (Event::Zoom(0.5), 1.0),
        ] {
            let mut window = at_calls();
            let selected = window.selected();
            // Near the selected Block, which then stays in the pane by itself.
            let at = window.place_of(&selected) + vec2(20.0, -10.0);
            let first = size(&window, &selected);
            let place = window.place_of(&selected);
            send(&mut window, at, event);
            assert_times(first, size(&window, &selected), times);
            let expected = at + times * (place - at);
            let moved = window.place_of(&selected) - expected;
            assert!(moved.length() < 1.0, "{moved} at {times}");
            assert_eq!(window.selected(), selected);
        }
    }

    #[test]
    fn beside_the_map_the_wheel_does_nothing() {
        let mut window = at_calls();
        let first = picture(&mut window);
        for y in [20.0, 63.0, 757.0, 800.0] {
            send(&mut window, egui::pos2(300.0, y), Event::Zoom(1.5));
            assert!(are_alike(&first, &picture(&mut window)), "{y}");
        }
        send(&mut window, egui::pos2(300.0, 65.0), Event::Zoom(1.5));
        assert!(!are_alike(&first, &picture(&mut window)));
    }

    #[test]
    fn a_move_is_complete_in_the_next_frame() {
        let mut window = at_calls();
        window.harness.hover_at(egui::pos2(300.0, 300.0));
        window.harness.run();
        for event in [
            key(Key::Plus, Modifiers::NONE),
            wheel(MouseWheelUnit::Line, vec2(0.0, 1.0), Modifiers::NONE),
        ] {
            let before = window.harness.render().unwrap();
            window.harness.input_mut().events.push(event);
            window.harness.step();
            let next = window.harness.render().unwrap();
            assert!(!are_alike(&before, &next));
            window.harness.run_steps(30);
            assert!(are_alike(&next, &window.harness.render().unwrap()));
        }
    }

    /// From nearest.
    fn near() -> Window {
        let mut window = at_calls();
        for _ in 0..12 {
            window.press(Key::Plus);
        }
        window
    }

    #[test]
    fn given_pull_request_565_from_nearest_then_it_matches_the_stored_image() {
        let mut window = near();
        let picture = window.harness.render().unwrap();
        assert_matches_stored(
            &picture,
            window.is_the_gates_driver,
            "pull-request-565-nearest",
        );
    }

    #[test]
    fn the_selected_block_is_in_the_pane_wherever_the_selection_goes() {
        let mut window = near();
        let pane = egui::Rect::from_min_max(egui::pos2(12.0, 52.0), egui::pos2(568.0, 738.0));
        for key in [
            Key::ArrowRight,
            Key::PageUp,
            Key::ArrowDown,
            Key::ArrowLeft,
            Key::PageDown,
            Key::PageDown,
        ] {
            for _ in 0..3 {
                window.press(key);
                let words = window.selected();
                let item =
                    window.node(|node| node.accesskit_node().label().as_deref() == Some(&words));
                assert!(
                    pane.expand(1.0).contains_rect(item.rect()),
                    "{words}: {}",
                    item.rect()
                );
            }
        }
        window.harness.state_mut().strata.go_to(step(2, &[CALLS]));
        window.harness.run();
        assert!(pane.contains(window.place_of(&window.selected())));
    }

    /// As when the diff goes to the lines of a Block.
    #[test]
    fn a_block_selected_from_the_diff_comes_into_the_pane_and_nothing_moves_if_it_is_there() {
        let mut window = near();
        let pane = egui::Rect::from_min_max(egui::pos2(12.0, 52.0), egui::pos2(568.0, 738.0));
        let scene = scenes::pull_request_565();
        let mut had_to_move = [0, 0];
        for block in &scene.blocks {
            let words = |window: &Window| {
                let shown = window.harness.state();
                assert_eq!(shown.strata.selected(), Some(&block.id));
                window.selected()
            };
            let before: Vec<_> = window.places();
            window.harness.state_mut().strata.select(&block.id);
            window.harness.run();
            let words = words(&window);
            let after = window.places();
            let at = after.iter().find(|(its, _)| *its == words).unwrap().1;
            assert!(pane.expand(1.0).contains_rect(at), "{words}: {at}");
            let was = before
                .iter()
                .find(|(its, _)| *its == words)
                .map(|its| its.1);
            let was_in = was.is_some_and(|was| pane.contains_rect(was));
            had_to_move[usize::from(was_in)] += 1;
            if was_in {
                assert_eq!(was, Some(at), "{words}");
            }
        }
        assert!(
            had_to_move.iter().all(|count| *count > 2),
            "{had_to_move:?}"
        );
        // What is not on the map can't be selected, and it is no press.
        let selected = window.selected();
        let none = scenes::file_id("src/none.rs");
        window.harness.state_mut().strata.select(&none);
        window.harness.run();
        assert_eq!(window.selected(), selected);
        assert!(window.harness.state().activated.is_empty());
    }

    #[test]
    fn a_double_click_on_a_block_partly_in_the_pane_gives_that_one() {
        let mut window = near();
        // A Block that reaches over the lower edge of the pane. A click brings it in, so that
        // something else is under the pointer then.
        let selected = window.selected();
        let is_cut = |place: egui::Rect| {
            place.top() < 750.0
                && place.bottom() > 790.0
                && place.right() > 60.0
                && place.left() < 500.0
        };
        let nodes = window.harness.root().children_recursive();
        let mut nodes = nodes.filter(|node| node.accesskit_node().role() == Role::ListBoxOption);
        let node = nodes.find(|node| is_cut(node.rect())).unwrap();
        let words = node.accesskit_node().label().unwrap();
        let at = egui::pos2(node.rect().center().x.clamp(20.0, 560.0), 753.0);
        drop(nodes);
        assert_ne!(words, selected);
        window.click(at, 2);
        assert_eq!(window.selected(), words);
        assert_eq!(window.harness.state().activated.len(), 1);
        let activated = &window.harness.state().activated[0];
        assert_eq!(window.harness.state().strata.selected(), Some(activated));
    }

    #[test]
    fn a_click_on_the_words_around_the_map_selects_nothing() {
        let mut window = near();
        let selected = window.selected();
        for y in [2.0, 20.0, 43.0, 63.0, 757.0, 790.0, 830.0] {
            for x in [30.0, 200.0, 400.0] {
                window.click(egui::pos2(x, y), 1);
                window.harness.run_steps(40);
                assert_eq!(window.selected(), selected, "{x} {y}");
            }
        }
    }

    #[test]
    fn names_get_larger_with_the_map() {
        let mut window = at_calls();
        let mut sizes = vec![];
        for _ in 0..12 {
            let is_name = |text: &&(String, egui::Rect)| text.0.contains("calls.rs");
            let texts = texts(&window);
            let name = texts
                .iter()
                .filter(|(text, _)| !text.contains(','))
                .find(is_name);
            sizes.extend(name.map(|(text, _)| size_of(&window, text).unwrap()));
            window.press(Key::Plus);
        }
        sizes.dedup();
        assert_eq!(sizes, [11.0, 14.0, 18.0]);
        // Where there is room for more, they get no larger than this.
        let mut window = focused(
            scenes::one_block(BlockState::Package(PackageState::Untouched)),
            step(1, &["a.rs"]),
        );
        let sizes = [0, 1, 1, 1, 1, 1].map(|times| {
            for _ in 0..times {
                window.press(Key::Plus);
            }
            size_of(&window, "a").unwrap()
        });
        assert_eq!(sizes, [11.0, 11.0, 14.0, 18.0, 22.0, 22.0]);
    }

    #[test]
    fn nothing_of_the_map_is_written_or_drawn_outside_its_pane() {
        let mut window = near();
        let shapes = window.harness.output().shapes.iter();
        let texts = shapes.filter(|clipped| matches!(clipped.shape, egui::Shape::Text(_)));
        let clips: Vec<_> = texts.map(|clipped| clipped.clip_rect).collect();
        let pane = egui::Rect::from_min_max(egui::pos2(0.0, 64.0), egui::pos2(580.0, 756.0));
        assert!(clips.iter().filter(|clip| **clip == pane).count() > 2);
        // What is around the map is as it is in the first view.
        let near = window.harness.render().unwrap();
        window.press(Key::Num0);
        let first = window.harness.render().unwrap();
        for (y, height) in [(0, 64), (757, 83)] {
            let part = |picture| image::imageops::crop_imm(picture, 0, y, 580, height).to_image();
            assert!(part(&near) == part(&first), "from {y}");
        }
    }

    #[test]
    fn a_map_with_no_block_does_not_zoom() {
        let mut window = focused(scenes::empty_sheets(&[PlateName::Files]), step(1, &[]));
        let first = picture(&mut window);
        window.press(Key::Plus);
        send(&mut window, egui::pos2(300.0, 400.0), Event::Zoom(2.0));
        assert!(are_alike(&first, &picture(&mut window)));
        window
            .harness
            .key_press_modifiers(Modifiers::SHIFT, Key::ArrowLeft);
        window.press(Key::Plus);
        assert!(!are_alike(&first, &picture(&mut window)));
        window.press(Key::Num0);
        assert!(are_alike(&first, &picture(&mut window)));
    }

    #[test]
    fn the_tree_follows_the_view_and_keeps_its_words() {
        let mut window = at_calls();
        let items = window.items();
        let before = window.place_of(FUNCTION);
        window.press(Key::Plus);
        assert_eq!(window.items(), items);
        assert!((window.place_of(FUNCTION) - before).length() > 5.0);
    }
}

mod the_accessibility_tree {
    use super::*;

    #[test]
    fn every_block_is_an_item_in_the_group_of_its_plate() {
        let window = window_at(scenes::pull_request_565(), step(1, &[CALLS]), PANE, 1.0);
        let map = window.map();
        assert_eq!(map.accesskit_node().label().as_deref(), Some("Map"));
        let groups: Vec<_> = map.children().collect();
        let names: Vec<_> = groups
            .iter()
            .map(|group| group.accesskit_node().label().unwrap())
            .collect();
        assert_eq!(
            names,
            ["Packages", "Files", "Functions in Rust and TypeScript"]
        );
        let items = |group: &egui_kittest::Node<'_>| -> Vec<String> {
            group
                .children()
                .map(|item| item.accesskit_node().label().unwrap())
                .collect()
        };
        let items: Vec<_> = groups.iter().map(items).collect();
        assert_eq!(items.iter().map(Vec::len).collect::<Vec<_>>(), [33, 10, 8]);
        let blocks = scenes::pull_request_565().blocks;
        for (item, block) in items.iter().flatten().zip(&blocks) {
            assert!(
                item.starts_with(&format!("{}, ", block.label.full())),
                "{item}"
            );
        }
        for (plate, words) in [
            (0, "@polyphony/counterpoint, changed: tests"),
            (0, "antiphon-core, untouched"),
            (
                1,
                "crates/counterpoint/src/calls.rs, changed: code, in this step",
            ),
            (1, "GLOSSARY.md, changed: paper trail"),
            (2, "claims_for_routed, its code changed, in this step"),
        ] {
            assert!(items[plate].iter().any(|item| item == words), "{words}");
        }
    }

    #[test]
    fn an_empty_plate_says_so() {
        let names = [PlateName::Packages, PlateName::Files, PlateName::Functions];
        let window = window(scenes::empty_sheets(&names), PANE, 1.0);
        let groups = window.map().children();
        let names: Vec<_> = groups
            .map(|group| group.accesskit_node().label().unwrap())
            .collect();
        assert_eq!(
            names,
            [
                "Packages: none",
                "Files: none",
                "Functions in Rust and TypeScript: none changed"
            ]
        );
        assert_eq!(window.items(), []);
    }

    #[test]
    fn a_window_too_small_for_the_map_still_tells_all_of_it() {
        let window = window_at(
            scenes::pull_request_565(),
            step(1, &[CALLS]),
            [20.0, 100.0],
            1.0,
        );
        assert_eq!(window.items().len(), 51);
        assert!(window.selected().contains("calls.rs"));
    }

    /// The table of `development/design/pull-request-view.md`.
    #[test]
    fn each_state_is_said_in_the_words_of_the_design_page() {
        let page = include_str!("../../../development/design/pull-request-view.md");
        let package = |kinds| BlockState::Package(PackageState::Changed(kinds));
        let gone = |kinds| BlockState::Package(PackageState::Removed(kinds));
        let file = |kind, is_removed| BlockState::File { kind, is_removed };
        let function = |edit, is_test| BlockState::Function { edit, is_test };
        let all = Kinds::of(Kind::PaperTrail)
            .with(Kind::Tests)
            .with(Kind::Code);
        for (state, words) in [
            (BlockState::Package(PackageState::Untouched), "untouched"),
            (package(Kinds::of(Kind::Code)), "changed: code"),
            (package(all), "changed: code, tests, paper trail"),
            (gone(Kinds::of(Kind::Tests)), "removed: tests"),
            (file(Kind::Code, false), "changed: code"),
            (file(Kind::Tests, false), "changed: tests"),
            (file(Kind::PaperTrail, true), "removed: paper trail"),
            (function(FunctionEdit::Added, false), "new function"),
            (function(FunctionEdit::Added, true), "new function, test"),
            (
                function(FunctionEdit::Removed, true),
                "function removed, test",
            ),
            (
                function(FunctionEdit::Signature, false),
                "how it is called, or what it gives back, changed",
            ),
            (function(FunctionEdit::Body, true), "its code changed, test"),
            (
                function(FunctionEdit::DocOnly, false),
                "only the comment above it changed",
            ),
        ] {
            assert!(page.contains(&format!("`{words}`")), "the page has {words}");
            for (files, step_words) in [(&[][..], ""), (&["a.rs"], ", in this step")] {
                let window = window_at(scenes::one_block(state), step(1, files), PANE, 1.0);
                let item = format!("a, {words}{step_words}");
                assert_eq!(window.items(), [(item, !files.is_empty())]);
            }
        }
    }
}
