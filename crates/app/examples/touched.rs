//! How long a frame of the list of what was touched takes, with as much in it as somebody could
//! put there.
//!
//! ```text
//! touched functions|others rest|moves|opens|steps|told|told-opens
//! ```
//!
//! `functions` has 2,000 rows of the current Step, of Functions with names of 1,000 letters.
//! `others` has 1,000 folders with 50 Packages in each that weren't touched, with names as long.
//! `rest` stands still, `moves` scrolls a few rows in each frame, `opens` closes and opens the first
//! Package in turn, so that the rows are made anew each time, `steps` makes the first Step and the
//! second the current one in turn, and `told` and `told-opens` scroll and open for someone with a
//! screen reader. Every second frame is counted by itself: with `opens` one of the two lines is
//! what opening takes, and the other what closing does. The first frame is there too, with the time that making the list
//! takes: it is what somebody waits for who opens such a Pull request, and it has the letters in it
//! that egui makes once. There is no window: what the graphics card and its driver do is left out.

use std::collections::BTreeSet;
use std::env;
use std::sync::Arc;
use std::time::{Duration, Instant};

use app::look;
use app::touched::List;
use core_rules::model::{
    FileStatus, FunctionChange, FunctionEdit, FunctionId, Kind, LineCount, PackageRoot,
    QualifiedName, RepoPath,
};
use core_rules::touched::{
    ChangedLines, Folder, PackageName, StepFiles, Touched, TouchedFile, TouchedFunction,
    TouchedPackage,
};
use core_rules::world::Presence;
use egui::epaint::ClippedShape;
use egui::{
    Context, Event, Galley, Key, Modifiers, MouseWheelSource, MouseWheelUnit, Pos2, RawInput, Rect,
    Shape, TouchPhase, Vec2, vec2,
};
use service::map::BlockId;
use service::steps::StepNumber;

/// What the list has in a window of 1440 by 900, on a screen with two pixels a point.
const PANE: Vec2 = Vec2::new(580.0, 800.0);
const PIXELS_PER_POINT: f32 = 2.0;
/// How many frames are measured, after so many in which egui makes the letters.
const FRAMES: usize = 500;
const FIRST: usize = 20;
/// How many letters a name has.
const LETTERS: usize = 1_000;

fn main() -> Result<(), String> {
    let arguments: Vec<_> = env::args().skip(1).collect();
    let arguments: Vec<_> = arguments.iter().map(String::as_str).collect();
    let [
        what,
        how @ ("rest" | "moves" | "opens" | "steps" | "told" | "told-opens"),
    ] = arguments[..]
    else {
        return Err("give functions|others and rest|moves|opens|steps|told|told-opens".to_owned());
    };
    let touched = match what {
        "functions" => functions(),
        "others" => others(),
        _ => return Err("the first is functions or others".to_owned()),
    };
    let step = StepNumber::new(1).ok_or("there is no first Step")?;
    let second = StepNumber::new(2).ok_or("there is no second Step")?;
    let touched = Arc::new(touched?);
    let start = Instant::now();
    let mut list = List::new(touched, step);
    let made = start.elapsed();

    let context = Context::default();
    if how.starts_with("told") {
        context.enable_accesskit();
    }
    context.set_fonts(look::fonts());
    let mut input = RawInput {
        screen_rect: Some(Rect::from_min_size(Pos2::ZERO, PANE)),
        focused: true,
        ..RawInput::default()
    };
    let viewport = input.viewports.entry(input.viewport_id).or_default();
    viewport.native_pixels_per_point = Some(PIXELS_PER_POINT);
    list.take_the_focus();
    let mut times = vec![];
    let mut nodes = 0;
    let mut seen = BTreeSet::new();
    for frame in 0..FIRST + FRAMES {
        input.time = Some(frame as f64 / 60.0);
        input.events = match how {
            "rest" | "steps" => vec![],
            "opens" | "told-opens" => opens(frame),
            _ => moves(frame),
        };
        let start = Instant::now();
        if how == "steps" {
            list.go_to(if frame.is_multiple_of(2) {
                step
            } else {
                second
            });
        }
        let mut output = context.run_ui(input.clone(), |ui| {
            list.show(ui);
        });
        let shapes = std::mem::take(&mut output.shapes);
        let texts: Vec<_> = shapes.iter().filter_map(galley).collect();
        let _ = context.tessellate(shapes, output.pixels_per_point);
        times.push(start.elapsed());
        seen.extend(texts.iter().map(|its| its.text().to_owned()));
        let tree = output.platform_output.accesskit_update.as_ref();
        nodes = tree.map_or(0, |tree| tree.nodes.len());
        output.drop_without_applying_deltas();
    }
    println!("{nodes} nodes for a reader");
    println!("{} different texts were in view", seen.len());
    let first = milliseconds(&times[0]);
    println!(
        "made in {:.2} ms, first frame {first:.2} ms",
        milliseconds(&made)
    );
    let of = |odd: bool| {
        let its = times.iter().enumerate().skip(FIRST);
        let its = its.filter(|(at, _)| at.is_multiple_of(2) != odd);
        its.map(|(_, took)| *took).collect::<Vec<_>>()
    };
    println!("even frames: {}", summary(of(false)));
    println!("odd frames:  {}", summary(of(true)));
    Ok(())
}

