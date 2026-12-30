//! The map of a real checkout alone, without the rest of the window, and how long a frame of it
//! takes.
//!
//! ```text
//! zoom CHECKOUT COMMIT EMPTY_FOLDER walk|frames|told|followed|alone|moving|journey|window [THING [SIZE [MADE_UP]]]
//! ```
//!
//! `walk` opens a window to go in and out by hand, with the way there above the map. It draws only
//! when something changes, and moves at once for someone who asked macOS for less motion.
//! `frames` draws without a window and leaves out what the graphics card and its driver do.
//! `told` does the same for someone with a screen reader, who is told of all things on that floor.
//! `followed` does it too, while a value is followed that every second step has nothing to do with.
//! `alone` is `told` on the map of the Function THING alone, as it opens from the list or the diff.
//! `moving` does it without a reader, while the camera goes from there to half as near and back, over
//! and over, 60 frames each way.
//! `journey` goes from the System into THING and out again as a click and Escape do, over and over,
//! with the way there above the map, and measures the frames on the way.
//! `window` opens a window as `walk` does, draws without a rest for as long as it is open, and measures all of a frame
//! but the wait for the screen. What is kept of the checkout goes into the folder, and not where
//! the app keeps it. THING is an id such as `group:named:fermata`, and the System without one. It
//! is selected. SIZE is how large it is, and 1 without one: then it fills the pane.
//!
//! In a Function its steps are drawn too, and in frames that stand still the pointer rests in the
//! middle of the pane, so that a part there has its lines and its name. MADE_UP puts others in
//! their place, as large as somebody could make them: `inputs` has 65,600 that go in, `steps` has
//! 2,000 steps and `lines` one step in the middle that uses 100,000 inputs. `names` has 2,000 steps
//! with names of 1,000 letters, `calls` the same, each with a call that isn't known and an end of
//! the call, `within` has all but one of them in the first, a loop, and looks at its
//! floor, and `ways` has them in eight ways of a decision, whose answers are as long. `apart` has 2,000 steps with such names and 100,000 lines in each of two versions,
//! which have no step in common.

use std::collections::BTreeSet;
use std::path::Path;
use std::sync::Arc;
use std::time::{Duration, Instant};
use std::{env, fs};

use app::look;
use app::zoom::{Camera, Following, ReadInside, Zoom};
use core_rules::inside::{
    Call, Called, CodeText, Column, Each, InnerNumber, InnerStep, Input, InputNumber, Inside,
    InsideParts, Leaves, Place, Sides, Source, Symbol, Way, compare, place_inside,
};
use core_rules::model::{LineNumber, LineRange};
use core_rules::walk::InnerPath;
use eframe::{App, Frame, NativeOptions};
use egui::epaint::ClippedShape;
use egui::{Context, Event, RawInput, Rect, Shape, Ui, Vec2, ViewportBuilder};
use service::api::inside::{InsideInPlace, OpenedFunction, StepFloor};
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
/// As many ways of a decision as have a band of their own.
const WAYS: usize = 8;

fn main() -> Result<(), String> {
    let arguments: Vec<_> = env::args().skip(1).collect();
    let arguments: Vec<_> = arguments.iter().map(String::as_str).collect();
    let [checkout, commit, data, how, ref more @ ..] = arguments[..] else {
        return Err(missing(&["what to open"]));
    };
    let (thing, size, made_up) = match more {
        [] => (BlockId::system(), 1.0, None),
        [thing, more @ ..] if more.len() < 3 => (
            BlockId::parse(thing).map_err(text)?,
            more.first()
                .map_or(Ok(1.0), |size| size.parse())
                .map_err(text)?,
            more.get(1).map(|which| made_up(which)).transpose()?,
        ),
        _ => return Err(missing(&["no more than a THING, a SIZE and a MADE_UP"])),
    };
    let mut zoom = open(
        checkout,
        commit,
        data,
        thing.clone(),
        size,
        made_up.map(Arc::new),
    )?;
    match how {
        "frames" => frames(zoom, &thing, None, false),
        "told" => frames(zoom, &thing, None, true),
        "followed" => {
            follow(&mut zoom);
            frames(zoom, &thing, None, true);
        }
        "alone" => {
            let from = zoom.camera().clone();
            if !zoom.open_only(&thing) {
                return Err(missing(&["a Function for THING"]));
            }
            zoom.look_from(from);
            frames(zoom, &thing, None, true);
        }
        "moving" => frames(zoom, &thing, Some(size), false),
        "journey" if thing == BlockId::system() => {
            return Err(missing(&["a THING to go into"]));
        }
        "journey" => journey(zoom, &thing),
        "walk" => window(zoom, true)?,
        "window" => window(zoom, false)?,
        _ => {
            return Err(missing(&[
                "walk, frames, told, followed, alone, moving, journey or window",
            ]));
        }
    }
    Ok(())
}

