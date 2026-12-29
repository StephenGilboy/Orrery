//! How long the code of a Function takes to be drawn, at sizes that somebody could make up.
//!
//! ```text
//! follow lines|line|word [told]
//! ```
//!
//! `lines` is a Function of 100,000 lines. `line` has one line of a megabyte before a hundred short
//! ones, which is lit and full of a name that counts, and in `word` most of it is one word. `told` measures it for someone with a screen reader. It draws
//! without a window and leaves out what the graphics card and its driver do.
//!
//! The two stops are far from each other, so that going from one to the other moves the code. After
//! each kind of frame it says how many different views of the code these were.
//!
//! For each it measures the first frame, a frame at rest, one while the code scrolls, the one after
//! going to the next stop, the one after changing the version, first and later, and the first one
//! at another width.

use std::collections::BTreeSet;
use std::env;
use std::fmt::Display;
use std::num::NonZeroU32;
use std::process::ExitCode;
use std::sync::Arc;
use std::time::{Duration, Instant};

use app::follow::code::{At, Code, Shown};
use app::look;
use core_rules::model::{
    CommitId, Function, FunctionId, FunctionLines, LineRange, PullRequestId, QualifiedName,
    RepoPath, Side,
};
use core_rules::walk::InnerPath;
use egui::epaint::ClippedShape;
use egui::{Context, Event, Key, Modifiers, RawInput, Rect, Shape, Vec2, vec2};
use service::api::queries::FunctionSource;

/// The pane beside the map in a window of 1440 by 900, on a screen with two pixels a point.
const PANE: Vec2 = vec2(620.0, 560.0);
const NARROW: Vec2 = vec2(500.0, 560.0);
const PIXELS_PER_POINT: f32 = 2.0;
const FRAMES: usize = 200;
const LINES: u32 = 100_000;
const MEGABYTE: usize = 1_000_000;

fn main() -> ExitCode {
    let mut wanted = env::args().skip(1);
    let what = wanted.next().unwrap_or_default();
    let is_told = wanted.next().is_some_and(|it| it == "told");
    match measure(&what, is_told) {
        Ok(()) => ExitCode::SUCCESS,
        Err(why) => {
            eprintln!("{why}");
            ExitCode::FAILURE
        }
    }
}

/// What stands in the pane.
struct Beside {
    context: Context,
    code: Code,
    sources: [Arc<FunctionSource>; 2],
    steps: [(InnerPath, LineRange); 2],
    side: usize,
    step: usize,
    size: Vec2,
    frame: u32,
    /// What was in view since this was emptied.
    views: BTreeSet<View>,
}

/// As much of a frame as tells where the code is scrolled to: how far up the line at the top
/// begins, and the last row.
#[derive(PartialEq, Eq, PartialOrd, Ord)]
struct View(i64, String);

impl View {
    fn of(shapes: &[ClippedShape]) -> Self {
        let mut top = 0;
        let mut last = String::new();
        for it in shapes {
            match &it.shape {
                Shape::Rect(rect) => top = top.min(rect.rect.min.y as i64),
                Shape::Text(text) => text.galley.text().clone_into(&mut last),
                _ => {}
            }
        }
        Self(top, last)
    }
}

fn measure(what: &str, is_told: bool) -> Result<(), String> {
    let context = Context::default();
    if is_told {
        context.enable_accesskit();
    }
    context.set_fonts(look::fonts());
    let (text, first, second) = match what {
        "lines" => {
            let line = |n| format!("    const value{n} = slug.trim(); // and some more words\n");
            ((1..=LINES).map(line).collect(), 10, LINES - 10)
        }
        "line" => {
            let line = "f(slug, 1); ".repeat(MEGABYTE / 12);
            (format!("{line}\n{}", "slug\n".repeat(100)), 1, 100)
        }
        "word" => {
            let line = "\u{e9}".repeat(MEGABYTE / 2);
            (format!("slug {line}\n{}", "slug\n".repeat(100)), 1, 100)
        }
        _ => return Err("follow lines|line|word [told]".to_owned()),
    };
    let step = |number, line| {
        let path = InnerPath::new(vec![NonZeroU32::MIN.saturating_add(number)]).map_err(why)?;
        let lines = LineRange::new(line, line).map_err(why)?;
        Ok::<_, String>((path, lines))
    };
    let mut beside = Beside {
        context,
        code: Code::default(),
        sources: [source(&text, Side::Head)?, source(&text, Side::Base)?],
        steps: [step(0, first)?, step(1, second)?],
        side: 0,
        step: 0,
        size: PANE,
        frame: 0,
        views: BTreeSet::new(),
    };
    println!("first: {:.2} ms", ms(beside.frame(vec![])));
    beside.many("at rest", |_| vec![]);
    let key = Event::Key {
        key: Key::Tab,
        physical_key: None,
        pressed: true,
        repeat: false,
        modifiers: Modifiers::NONE,
    };
    beside.frame(vec![key]);
    beside.many("scrolling", |_| vec![down()]);
    beside.many("the next stop", |it| {
        it.step = 1 - it.step;
        vec![]
    });
    beside.side = 1;
    println!(
        "the other version, first: {:.2} ms",
        ms(beside.frame(vec![]))
    );
    beside.many("the other version, later", |it| {
        it.side = 1 - it.side;
        vec![]
    });
    beside.size = NARROW;
    println!("another width: {:.2} ms", ms(beside.frame(vec![])));
    Ok(())
}

