//! The diagnostics: what the last opening took, stage by stage, and what it left out (D-103).

use std::time::Duration;

use egui::accesskit::Role;
use egui::{Id, Key, Rect, Sense, Stroke, Ui, UiBuilder, WidgetInfo, pos2, vec2};
use service::api::Problem;
use service::api::queries::LastRun;

use super::{Asked, Fonts, Press, STATUS_ROWS, Shell, bar, column, words, write_aloud};
use crate::look;
use crate::panels::draw::{self, fit, plain, write};
use crate::panels::keys;
use crate::panels::letters::{Letters, told, told_start};
use crate::panels::scroll::Scroll;

/// What the button that opens them is called, and their title.
pub(super) const NAME: &str = "Diagnostics";
/// How wide they are at the most.
const WIDTH: f32 = 1200.0;
/// The height of the row of a problem.
const ROW: f32 = 42.0;
/// How many letters of a place or of what happened are looked at to draw a row, which is more
/// than fits.
const LETTERS: usize = 1_000;
/// What stays free between two columns of the stages.
const GAP: f32 = 24.0;

/// What is shown of the last run.
pub(super) struct Diagnostics {
    /// The one ask whose answer counts.
    asked: Asked,
    run: Run,
    scroll: Scroll,
}

enum Run {
    Reading,
    /// Nothing was opened yet.
    None,
    Done(Box<LastRun>),
}

impl Diagnostics {
    pub(super) fn new(asked: Asked) -> Self {
        Self {
            asked,
            run: Run::Reading,
            scroll: Scroll::default(),
        }
    }

    pub(super) fn ran(&mut self, asked: Asked, run: Option<LastRun>) {
        if asked == self.asked {
            self.run = run.map_or(Run::None, |run| Run::Done(Box::new(run)));
        }
    }
}

/// Draws them, and gives whether you want to go back.
pub(super) fn show(shell: &mut Shell, ui: &mut Ui, room: Rect) -> Option<Press> {
    let name = &shell.repository.as_ref()?.name;
    let top = room.with_max_y(room.min.y + bar::HEIGHT);
    let [close] = bar::show(ui, top, &mut shell.fonts, name, None, ["Close"]);
    shell.focus(&close, None);
    let is_left = ui.input(|input| input.key_pressed(Key::Escape));
    let press = (is_left || draw::is_pressed(ui, &close)).then_some(Press::CloseDiagnostics);

    let below = room.with_min_y(top.max.y).shrink2(vec2(0.0, 20.0));
    let mut ui = ui.new_child(UiBuilder::new().max_rect(column(below, WIDTH)));
    ui.spacing_mut().item_spacing.y = 12.0;
    let width = ui.available_width();
    let title = plain(NAME, look::title(23.0), look::TEXT);
    write(&mut ui, fit(title, width, 1), NAME);

    let Diagnostics { run, scroll, .. } = shell.diagnostics.as_mut()?;
    let fonts = &mut shell.fonts;
    match run {
        Run::Reading => {
            let color = look::SECONDARY_TEXT;
            write_aloud(&mut ui, &mut fonts.text, words::READING_RUN, color);
        }
        Run::None => write_aloud(&mut ui, &mut fonts.text, words::NO_RUN, look::TEXT),
        Run::Done(last) => {
            let which = words::last_run(last);
            let job = fonts.text.drawn(&ui, &which, look::TEXT);
            write(&mut ui, fit(job, width, STATUS_ROWS), &told(&which));
            stages(&mut ui, words::stages(&last.run));
            let count = words::problems(last.problems.len());
            let job = plain(&count, look::text(14.0), look::TEXT);
            write(&mut ui, fit(job, width, 1), &count);
            if !last.problems.is_empty() {
                let about = words::about_problems(last.gaps);
                let job = plain(&about, look::text(14.0), look::SECONDARY_TEXT);
                write(&mut ui, fit(job, width, usize::MAX), &about);
                problems(&mut ui, fonts, scroll, &last.problems);
            }
        }
    }
    press
}

