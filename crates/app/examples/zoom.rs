//! The new map of a real checkout, until the window shows it (APP-0021), and how long a frame of it
//! takes.
//!
//! ```text
//! zoom CHECKOUT COMMIT EMPTY_FOLDER walk|frames|told|moving|journey|window [THING [SIZE]]
//! ```
//!
//! `walk` opens a window to go in and out by hand, with the way there above the map. It draws only
//! when something changes, and moves at once for someone who asked macOS for less motion.
//! `frames` draws without a window and leaves out what the graphics card and its driver do.
//! `told` does the same for someone with a screen reader, who is told of all things on that floor.
//! `moving` does it without one, while the camera goes from there to half as near and back, over
//! and over, 60 frames each way.
//! `journey` goes from the System into THING and out again as a click and Escape do, over and over,
//! with the way there above the map, and measures the frames on the way.
//! `window` opens a window as `walk` does, draws without a rest for as long as it is open, and measures all of a frame
//! but the wait for the screen. What is kept of the checkout goes into the folder, and not where
//! the app keeps it. THING is an id such as `group:named:fermata`, and the System without one. It
//! is selected. SIZE is how large it is, and 1 without one: then it fills the pane.

use std::collections::BTreeSet;
use std::path::Path;
use std::time::{Duration, Instant};
use std::{env, fs};

use app::look;
use app::zoom::{Camera, Zoom};
use eframe::{App, Frame, NativeOptions};
use egui::epaint::ClippedShape;
use egui::{Context, RawInput, Rect, Shape, Ui, Vec2, ViewportBuilder};
use service::api::{CommitId, Service};
use service::folder::DataFolder;
use service::world::{BlockId, World};

/// The pane of the map in a window of 1440 by 900, on a screen with two pixels a point.
const PANE: Vec2 = Vec2::new(580.0, 840.0);
const PIXELS_PER_POINT: f32 = 2.0;
/// How many frames are measured, after so many in which egui makes the letters.
const FRAMES: usize = 500;
const FIRST: usize = 20;
/// In how many frames a moving camera goes one way.
const WAY: usize = 60;

fn main() -> Result<(), String> {
    let arguments: Vec<_> = env::args().skip(1).collect();
    let arguments: Vec<_> = arguments.iter().map(String::as_str).collect();
    let [checkout, commit, data, how, ref more @ ..] = arguments[..] else {
        return Err(missing(&["what to open"]));
    };
    let (thing, size) = match more {
        [] => (BlockId::system(), 1.0),
        [thing] => (BlockId::parse(thing).map_err(text)?, 1.0),
        [thing, size] => (
            BlockId::parse(thing).map_err(text)?,
            size.parse().map_err(text)?,
        ),
        _ => return Err(missing(&["no more than a THING and a SIZE"])),
    };
    let zoom = open(checkout, commit, data, thing.clone(), size)?;
    match how {
        "frames" => frames(zoom, None, false),
        "told" => frames(zoom, None, true),
        "moving" => frames(zoom, Some((thing, size)), false),
        "journey" if thing == BlockId::system() => {
            return Err(missing(&["a THING to go into"]));
        }
        "journey" => journey(zoom, &thing),
        "walk" => window(zoom, true)?,
        "window" => window(zoom, false)?,
        _ => return Err(missing(&["walk, frames, told, moving, journey or window"])),
    }
    Ok(())
}

/// All that is missing in one text, so that nobody finds it out one by one.
fn missing(what: &[&str]) -> String {
    let what = what.join(", ");
    let how = "walk|frames|told|moving|journey|window";
    format!("missing: {what}. Give CHECKOUT COMMIT EMPTY_FOLDER {how} [THING [SIZE]]")
}

fn text(error: impl ToString) -> String {
    error.to_string()
}

fn open(
    checkout: &str,
    commit: &str,
    data: &str,
    thing: BlockId,
    size: f64,
) -> Result<Zoom, String> {
    let head = CommitId::new(commit);
    let mut gaps = vec![];
    if !Path::new(checkout).join(".git").exists() {
        gaps.push("a checkout");
    }
    if head.is_err() {
        gaps.push("a Commit with all of its 40 letters");
    }
    if !Path::new(data).is_absolute() || !fs::read_dir(data).is_ok_and(|mut it| it.next().is_none())
    {
        gaps.push("an empty folder, with its path from / on");
    }
    if !gaps.is_empty() {
        return Err(missing(&gaps));
    }
    let service = Service::new(DataFolder::at(Path::new(data)).map_err(text)?, || ());
    service.open_repository(Path::new(checkout)).map_err(text)?;
    service
        .open_pull_request(&head.map_err(text)?)
        .map_err(text)?;
    let folder = Path::new(checkout).canonicalize().map_err(text)?;
    let name = folder.file_name().unwrap_or_default();
    let name = name.to_string_lossy();
    let world = service.world().map_err(text)?.world;
    println!("{}", count(&world));
    let mut zoom = Zoom::new(world, &name);
    zoom.select(Some(thing.clone()));
    zoom.look_from(Camera {
        size,
        ..Camera::in_front_of(thing)
    });
    Ok(zoom)
}

fn count(world: &World) -> String {
    let groups = &world.groups;
    let files = groups.iter().map(|group| group.files.len()).sum::<usize>();
    let functions = groups.iter().flat_map(|group| &group.files);
    let functions = functions.map(|file| file.functions.len()).sum::<usize>();
    format!(
        "{} cubes, {files} Files, {functions} Functions",
        groups.len()
    )
}