/// All that is missing in one text, so that nobody finds it out one by one.
fn missing(what: &[&str]) -> String {
    let what = what.join(", ");
    let how = "walk|frames|told|followed|alone|moving|journey|window";
    format!("missing: {what}. Give CHECKOUT COMMIT EMPTY_FOLDER {how} [THING [SIZE [MADE_UP]]]")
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
    made_up: Option<Arc<OpenedFunction>>,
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
    if is_function(&thing) {
        let opened = service.inside(&thing).map_err(text)?;
        let opened = made_up.clone().unwrap_or(opened.function);
        println!("{}", parts(&opened));
        let start = Instant::now();
        let read = ReadInside::of(thing.clone(), opened);
        let before = start.elapsed().as_secs_f64() * 1_000.0;
        let start = Instant::now();
        zoom.show_inside(read);
        let took = start.elapsed().as_secs_f64() * 1_000.0;
        println!("read for the map in {before:.2} ms, and on the window's thread in {took:.2} ms");
    }
    let within = made_up.and_then(|made_up| first_with_steps(&made_up));
    zoom.look_from(Camera {
        size,
        step: within,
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

fn is_function(thing: &BlockId) -> bool {
    thing.to_string().starts_with("function:")
}

/// Makes every second step of the Function faint, and of those right inside its steps.
fn follow(zoom: &mut Zoom) {
    let Some((function, _, opened)) = zoom.opened() else {
        return;
    };
    let faint = match &*opened.function {
        OpenedFunction::Whole(inside) | OpenedFunction::InPart { inside, .. } => {
            let inner = inside
                .placed
                .steps
                .iter()
                .flat_map(|step| match &step.floor {
                    Some(StepFloor::Steps(steps)) => steps.iter().collect(),
                    Some(StepFloor::Bands(bands)) => {
                        bands.iter().flat_map(|it| &it.steps).collect()
                    }
                    None => vec![],
                });
            // Where there are some further in, the frames show those.
            let own = inside.placed.steps.iter().skip(1).step_by(2);
            let all = own.chain(inner.step_by(2));
            all.map(|step| step.id.clone()).collect()
        }
        OpenedFunction::Refused(_) => BTreeSet::new(),
    };
    zoom.follow(Some(Following { function, faint }));
}

/// The first step on the floor of this Function if it has steps in it.
fn first_with_steps(opened: &OpenedFunction) -> Option<InnerPath> {
    let OpenedFunction::Whole(inside) = opened else {
        return None;
    };
    let first = inside.placed.steps.first()?;
    first.floor.is_some().then(|| first.id.clone())
}

fn parts(opened: &OpenedFunction) -> String {
    let (OpenedFunction::Whole(inside) | OpenedFunction::InPart { inside, .. }) = opened else {
        return "no steps can be shown".to_owned();
    };
    let list = &inside.list;
    let (takes, steps, uses) = (list.takes.len(), list.steps.len(), list.uses.len());
    format!("{takes} go in, {steps} steps on its floor, {uses} lines in all")
}

/// The inside of a Function that nobody would write.
fn made_up(which: &str) -> Result<OpenedFunction, String> {
    let (takes, steps, uses) = match which {
        "inputs" => (65_600, 3, 0),
        "steps" => (0, 2_000, 0),
        "lines" => (100_000, 3, 100_000),
        "names" | "calls" | "within" | "ways" => (0, 2_000, 0),
        "apart" => (50, 2_000, 50),
        _ => {
            let all = "inputs, steps, lines, names, calls, within, ways or apart for MADE_UP";
            return Err(missing(&[all]));
        }
    };
    let code = |text: &str| CodeText::new(text);
    let input = |number| Input {
        name: code(&format!("input_{number}")),
        written_type: Some(code("Vec<String>")),
    };
    let lines = LineRange::new(1, 1).map_err(text)?;
    // They differ, so that egui can't keep one picture of the letters for all.
    let name = |number: u32| match which {
        "names" | "calls" | "within" | "ways" | "apart" => {
            format!("{number}{}", "::repeat".repeat(125))
        }
        _ => format!("std::iter::repeat_{number}"),
    };
    let calls = which == "calls";
    let call = |number| {
        Some(Call {
            place: Place {
                line: LineNumber::new(1).ok()?,
                column: Column::new(number),
            },
            name: code("f"),
            text: code("f ( )"),
            called: Called::NotKnown,
        })
    };
    let step = |number: u32| {
        let is_user = number == 2 || which == "apart";
        let of_middle = if is_user { uses } else { 0 };
        let inputs = (1..=of_middle).filter_map(InputNumber::new);
        Some(InnerStep {
            number: InnerNumber::new(number)?,
            symbol: Symbol::Cube,
            name: code(&name(number)),
            bound_to: Some(code("something")),
            text: code("f ( )"),
            lines,
            may_leave: calls.then_some(Leaves::Call),
            only_in_closures: BTreeSet::new(),
            called: calls.then_some(Called::NotKnown),
            calls: call(number).into_iter().filter(|_| calls).collect(),
            uses: inputs.map(Source::Input).collect(),
            inside: vec![],
            ways: vec![],
        })
    };
    // A step counts before those in it.
    let steps = if matches!(which, "within" | "ways") {
        let around = step(1).into_iter();
        let mut inside: Vec<_> = (2..=steps).filter_map(step).collect();
        let mut ways = vec![];
        if which == "ways" {
            let on_each = inside.len().div_ceil(WAYS);
            ways.extend(inside.chunks(on_each).map(|steps| Way {
                answer: steps[0].name.clone(),
                leaves: Some(Leaves::Call),
                steps: steps.to_vec(),
            }));
            inside.clear();
        }
        around
            .map(|around| InnerStep {
                symbol: if ways.is_empty() {
                    Symbol::Hexagon(Each::Loop)
                } else {
                    Symbol::Diamond
                },
                inside: inside.clone(),
                ways: ways.clone(),
                ..around
            })
            .collect()
    } else {
        (1..=steps).filter_map(step).collect()
    };
    let inside = InsideParts {
        takes: (1..=takes).map(input).collect(),
        gives: Some(code("String")),
        steps,
        left_out: vec![],
        text: code("{ }"),
    };
    let mut base = inside.clone();
    if which == "apart" {
        for step in &mut base.steps {
            step.name = code(&format!("old{}", step.name.as_str()));
            step.text = code("g ( )");
        }
    }
    let list = compare(Sides::Both {
        base: Inside::new(lines, base).map_err(text)?,
        head: Inside::new(lines, inside).map_err(text)?,
    });
    let placed = place_inside(&list);
    Ok(OpenedFunction::Whole(InsideInPlace { list, placed }))
}

/// Measures frames that stand still in front of this thing, or that move from this size, with a
/// screen reader or without.
fn frames(mut zoom: Zoom, thing: &BlockId, moving: Option<f64>, is_told: bool) {
    let mut frame = 0;
    let from = zoom.camera().clone();
    measure(is_told, moving.is_none() && is_function(thing), |ui| {
        if let Some(size) = moving {
            let way = (frame % (2 * WAY)).abs_diff(WAY) as f64 / WAY as f64;
            zoom.look_from(Camera {
                size: size * (0.5 + 0.5 * way),
                ..from.clone()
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
    measure(false, false, |ui| {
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
fn measure(is_told: bool, has_pointer: bool, mut show: impl FnMut(&mut Ui)) {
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
    if has_pointer {
        input.events = vec![Event::PointerMoved((PANE / 2.0).to_pos2())];
    }
    for frame in 0..FIRST + FRAMES {
        input.time = Some(frame as f64 / 60.0);
        let start = Instant::now();
        let mut output = context.run_ui(input.clone(), &mut show);
        let shown = start.elapsed();
        input.events.clear();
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
