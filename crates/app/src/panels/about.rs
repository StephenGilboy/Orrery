//! `About this pull request`: the title of the Pull request and what its message says, without
//! Claude (D-127, D-141).

use egui::accesskit::Role;
use egui::text::LayoutJob;
use egui::{Color32, Id, Rect, Sense, Shape, Stroke, Ui, UiBuilder, WidgetInfo, vec2};
use service::api::{Heading, PullRequestState, Section};

use super::draw::{self, Look, fit, plain, write};
use super::explanation::Explanation;
use super::letters::told;
use super::scroll::Scroll;
use super::{Panes, words};
use crate::look;

/// The name of the view and of the button that shows it.
pub(super) const NAME: &str = "About this pull request";

/// How wide the text is at the most, and what stays free beside it at the least.
const COLUMN: f32 = 760.0;
const SIDE: f32 = 24.0;
/// What stays free above the title and below the button.
const ENDS: f32 = 28.0;
/// What stays free between two parts.
const GAP: f32 = 14.0;

/// How high the row of a section that folds is, where its heading starts and what is free between
/// it and the text.
const ROW: f32 = 35.0;
const AFTER_ARROW: f32 = 14.0;
const UNDER_ROW: f32 = 6.0;

/// How many characters of a message are drawn, in all its sections together.
const MOST: usize = 100_000;

/// What the view has, and whether it is there.
pub(super) struct About {
    pub(super) is_there: bool,
    parts: Vec<Part>,
    /// How many characters of the message are beyond the limit.
    missing: usize,
    scroll: Scroll,
    /// All of it that can have the focus.
    pub(super) stops: Vec<Id>,
}

/// A section of the message, as far as it is shown.
struct Part {
    heading: Option<Heading>,
    text: String,
    /// Whether the text is there. It always is, but for those that fold.
    is_open: bool,
    explanation: Explanation,
}

impl About {
    /// It is there from the start if there is something to read and no Step is Understood yet.
    pub(super) fn new(state: &PullRequestState) -> Self {
        let (parts, missing) = cut(&state.opened.summary.message.sections);
        let is_new = state.walkthrough.progress().understood == 0;
        let part = |(heading, text): (Option<Heading>, String)| Part {
            is_open: !folds(heading, &text),
            heading,
            text,
            explanation: Explanation::of_message(),
        };
        Self {
            is_there: is_new && !parts.is_empty(),
            parts: parts.into_iter().map(part).collect(),
            missing,
            scroll: Scroll::default(),
            stops: Vec::new(),
        }
    }

    /// Scrolls if it is a key for that.
    pub(super) fn press(&mut self, key: egui::Key) {
        self.scroll.press(key);
    }
}

/// Whether the section is mostly for the record, and so is folded at first. Without a text there is
/// nothing to fold.
fn folds(heading: Option<Heading>, text: &str) -> bool {
    let is_record = matches!(
        heading,
        Some(Heading::Security | Heading::Tests | Heading::Reviews)
    );
    is_record && !text.is_empty()
}

/// Each section with its text as far as the limit goes, and how many characters are beyond it.
/// Blank lines at the end of a section don't count.
fn cut(sections: &[Section]) -> (Vec<(Option<Heading>, String)>, usize) {
    let (mut left, mut missing) = (MOST, 0);
    let mut parts = Vec::new();
    for section in sections {
        let text = section.text().trim_end_matches([' ', '\t', '\r', '\n']);
        let count = text.chars().count();
        if left == 0 && count > 0 {
            missing += count;
            continue;
        }
        let shown = text
            .char_indices()
            .nth(left)
            .map_or(text, |(end, _)| text.get(..end).unwrap_or_default());
        parts.push((section.heading(), shown.to_owned()));
        missing += count.saturating_sub(left);
        left = left.saturating_sub(count);
    }
    (parts, missing)
}