/// The three stages in columns: the name, the time and the counts.
fn stages(ui: &mut Ui, stages: [(&str, Duration, String); 3]) {
    let width = ui.available_width();
    let stages = stages.map(|(name, duration, counts)| {
        let time = words::time(duration);
        let told = format!("{name}: {time}, {counts}");
        let name = plain(name, look::text(14.0), look::TEXT);
        let time = plain(&time, look::code(12.0), look::TEXT);
        let counts = plain(&counts, look::text(14.0), look::SECONDARY_TEXT);
        let [name, time] = [name, time].map(|job| ui.painter().layout_job(fit(job, width, 1)));
        (name, time, counts, told)
    });
    let widest = |widths: [f32; 3]| widths.into_iter().fold(0.0, f32::max);
    let of_name = widest([0, 1, 2].map(|i| stages[i].0.size().x));
    let of_time = widest([0, 1, 2].map(|i| stages[i].1.size().x));
    ui.scope(|ui| {
        ui.spacing_mut().item_spacing.y = 4.0;
        for (name, time, counts, told) in stages {
            let (room, label) = ui.allocate_exact_size(vec2(width, 20.0), Sense::hover());
            let time_ends = room.min.x + of_name + GAP + of_time;
            let left = (room.max.x - time_ends - GAP).max(0.0);
            let counts = ui.painter().layout_job(fit(counts, left, 1));
            let time_at = time_ends - time.size().x;
            for (galley, left) in [
                (name, room.min.x),
                (time, time_at),
                (counts, time_ends + GAP),
            ] {
                let at = pos2(left, room.center().y - galley.size().y / 2.0);
                ui.painter().galley(at, galley, look::TEXT);
            }
            label.widget_info(|| WidgetInfo::labeled(Role::Label, true, &told));
        }
    });
}

/// The problems in all the room that is left. They are one stop for the focus, and only those in
/// view are laid out and told.
fn problems(ui: &mut Ui, fonts: &mut Fonts, scroll: &mut Scroll, problems: &[Problem]) {
    let sense = Sense::focusable_noninteractive();
    let (_, room) = ui.allocate_space(ui.available_size());
    let list = ui.interact(room, Id::unique("the problems"), sense);
    list.widget_info(|| WidgetInfo::labeled(Role::List, true, "Problems"));
    let all = problems.len() as f32 * ROW;
    for key in keys(ui, &[list.id]) {
        scroll.press(key);
    }
    let inside = UiBuilder::new().max_rect(room);
    let mut inside = ui.new_child(inside.accessibility_parent(list.id));
    let area = scroll.area(&mut inside, "problems");
    let output = area.show_viewport(&mut inside, |ui, view| {
        ui.set_width(room.width());
        ui.set_height(all);
        // Rows are placed from the edge of the pane, as in the diff: a place among very many is
        // too large a number to draw at.
        let first = (view.min.y / ROW).floor();
        let above = view.min.y - first * ROW;
        let in_view = first as usize..(view.max.y / ROW).ceil() as usize;
        for (i, number) in in_view.enumerate() {
            let Some(problem) = problems.get(number) else {
                break;
            };
            let top = room.min.y + i as f32 * ROW - above;
            let at = Rect::from_min_size(pos2(room.min.x, top), vec2(room.width(), ROW));
            draw_problem(ui, fonts, at, problem);
            let row = ui.interact(at, list.id.with(number), Sense::hover());
            row.widget_info(|| WidgetInfo::labeled(Role::ListItem, true, told_problem(problem)));
        }
    });
    scroll.drawn(&output);
    draw::focus_ring(ui, &list);
}

fn draw_problem(ui: &Ui, fonts: &mut Fonts, room: Rect, problem: &Problem) {
    let painter = ui.painter();
    let line = Stroke::new(1.0, look::TILE);
    painter.hline(room.x_range(), room.max.y - 0.5, line);
    // How often it happened stays when what happened is cut.
    let times = plain(
        &words::times(problem),
        look::text(14.0),
        look::SECONDARY_TEXT,
    );
    let times = painter.layout_job(times);
    let start = |letters: &mut Letters, text: &str, color, width: f32| {
        let text: String = text.chars().take(LETTERS).collect();
        painter.layout_job(fit(letters.drawn(ui, &text, color), width, 1))
    };
    let inside = room.shrink2(vec2(2.0, 0.0));
    let place = start(&mut fonts.small, &problem.place, look::TEXT, inside.width());
    let width = (inside.width() - times.size().x).max(0.0);
    let color = look::SECONDARY_TEXT;
    let what = start(&mut fonts.text, &problem.what, color, width);
    let beside = inside.min + vec2(what.size().x, 20.0);
    painter.galley(inside.min + vec2(0.0, 4.0), place, look::TEXT);
    painter.galley(inside.min + vec2(0.0, 20.0), what, color);
    painter.galley(beside, times, color);
}

fn told_problem(problem: &Problem) -> String {
    let [place, what] = [&problem.place, &problem.what].map(|text| told_start(text));
    format!("{place}: {what}{}", words::times(problem))
}
