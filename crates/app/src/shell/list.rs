//! The list of the newest Commits, to pick a Pull request from, and the field to name one.

use egui::accesskit::Role;
use egui::style::ScrollAnimation;
use egui::{
    CornerRadius, Frame, Id, Key, Margin, Rect, Response, ScrollArea, Sense, Stroke, TextEdit, Ui,
    UiBuilder, WidgetInfo, vec2,
};
use service::api::HistoryEntry;

use super::{
    Focus, Fonts, List, Picked, Place, Press, Shell, bar, column, diagnostics, words, write_aloud,
};
use crate::look;
use crate::panels::draw::{self, Look, fit, plain, write};
use crate::panels::keys;
use crate::panels::letters::{Letters, told};

/// How wide it is at the most.
const WIDTH: f32 = 880.0;
/// How wide the field is at the most, and how many letters it takes.
const FIELD: f32 = 420.0;
const LETTERS: usize = 200;
/// The id of the rows, which has to stay the same when a line comes in above them.
const ROWS: &str = "the newest Commits";
/// The height of a row.
const ROW: f32 = 40.0;
/// How wide the numbers and the ids are.
const NUMBER: f32 = 72.0;
const ID: f32 = 60.0;
/// What stays free between two columns, and at the ends of a row.
const GAP: f32 = 12.0;

/// Draws it, and gives what you want of it.
pub(super) fn show(shell: &mut Shell, ui: &mut Ui, room: Rect) -> Option<Press> {
    let name = &shell.repository.as_ref()?.name;
    let top = room.with_max_y(room.min.y + bar::HEIGHT);
    let another = "Open another repository";
    let (back, diagnostics, another) = match &shell.pull_request {
        Some(open) => {
            let back = format!("Back to {}", open.name);
            let buttons = [&back, diagnostics::NAME, another];
            let [back, diagnostics, another] =
                bar::show(ui, top, &mut shell.fonts, name, None, buttons);
            (Some(back), diagnostics, another)
        }
        None => {
            let buttons = [diagnostics::NAME, another];
            let [diagnostics, another] = bar::show(ui, top, &mut shell.fonts, name, None, buttons);
            (None, diagnostics, another)
        }
    };

    shell.focus_after_diagnostics(&diagnostics);
    let is_to_diagnostics = draw::is_pressed(ui, &diagnostics);
    // `Close` was in its place, and the key can still be down.
    let is_another = draw::is_pressed(ui, &another);

    let below = room.with_min_y(top.max.y).shrink2(vec2(0.0, 20.0));
    let mut ui = ui.new_child(UiBuilder::new().max_rect(column(below, WIDTH)));
    ui.shrink_clip_rect(room.with_min_y(top.max.y));
    ui.spacing_mut().item_spacing.y = 12.0;
    let width = ui.available_width();
    let name = "Pick a pull request";
    let title = plain(name, look::title(23.0), look::TEXT);
    write(&mut ui, fit(title, width, 1), name);
    let (field, is_sent) = field(&mut ui, &mut shell.typed);
    shell.write_status(&mut ui);

    let fonts = &mut shell.fonts;
    let list = shell.repository.as_mut().map(|open| &mut open.list);
    let letters = &mut fonts.text;
    let mut chosen = None;
    let mut rows_at = None;
    match list {
        Some(List::Read { commits, place }) if !commits.is_empty() => {
            let (list, is_chosen) = rows(&mut ui, fonts, commits, place);
            rows_at = Some(list);
            let commit = commits.get(place.selected).filter(|_| is_chosen);
            chosen = commit.map(|commit| Picked::of(commit, Focus::Rows));
        }
        Some(List::Read { .. }) => write_aloud(&mut ui, letters, words::NO_COMMIT, look::TEXT),
        Some(List::Failed(reason)) => write_aloud(&mut ui, letters, reason, look::REMOVED_TEXT),
        Some(List::Reading) | None => {
            write_aloud(&mut ui, letters, words::READING, look::SECONDARY_TEXT);
        }
    }
    let focused = ui.memory(|memory| memory.focused());
    if rows_at.is_none() && focused == Some(Id::unique(ROWS)) {
        shell.focus_due = Some(Focus::Main);
    }
    shell.focus(&field, rows_at.as_ref());

    if let Some(picked) = chosen {
        Some(Press::Open(picked))
    } else if is_sent {
        Some(Press::Find)
    } else if back.is_some_and(|back| back.clicked()) {
        Some(Press::ToPullRequest)
    } else if is_to_diagnostics {
        Some(Press::ToDiagnostics)
    } else {
        is_another.then_some(Press::ChooseFolder)
    }
}

/// The field for an id or a number, with its button, and whether to look for what it holds.
fn field(ui: &mut Ui, typed: &mut String) -> (Response, bool) {
    let width = ui.available_width();
    let what = plain(words::WHAT_TO_TYPE, look::text(14.0), look::SECONDARY_TEXT);
    let what = write(ui, fit(what, width, 2), words::WHAT_TO_TYPE);
    let place = ui.horizontal(|ui| {
        ui.spacing_mut().item_spacing.x = GAP;
        let open = plain("Open", look::text(14.0), look::TEXT);
        let button = ui.painter().layout_job(open).size() + vec2(28.0, 20.0);
        let frame = Frame::new()
            .stroke(Stroke::new(1.0, look::SECONDARY_TEXT))
            .corner_radius(CornerRadius::same(draw::ROUND))
            .inner_margin(Margin::symmetric(10, 0));
        let size = vec2((width - button.x - GAP).clamp(0.0, FIELD), button.y);
        let field = TextEdit::singleline(typed)
            .id(Id::unique("the Commit to open"))
            .char_limit(LETTERS)
            .font(look::text(14.0))
            .text_color(look::TEXT)
            .align(egui::Align2::LEFT_CENTER)
            .frame(frame);
        let field = ui.add_sized(size, field).labelled_by(what.id);
        // Return ends the typing in egui, but not here.
        let is_sent = field.lost_focus() && ui.input(|input| input.key_pressed(Key::Enter));
        if is_sent {
            field.request_focus();
        }
        draw::focus_ring(ui, &field);
        let open = draw::button(ui, "Open", "Open", Look::Other);
        (field, is_sent || open.clicked())
    });
    place.inner
}