/// Draws the view, and gives whether its button was pressed.
pub(super) fn show(panes: &mut Panes, ui: &mut Ui) -> bool {
    let Panes {
        state,
        fonts,
        about,
        ..
    } = panes;
    let (room, pane) = ui.allocate_exact_size(ui.available_size(), Sense::click());
    pane.widget_info(|| WidgetInfo::labeled(Role::Group, true, NAME));
    if pane.clicked() {
        pane.request_focus();
    }
    let mut stops = vec![pane.id];

    let inside = UiBuilder::new().max_rect(room);
    let mut ui = ui.new_child(inside.accessibility_parent(pane.id));
    ui.shrink_clip_rect(room);
    draw::set_up(&mut ui);
    ui.painter().rect_filled(room, 0, look::PANE);

    let width = (room.width() - 2.0 * SIDE).clamp(0.0, COLUMN);
    let area = about.scroll.area(&mut ui, "about");
    let summary = &state.opened.summary;
    let output = area.show(&mut ui, |ui| {
        let all = ui.available_rect_before_wrap();
        let left = room.center().x - width / 2.0;
        let column = Rect::from_x_y_ranges(left..=left + width, all.y_range());
        let column = UiBuilder::new().max_rect(column);
        let column = ui.scope_builder(column, |ui| {
            ui.spacing_mut().item_spacing.y = 0.0;
            ui.add_space(ENDS);
            let title = summary.message.title.as_str();
            let job = fonts.title.drawn(ui, title, look::TEXT);
            heading(ui, fit(job, width, usize::MAX), &told(title));
            ui.add_space(12.0);
            let totals = words::totals(summary);
            let job = plain(&totals, look::text(14.0), look::SECONDARY_TEXT);
            write(ui, fit(job, width, usize::MAX), &totals);
            ui.add_space(GAP);
            let mut is_below_row = false;
            for part in &mut about.parts {
                // Folded sections below each other are like a list.
                if !(is_below_row && folds(part.heading, &part.text)) {
                    ui.add_space(GAP);
                }
                part.show(ui, width, &mut stops);
                is_below_row = !part.is_open;
            }
            let end = match about.missing {
                _ if about.parts.is_empty() => Some(words::NO_DESCRIPTION.to_owned()),
                0 => None,
                missing => Some(words::not_shown(missing)),
            };
            if let Some(end) = end {
                ui.add_space(GAP);
                let job = plain(&end, look::text(15.0), look::SECONDARY_TEXT);
                write(ui, fit(job, width, usize::MAX), &end);
            }
            ui.add_space(24.0);
            let name = words::go_to(state.walkthrough.marker());
            let button = draw::button(ui, &name, &name, Look::Main);
            if button.gained_focus() {
                button.scroll_to_me_animation(None, egui::style::ScrollAnimation::none());
            }
            stops.push(button.id);
            ui.add_space(ENDS);
            draw::is_pressed(ui, &button)
        });
        column.inner
    });
    about.scroll.drawn(&output);
    let line = Stroke::new(1.0, look::TILE);
    ui.painter().vline(room.min.x + 0.5, room.y_range(), line);
    // Inside its edge, there is no room for it beside.
    draw::focus_ring_at(&ui, &pane, room.shrink(2.0));
    about.stops = stops;
    output.inner
}

impl Part {
    fn show(&mut self, ui: &mut Ui, width: f32, stops: &mut Vec<Id>) {
        if let Some(name) = self.heading {
            let name = name.as_str();
            if folds(self.heading, &self.text) {
                self.is_open ^= row(ui, name, width, self.is_open, stops);
                if !self.is_open {
                    return;
                }
                ui.add_space(UNDER_ROW);
            } else {
                heading(ui, fit(small_heading(name, look::TEXT), width, 1), name);
            }
        }
        let text = self.explanation.lay_out(ui, &self.text, width);
        if text.told.is_empty() {
            return;
        }
        let (room, label) = ui.allocate_exact_size(vec2(width, text.size.y), Sense::hover());
        label.widget_info(|| WidgetInfo::labeled(Role::Label, true, &text.told));
        text.draw(ui, room.min);
    }
}

fn small_heading(name: &str, color: Color32) -> LayoutJob {
    let mut job = plain(name, look::semibold(13.0), color);
    for section in &mut job.sections {
        section.format.line_height = Some(18.0);
    }
    job
}

/// The row of a section that folds, with an arrow. Gives whether it was pressed.
fn row(ui: &mut Ui, name: &str, width: f32, is_open: bool, stops: &mut Vec<Id>) -> bool {
    let (room, row) = ui.allocate_exact_size(vec2(width, ROW), Sense::click());
    stops.push(row.id);
    if row.clicked() {
        row.request_focus();
    }
    if row.gained_focus() {
        row.scroll_to_me_animation(None, egui::style::ScrollAnimation::none());
    }
    let is_pressed = draw::is_pressed(ui, &row);

    let line = Stroke::new(1.0, look::CODE);
    for y in [room.min.y, room.max.y] {
        ui.painter().hline(room.x_range(), y, line);
    }
    let arrow = if is_open {
        [vec2(-4.0, -3.0), vec2(4.0, -3.0), vec2(0.0, 4.0)]
    } else {
        [vec2(-3.0, -4.0), vec2(4.0, 0.0), vec2(-3.0, 4.0)]
    };
    let middle = room.left_center() + vec2(4.0, 0.0);
    let arrow = arrow.map(|at| middle + at).to_vec();
    let arrow = Shape::convex_polygon(arrow, look::SECONDARY_TEXT, Stroke::NONE);
    ui.painter().add(arrow);
    let job = small_heading(name, look::SECONDARY_TEXT);
    let galley = ui.painter().layout_job(fit(job, width - AFTER_ARROW, 1));
    let at = room.left_center() + vec2(AFTER_ARROW, -galley.size().y / 2.0);
    ui.painter().galley(at, galley, look::SECONDARY_TEXT);

    row.widget_info(|| WidgetInfo::labeled(Role::Button, true, name));
    ui.ctx().accesskit_node_builder(row.id, |node| {
        node.set_expanded(is_open);
    });
    draw::focus_ring(ui, &row);
    is_pressed
}

/// Writes it as [`write`] does, and a heading in the accessibility tree.
fn heading(ui: &mut Ui, job: LayoutJob, told: &str) {
    let line = write(ui, job, told);
    ui.ctx().accesskit_node_builder(line.id, |node| {
        node.set_role(Role::Heading);
    });
}

#[cfg(test)]
mod tests;
