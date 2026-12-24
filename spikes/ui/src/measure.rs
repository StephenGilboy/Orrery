//! Times 600 frames of each of two maps, from the start of one frame to the start of the next.
use std::sync::Arc;
use std::sync::atomic::{AtomicUsize, Ordering};
use std::time::{Duration, Instant};

use eframe::egui::{Context, Rect, ViewportCommand};

use crate::scene::{Camera, Scene};

const DROPPED: usize = 60;
const TIMED: usize = 600;
const LONGEST: Duration = Duration::from_secs(180);

pub struct Run {
    pub frames: Vec<Duration>,
    pub labels: Vec<usize>,
    /// Frames that never reached the screen. They are fast, and mean nothing.
    pub not_shown: usize,
}

impl Run {
    pub fn p95(&self) -> Option<Duration> {
        percentile(&self.frames, 95).filter(|_| self.not_shown == 0)
    }
}

fn percentile<T: Copy + Ord>(values: &[T], percent: usize) -> Option<T> {
    let mut sorted = values.to_vec();
    sorted.sort_unstable();
    sorted
        .get((sorted.len() * percent).div_ceil(100).checked_sub(1)?)
        .copied()
}

/// The camera of one timed frame of the zoom: from all of the map to a few Blocks, each frame
/// nearer by the same factor.
pub fn zoom_camera(scene: &Scene, pane: Rect, frame: usize) -> Camera {
    let whole = scene.fitted(pane);
    let block = &scene.blocks[scene.blocks.len() / 6];
    let width = |camera: &Camera| {
        let [x, y, z] = block.top();
        f64::from(
            camera.project([x + block.width / 2.0, y, z]).x
                - camera.project([x - block.width / 2.0, y, z]).x,
        )
    };
    // It ends with a Block a third as wide as the pane.
    let nearest = f64::from(pane.width()) / 3.0 / width(&whole);
    let done = frame as f64 / (TIMED - 1) as f64;
    let factor = nearest.powf(done);
    let near = whole.zoomed(factor, block.top(), pane);
    // The Block slides to the middle as the map grows, so that the pane stays filled.
    let slide = 1.0 - 1.0 / factor;
    let at = whole.project(block.top()).lerp(pane.center(), slide as f32);
    Camera {
        middle: near.middle + (at - pane.center()),
        ..near
    }
}

pub struct Measuring {
    runs: Vec<Run>,
    current: Vec<Instant>,
    labels: Vec<usize>,
    cpu: Vec<Duration>,
    began: Instant,
    hidden: usize,
    /// Counted by wgpu's own answer for each frame that got no surface.
    pub refused: Arc<AtomicUsize>,
    pub failed: Arc<AtomicUsize>,
}

impl Measuring {
    pub fn new(refused: Arc<AtomicUsize>, failed: Arc<AtomicUsize>) -> Self {
        // Until the last frame is in, it has failed.
        failed.store(1, Ordering::Relaxed);
        Self {
            runs: Vec::new(),
            current: Vec::new(),
            labels: Vec::new(),
            cpu: Vec::new(),
            began: Instant::now(),
            hidden: 0,
            refused,
            failed,
        }
    }

    pub fn first_map() -> Scene {
        Scene::crowd(100, 10, 5)
    }

    pub fn zooms(&self) -> bool {
        self.runs.len() == 1
    }

    pub fn camera(&self, scene: &Scene, pane: Rect) -> Option<Camera> {
        self.zooms().then(|| {
            zoom_camera(
                scene,
                pane,
                self.current.len().saturating_sub(DROPPED).min(TIMED - 1),
            )
        })
    }

    /// Runs on every pass, also when the window can't be seen.
    pub fn watch(&mut self, ctx: &Context) {
        ctx.request_repaint();
        let unseen = ctx
            .input(|i| i.viewport().minimized == Some(true) || i.viewport().occluded == Some(true));
        self.hidden += usize::from(unseen);
        if self.began.elapsed() > LONGEST {
            println!(
                "VOID: not done after {} s; {} passes with the window hidden",
                LONGEST.as_secs(),
                self.hidden
            );
            let cpu = percentile(&self.cpu, 50);
            println!(
                "  {} frames of this map so far; CPU alone, middle {cpu:?}",
                self.current.len()
            );
            ctx.send_viewport_cmd(ViewportCommand::Close);
        }
    }

    /// Notes the start of a frame, and gives the next map when this one has been timed.
    pub fn frame(&mut self, ctx: &Context, frame: &eframe::Frame, labels: usize) -> Option<Scene> {
        self.current.push(Instant::now());
        if self.current.len() <= DROPPED {
            self.hidden = 0;
            self.refused.store(0, Ordering::Relaxed);
            return None;
        }
        self.labels.push(labels);
        self.cpu
            .extend(frame.info().cpu_usage.map(Duration::from_secs_f32));
        if self.current.len() <= DROPPED + TIMED {
            return None;
        }
        let starts = &self.current[DROPPED..];
        self.runs.push(Run {
            frames: starts.windows(2).map(|pair| pair[1] - pair[0]).collect(),
            labels: std::mem::take(&mut self.labels),
            not_shown: self.hidden + self.refused.load(Ordering::Relaxed),
        });
        self.report(ctx);
        self.current.clear();
        self.cpu.clear();
        if self.runs.len() == 1 {
            return Some(Scene::crowd(1000, 40, 1));
        }
        self.failed.store(
            self.runs.iter().filter(|run| run.p95().is_none()).count(),
            Ordering::Relaxed,
        );
        ctx.send_viewport_cmd(ViewportCommand::Close);
        None
    }

    fn report(&self, ctx: &Context) {
        let Some(run) = self.runs.last() else { return };
        let ms = |time: Option<Duration>| {
            time.map_or("none".to_owned(), |t| {
                format!("{:.2} ms", t.as_secs_f64() * 1000.0)
            })
        };
        let name = if self.runs.len() == 1 {
            "300 Blocks, still"
        } else {
            "3,000 Blocks, zooming"
        };
        let size = ctx.input(|i| i.viewport_rect().size()) * ctx.pixels_per_point();
        println!(
            "{name}: {} frames at {} by {} pixels",
            run.frames.len(),
            size.x,
            size.y
        );
        if run.not_shown > 0 {
            println!(
                "  VOID: {} frames were not shown. Wake the screen, uncover the window, run it again.",
                run.not_shown
            );
            return;
        }
        println!("  95th percentile: {}", ms(run.p95()));
        println!(
            "  middle {}, slowest {}",
            ms(percentile(&run.frames, 50)),
            ms(percentile(&run.frames, 100))
        );
        println!(
            "  CPU alone, 95th percentile: {}",
            ms(percentile(&self.cpu, 95))
        );
        let labels = |percent| percentile(&run.labels, percent).unwrap_or_default();
        println!(
            "  labels drawn: least {}, middle {}, most {}",
            labels(0).max(run.labels.iter().copied().min().unwrap_or_default()),
            labels(50),
            labels(100)
        );
    }
}