/// A few rows down in each frame, and up again after a while.
fn moves(frame: usize) -> Vec<Event> {
    let down = if frame % 200 < 100 { -1.0 } else { 1.0 };
    vec![
        Event::PointerMoved((PANE / 2.0).to_pos2()),
        Event::MouseWheel {
            unit: MouseWheelUnit::Point,
            delta: vec2(0.0, 90.0 * down),
            phase: TouchPhase::Move,
            source: MouseWheelSource::Trackpad,
            modifiers: Modifiers::NONE,
        },
    ]
}

/// Selects the first row of the Step, and then closes and opens it.
fn opens(frame: usize) -> Vec<Event> {
    let key = match frame {
        0..5 => return vec![],
        5 => Key::ArrowDown,
        _ if frame.is_multiple_of(2) => Key::ArrowLeft,
        _ => Key::ArrowRight,
    };
    let event = |pressed| Event::Key {
        key,
        physical_key: None,
        pressed,
        repeat: false,
        modifiers: Modifiers::NONE,
    };
    vec![event(true), event(false)]
}

/// The text of a shape, if it is one. This only counts a reference, so it takes no time.
fn galley(shape: &ClippedShape) -> Option<Arc<Galley>> {
    match &shape.shape {
        Shape::Text(text) => Some(Arc::clone(&text.galley)),
        _ => None,
    }
}

fn milliseconds(took: &Duration) -> f64 {
    took.as_secs_f64() * 1000.0
}

fn summary(mut times: Vec<Duration>) -> String {
    times.sort();
    let at = |part: usize| times.get((times.len().saturating_sub(1)) * part / 100);
    let [middle, most, worst] = [50, 95, 100].map(|part| at(part).map_or(0.0, milliseconds));
    let count = times.len();
    format!("middle {middle:.2} ms, 95 of 100 under {most:.2} ms, worst {worst:.2} ms ({count})")
}

/// A name as long as they are, with this at its end. No two begin alike.
fn long(end: usize) -> String {
    format!("{end:06}{}{end:06}", "wide_Name".repeat(LETTERS / 9))
}

fn package(root: PackageRoot, folder: String, steps: Vec<StepFiles>) -> TouchedPackage {
    TouchedPackage {
        name: PackageName {
            root,
            folder,
            manifest: None,
        },
        presence: Presence::InBoth,
        lines: ChangedLines::default(),
        steps,
        moved_out: vec![],
    }
}

/// Four Files of 499 Functions each.
fn functions() -> Result<Touched, String> {
    let files: Result<Vec<_>, String> = (0..4)
        .map(|at| {
            let path = RepoPath::new(&format!("{}.rs", long(at))).map_err(text)?;
            let functions = (0..499).map(|at| function(&path, &long(at)));
            Ok(TouchedFile {
                id: BlockId::file(&path),
                in_package: path.as_str().to_owned(),
                status: FileStatus::Added,
                lines: ChangedLines::default(),
                functions: functions.collect::<Result<_, _>>()?,
                path,
            })
        })
        .collect();
    let step = StepFiles {
        step: StepNumber::new(1).ok_or("there is no first Step")?,
        kind: Kind::Code,
        lines: ChangedLines::default(),
        files: files?,
    };
    let root = package(PackageRoot::Repository, "(root)".to_owned(), vec![step]);
    Ok(Touched {
        folders: vec![],
        root,
    })
}

fn function(path: &RepoPath, name: &str) -> Result<TouchedFunction, String> {
    let name = QualifiedName::new(name).map_err(text)?;
    let id = FunctionId {
        path: path.clone(),
        name: name.clone(),
    };
    let (added, removed) = (LineCount::new(1), LineCount::ZERO);
    let change = FunctionChange::new(id, FunctionEdit::Added, false, added, removed);
    Ok(TouchedFunction {
        id: BlockId::function(path, &name),
        change: change.map_err(text)?,
    })
}

fn others() -> Result<Touched, String> {
    let folder = |at: usize| -> Result<Folder, String> {
        let path = RepoPath::new(&long(at)).map_err(text)?;
        // No two of all of them alike, or egui would have the letters of one for the next.
        let others = (0..50).map(|its| -> Result<PackageName, String> {
            let folder = long(at * 50 + its);
            let root = RepoPath::new(&format!("{}/{folder}", path.as_str())).map_err(text)?;
            Ok(PackageName {
                root: PackageRoot::Folder(root),
                folder,
                manifest: None,
            })
        });
        Ok(Folder {
            others: others.collect::<Result<_, _>>()?,
            path: Some(path),
            touched: vec![],
        })
    };
    let Touched { root, .. } = functions()?;
    let mut root = root;
    for step in &mut root.steps {
        step.files.truncate(1);
        for file in &mut step.files {
            file.functions.clear();
        }
    }
    Ok(Touched {
        folders: (0..1_000).map(folder).collect::<Result<_, _>>()?,
        root,
    })
}

fn text(error: impl ToString) -> String {
    error.to_string()
}