/// Measures frames that stand still, or that move in front of this thing from this size, with a
/// screen reader or without.
fn frames(mut zoom: Zoom, moving: Option<(BlockId, f64)>, is_told: bool) {
    let mut frame = 0;
    measure(is_told, |ui| {
        if let Some((thing, size)) = &moving {
            let way = (frame % (2 * WAY)).abs_diff(WAY) as f64 / WAY as f64;
            zoom.look_from(Camera {
                size: size * (0.5 + 0.5 * way),
                ..Camera::in_front_of(thing.clone())
            });
        }
        frame += 1;
        zoom.show(ui, &BTreeSet::new());
    });
}

/// Measures the frames of moves from the System into this thing and out again.
fn journey(mut zoom: Zoom, thing: &BlockId) {
    zoom.look_from(Camera::in_front_of(BlockId::system()));
    let ends = [thing.clone(), BlockId::system()];
    let mut next = ends.iter().cycle();
    measure(false, |ui| {
        if !zoom.is_moving() {
            next.by_ref().take(1).for_each(|to| zoom.go_into(to));
        }
        both(&mut zoom, ui);
    });
}

/// The way there and the map below it.
fn both(zoom: &mut Zoom, ui: &mut Ui) {
    ui.spacing_mut().item_spacing.y = 0.0;
    zoom.show_way(ui);
    zoom.show(ui, &BTreeSet::new());
}

/// Measures what this shows in each of many frames, 60 of them in a second.
fn measure(is_told: bool, mut show: impl FnMut(&mut Ui)) {
    let context = Context::default();
    if is_told {
        context.enable_accesskit();
    }
    context.set_fonts(look::fonts());
    let mut input = RawInput {
        screen_rect: Some(Rect::from_min_size(egui::Pos2::ZERO, PANE)),
        ..RawInput::default()
    };
    let viewport = input.viewports.entry(input.viewport_id).or_default();
    viewport.native_pixels_per_point = Some(PIXELS_PER_POINT);
    let mut times = [vec![], vec![], vec![]];
    let (mut corners, mut rows, mut told) = (0, 0, 0);
    for frame in 0..FIRST + FRAMES {
        input.time = Some(frame as f64 / 60.0);
        let start = Instant::now();
        let mut output = context.run_ui(input.clone(), &mut show);
        let shown = start.elapsed();
        let tree = output.platform_output.accesskit_update.as_ref();
        told = tree.map_or(0, |tree| tree.nodes.len());
        let shapes = std::mem::take(&mut output.shapes);
        let is_text = |it: &&ClippedShape| matches!(it.shape, Shape::Text(_));
        rows = rows.max(shapes.iter().filter(is_text).count());
        let drawn = context.tessellate(shapes, output.pixels_per_point);
        let all = start.elapsed();
        output.drop_without_applying_deltas();
        let of_frame = drawn.iter().map(|part| corners_of(&part.primitive)).sum();
        corners = corners.max(of_frame);
        for (times, took) in times.iter_mut().zip([shown, all - shown, all]) {
            times.push(took);
        }
    }
    println!("at most {corners} corners of triangles and {rows} rows of letters");
    println!("{told} nodes for a reader");
    for (what, times) in ["shapes", "triangles", "both"].iter().zip(times) {
        println!("{what}: {}", summary(times));
    }
}

fn corners_of(primitive: &egui::epaint::Primitive) -> usize {
    match primitive {
        egui::epaint::Primitive::Mesh(mesh) => mesh.vertices.len(),
        egui::epaint::Primitive::Clear(_) | egui::epaint::Primitive::Callback(_) => 0,
    }
}

/// Of the times without the first ones.
fn summary(mut times: Vec<Duration>) -> String {
    times.drain(..FIRST.min(times.len()));
    times.sort();
    let Some(last) = times.last() else {
        return "too few frames".to_owned();
    };
    let at = |part: usize| times[(times.len() - 1) * part / 100].as_secs_f64() * 1000.0;
    let (middle, most) = (at(50), at(95));
    let worst = last.as_secs_f64() * 1000.0;
    let count = times.len();
    format!("middle {middle:.2} ms, 95 of 100 under {most:.2} ms, worst {worst:.2} ms ({count})")
}

/// With a rest where nothing changes, or measured without one.
fn window(mut zoom: Zoom, rests: bool) -> Result<(), String> {
    zoom.reduce_motion(app::zoom::wants_less_motion());
    let viewport = ViewportBuilder::default().with_inner_size(PANE);
    let options = NativeOptions {
        viewport,
        ..NativeOptions::default()
    };
    let start = |context: &eframe::CreationContext<'_>| {
        context.egui_ctx.set_fonts(look::fonts());
        let times = vec![];
        Ok(Box::new(Window { zoom, times, rests }) as Box<dyn App>)
    };
    eframe::run_native("The new map", options, Box::new(start)).map_err(text)
}

struct Window {
    zoom: Zoom,
    times: Vec<Duration>,
    rests: bool,
}

impl App for Window {
    fn ui(&mut self, ui: &mut Ui, frame: &mut Frame) {
        let took = frame.info().cpu_usage;
        self.times.extend(took.map(Duration::from_secs_f32));
        both(&mut self.zoom, ui);
        if !self.rests {
            ui.ctx().request_repaint();
        }
    }

    fn on_exit(&mut self) {
        if self.rests {
            return;
        }
        println!(
            "all of a frame: {}",
            summary(std::mem::take(&mut self.times))
        );
    }
}