fn down() -> Event {
    Event::Key {
        key: Key::PageDown,
        physical_key: None,
        pressed: true,
        repeat: false,
        modifiers: Modifiers::NONE,
    }
}

impl Beside {
    /// How long one frame takes, with its triangles.
    fn frame(&mut self, events: Vec<Event>) -> Duration {
        self.frame += 1;
        let mut input = RawInput {
            screen_rect: Some(Rect::from_min_size(egui::Pos2::ZERO, self.size)),
            time: Some(f64::from(self.frame) / 60.0),
            events,
            ..RawInput::default()
        };
        let viewport = input.viewports.entry(input.viewport_id).or_default();
        viewport.native_pixels_per_point = Some(PIXELS_PER_POINT);
        let names = BTreeSet::from(["slug"]);
        let source = self.sources.get(self.side);
        let (Some(source), Some((step, lines))) = (source, self.steps.get(self.step)) else {
            return Duration::ZERO;
        };
        let at = At {
            step,
            lines: *lines,
            names: &names,
        };
        let code = &mut self.code;
        let start = Instant::now();
        let mut output = self.context.run_ui(input, |ui| {
            code.show(ui, Shown::Code(source), Some(at));
        });
        let shapes = std::mem::take(&mut output.shapes);
        let view = View::of(&shapes);
        let drawn = self.context.tessellate(shapes, output.pixels_per_point);
        let took = start.elapsed();
        drop(drawn);
        self.views.insert(view);
        output.drop_without_applying_deltas();
        took
    }

    /// Measures many frames, each after this.
    fn many(&mut self, what: &str, mut change: impl FnMut(&mut Self) -> Vec<Event>) {
        self.views.clear();
        let mut frame = || {
            let events = change(self);
            self.frame(events)
        };
        let mut times: Vec<_> = (0..FRAMES).map(|_| frame()).collect();
        times.sort();
        let at = |part: usize| times.get((times.len() - 1) * part / 100);
        let [middle, most, worst] = [50, 95, 100].map(|part| at(part).copied().map_or(0.0, ms));
        println!(
            "{what}: middle {middle:.2} ms, 95 of 100 under {most:.2} ms, worst {worst:.2} ms, {} views",
            self.views.len()
        );
    }
}

fn ms(took: Duration) -> f64 {
    took.as_secs_f64() * 1000.0
}

fn why(it: impl Display) -> String {
    it.to_string()
}

/// A Function that is all of its File, with every second line changed.
fn source(text: &str, side: Side) -> Result<Arc<FunctionSource>, String> {
    let commit = |c: &str| CommitId::new(&c.repeat(40)).map_err(why);
    let last = u32::try_from(text.lines().count()).map_err(why)?;
    let changed = (1..=last).step_by(2).map(|line| LineRange::new(line, line));
    let lines = LineRange::new(1, last).map_err(why)?;
    Ok(Arc::new(FunctionSource {
        pull_request: PullRequestId {
            base: commit("a")?,
            head: commit("b")?,
        },
        side,
        function: Function {
            id: FunctionId {
                path: RepoPath::new("src/lib.rs").map_err(why)?,
                name: QualifiedName::new("made_up").map_err(why)?,
            },
            lines: FunctionLines::new(None, None, Some(lines)).map_err(why)?,
            is_test: false,
        },
        text: text.to_owned(),
        changed: changed.collect::<Result<_, _>>().map_err(why)?,
    }))
}
