//! The map, drawn with no display.
#![cfg(test)]

mod scenes;

use std::path::Path;

use app::look;
use app::strata::{self, Strata};
use core_rules::map::{BlockState, Kinds, Label, PackageState, PlateName, Scene};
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
        // As in the app: a letter that no font has is a box, and not the end of the process.
        .allow_missing_glyphs()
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

/// The picture without the legend.
fn below_the_legend(picture: &RgbaImage, pixels_per_point: u32) -> RgbaImage {
    let legend = 44 * pixels_per_point;
    let (width, height) = picture.dimensions();
    let below = height.saturating_sub(legend);
    image::imageops::crop_imm(picture, 0, legend, width, below).to_image()
}

fn map(scene: Scene, size: [f32; 2]) -> RgbaImage {
    below_the_legend(&drawn(scene, size), 1)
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

/// Every text in the window with its place, in the order they are drawn.
fn texts(window: &Window) -> Vec<(String, egui::Rect)> {
    let shapes = window.harness.output().shapes.iter();
    let text = shapes.filter_map(|clipped| match &clipped.shape {
        egui::Shape::Text(text) => {
            let place = text.galley.rect.translate(text.pos.to_vec2());
            Some((text.galley.text().to_owned(), place))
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
        let mut window = window(scenes::pull_request_565(), PANE, 1.0);
        let picture = window.harness.render().unwrap();
        assert_matches_stored(&picture, window.is_the_gates_driver, "pull-request-565");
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
        let always = drawn(scenes::pull_request_565(), [700.0, 500.0]);
        assert!(are_alike(&again, &always));
    }

    #[test]
    fn the_map_is_as_large_as_its_pane_allows_and_in_the_middle_of_it() {
        let [left, top, right, bottom] =
            reach(&drawn(scenes::pull_request_565(), [500.0, 840.0]), 44);
        // In a pane this narrow the width decides, with 12 free on both sides.
        assert!(
            left.abs_diff(12) <= 1 && right.abs_diff(487) <= 1,
            "{left} to {right}"
        );
        assert!(
            top.abs_diff(44) > 9 && top.abs_diff(44).abs_diff(746 - bottom) <= 2,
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
            let picture = below_the_legend(&picture, pixels_per_point as u32);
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
                    ui.scope_builder(egui::UiBuilder::new().max_rect(place), |ui| strata.show(ui));
                },
                Strata::new(scenes::pull_request_565()),
            );
        let picture = harness.render().unwrap();
        let there = image::imageops::crop_imm(&picture, 300, 40, 580, 840).to_image();
        let alone = drawn(scenes::pull_request_565(), PANE);
        assert!(are_alike(&there, &alone));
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
        assert_eq!(areas(&picture, look::CHANGED, 100), 61);
        assert_eq!(areas(&picture, look::UNTOUCHED, 100), 29);
    }
}

mod large_maps {
    use super::*;

    #[test]
    fn a_scene_of_300_blocks_draws_each_of_them() {
        let picture = map(scenes::crowd(100, 100, 100), [1600.0, 4800.0]);
        assert_eq!(areas(&picture, look::CHANGED, 100), 201);
        assert_eq!(areas(&picture, look::UNTOUCHED, 100), 99);
    }

    /// So many rows on each Plate, all of low Blocks, in a picture so tall that each has room.
    fn low_blocks_stand_clear_of_their_sheet(rows: u32) {
        let mut scene = scenes::crowd(5 * rows, 3 * rows, 3 * rows);
        for block in &mut scene.blocks {
            block.height = 0.75;
        }
        let picture = map(scene, [800.0, 8000.0]);
        let tops = [look::CHANGED, look::UNTOUCHED].map(|top| areas(&picture, top, 50));
        assert_eq!(tops.map(|tops| tops as u32), [6 * rows + 1, 5 * rows - 1]);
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

    /// One Block with this name, so wide and so deep.
    fn named(state: BlockState, name: &str, [width, depth]: [f64; 2]) -> Window {
        let mut scene = scenes::one_block(state);
        let block = &mut scene.blocks[0];
        block.label = Label::new(block.plate, name, name);
        (block.width, block.depth) = (width, depth);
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
            &["PACKAGES", "FILES", "FUNCTIONS"],
        );
        let empty = [Packages, Files, Functions];
        let none = ["PACKAGES: NONE", "FILES: NONE", "FUNCTIONS: NONE"];
        has(scenes::empty_sheets(&empty), &none);
    }

    #[test]
    fn every_name_of_pull_request_565_is_on_the_map() {
        let scene = scenes::pull_request_565();
        let window = window(scene.clone(), PANE, 1.0);
        let texts = texts(&window);
        for block in &scene.blocks {
            let name = block.label.lines().collect::<Vec<_>>().join("\n");
            let is_there = |(text, _): &&(String, egui::Rect)| {
                *text == name || *text == format!("removed\n{name}")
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
        let block = |at: &(u32, u32)| at.1 > 44 && colour(&picture, at.0, at.1) == look::UNTOUCHED;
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
        let deep = (44..750).filter(|y| is_top(&picture, beside, *y as f32));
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
                let plate = scenes::one_block(state).blocks[0].plate;
                for line in Label::new(plate, name, name).lines() {
                    label = format!("{label}\n{line}");
                }
                let window = named(state, name, [400.0, 70.0]);
                assert!(size_of(&window, &label).is_some(), "{state:?}, {label}");
            }
        }
        let window = named(PACKAGE, "bach", [400.0, 70.0]);
        assert!(texts(&window).iter().any(|(text, _)| text == "bach"));
    }

    #[test]
    fn the_legend_has_every_look_in_words() {
        let words = [
            "code changed",
            "tests changed",
            "paper trail",
            "removed",
            "untouched",
        ];
        let texts = texts(&window(scenes::empty_sheets(&[]), PANE, 1.0));
        let legend: Vec<_> = texts.iter().map(|(text, _)| text.as_str()).collect();
        assert_eq!(legend, words);
        for pair in texts.windows(2) {
            assert!(pair[0].1.right() + 20.0 < pair[1].1.left());
        }
        assert!(texts[4].1.right() < 580.0);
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
                let block = &mut scene.blocks[0];
                block.label = Label::new(block.plate, &name, &name);
                assert_eq!(block.label.lines().count(), 1);
                let texts = texts(&window(scene, PANE, 1.0));
                let is_there = texts.iter().any(|(text, _)| text == "ab\u{FFFD}cd");
                assert!(is_there, "{state:?}, {mark:?}: {texts:?}");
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

    fn picture(state: BlockState) -> RgbaImage {
        map(scenes::one_block(state), PANE)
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
        let picture = map(scenes::one_block(CODE), PANE.map(|size| 4.0 * size));
        assert_eq!(areas(&picture, darkened(0.74), 100), 1);
        assert_eq!(areas(&picture, darkened(0.58), 20), 1);
    }

    #[test]
    fn the_five_looks_differ_in_grey_too() {
        let looks = [CODE, TESTS, PAPER_TRAIL, REMOVED, UNTOUCHED];
        let grey = looks.map(|state| image::imageops::grayscale(&picture(state)));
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
    fn the_five_looks_side_by_side_in_grey_match_the_stored_image() {
        let mut scene = scenes::empty_sheets(&[PlateName::Files]);
        let looks = [CODE, TESTS, PAPER_TRAIL, REMOVED, UNTOUCHED];
        for (state, place) in looks.into_iter().zip(0..) {
            let mut block = scenes::one_block(state).blocks.remove(0);
            block.plate = PlateName::Files;
            block.x = 5.0 + 158.0 * f64::from(place);
            block.width = 145.0;
            scene.blocks.push(block);
        }
        let mut window = window(scene, PANE, 1.0);
        let picture = window.harness.render().unwrap();
        let grey = image::DynamicImage::from(image::imageops::grayscale(&picture)).to_rgba8();
        assert_matches_stored(&grey, window.is_the_gates_driver, "looks-in-grey");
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
            image::imageops::crop_imm(&picture, 200, 296, 180, 100).to_image()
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