/// The rows in all the room that is left, and whether to open the selected one. They are one stop
/// for the focus.
fn rows(
    ui: &mut Ui,
    fonts: &mut Fonts,
    commits: &[HistoryEntry],
    place: &mut Place,
) -> (Response, bool) {
    let sense = Sense::focusable_noninteractive();
    let (_, room) = ui.allocate_space(ui.available_size());
    let list = ui.interact(room, Id::unique(ROWS), sense);
    list.widget_info(|| WidgetInfo::labeled(Role::ListBox, true, "Commits"));
    let page = ((room.height() / ROW) as usize).saturating_sub(1).max(1);
    let last = commits.len() - 1;
    // A new list, or room of another height, would leave the selected row out of view.
    let mut is_to_be_seen = place.is_in_view && place.height != room.height();
    let mut is_chosen = false;
    for key in keys(ui, &[list.id]) {
        let to = match key {
            Key::ArrowUp => place.selected.saturating_sub(1),
            Key::ArrowDown => place.selected + 1,
            Key::PageUp => place.selected.saturating_sub(page),
            Key::PageDown => place.selected + page,
            Key::Enter => {
                is_chosen = true;
                break;
            }
            _ => continue,
        };
        place.selected = to.min(last);
        is_to_be_seen = true;
    }

    let inside = UiBuilder::new().max_rect(room);
    let mut inside = ui.new_child(inside.accessibility_parent(list.id));
    let area = ScrollArea::vertical().id_salt("commits").auto_shrink(false);
    let area = area.min_scrolled_height(0.0);
    let area = area.show(&mut inside, |ui| {
        ui.spacing_mut().item_spacing.y = 0.0;
        for (i, commit) in commits.iter().enumerate() {
            let size = vec2(ui.available_width(), ROW);
            let (room, row) = ui.allocate_exact_size(size, Sense::CLICK);
            if row.clicked() {
                place.selected = i;
                is_chosen = true;
            }
            let is_selected = i == place.selected;
            if is_selected && is_to_be_seen {
                ui.scroll_to_rect_animation(room, None, ScrollAnimation::none());
            }
            draw_row(ui, fonts, room, commit, is_selected);
            tell_row(ui, &list, &row, commit, is_selected);
        }
    });
    let from_top = place.selected as f32 * ROW - area.state.clamped_offset().y;
    place.is_in_view = from_top > -ROW && from_top < room.height();
    place.height = room.height();
    draw::focus_ring(ui, &list);
    (list, is_chosen)
}

fn draw_row(ui: &Ui, fonts: &mut Fonts, room: Rect, commit: &HistoryEntry, is_selected: bool) {
    let painter = ui.painter();
    if is_selected {
        painter.rect_filled(room, 0, look::CURRENT_STEP);
        painter.rect_filled(room.with_max_x(room.min.x + 3.0), 0, look::DONE);
    }
    let line = Stroke::new(1.0, look::TILE);
    painter.hline(room.x_range(), room.max.y - 0.5, line);
    let title_ends = (room.width() - ID - 2.0 * GAP).max(0.0);
    let title_at = GAP + NUMBER;
    let number = commit.number.map(|number| format!("#{number}"));
    let columns = [
        (GAP, title_at - GAP, number.unwrap_or_default(), true),
        (
            title_at,
            title_ends,
            commit.title.as_str().to_owned(),
            false,
        ),
        (
            title_ends + GAP,
            room.width(),
            words::short(&commit.id),
            true,
        ),
    ];
    for (left, right, text, is_code) in columns {
        let (letters, color): (&mut Letters, _) = if is_code {
            (&mut fonts.small, look::SECONDARY_TEXT)
        } else {
            (&mut fonts.text, look::TEXT)
        };
        let job = letters.drawn(ui, &text, color);
        let galley = painter.layout_job(fit(job, (right - left).max(0.0), 1));
        let y = (ROW - galley.size().y) / 2.0;
        painter.galley(room.min + vec2(left, y), galley, color);
    }
}

fn tell_row(ui: &Ui, list: &Response, row: &Response, commit: &HistoryEntry, is_selected: bool) {
    let number = commit.number.map(|number| format!("#{number}, "));
    let title = told(commit.title.as_str());
    let id = words::short(&commit.id);
    let told = format!("{}{title}, {id}", number.unwrap_or_default());
    row.widget_info(|| WidgetInfo::labeled(Role::ListBoxOption, true, &told));
    ui.ctx().accesskit_node_builder(row.id, |node| {
        node.set_selected(is_selected);
    });
    if is_selected {
        ui.ctx().accesskit_node_builder(list.id, |node| {
            node.set_active_descendant(row.id.accesskit_id());
        });
    }
}
