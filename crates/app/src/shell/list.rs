//! The list of the newest Commits, to pick a Pull request from.

use egui::accesskit::Role;
use egui::style::ScrollAnimation;
use egui::{Key, Rect, Response, ScrollArea, Sense, Stroke, Ui, UiBuilder, WidgetInfo, vec2};
use service::api::HistoryEntry;

use super::{Fonts, List, Shell, bar, column, words, write_aloud};
use crate::look;
use crate::panels::draw::{self, fit, plain, write};
use crate::panels::keys;
use crate::panels::letters::{Letters, told};

/// How wide it is at the most.
const WIDTH: f32 = 880.0;
/// The height of a row.
const ROW: f32 = 40.0;
/// How wide the numbers and the ids are.
const NUMBER: f32 = 72.0;
const ID: f32 = 60.0;
/// What stays free between two columns, and at the ends of a row.
const GAP: f32 = 12.0;

/// Draws it, and gives whether you want to open another Repository.
pub(super) fn show(shell: &mut Shell, ui: &mut Ui, room: Rect) -> bool {
    let Some(open) = &shell.repository else {
        return false;
    };
    let top = room.with_max_y(room.min.y + bar::HEIGHT);
    let [another] = bar::show(
        ui,
        top,
        &mut shell.fonts,
        &open.name,
        ["Open another repository"],
    );

    let below = room.with_min_y(top.max.y).shrink2(vec2(0.0, 20.0));
    let mut ui = ui.new_child(UiBuilder::new().max_rect(column(below, WIDTH)));
    ui.shrink_clip_rect(room.with_min_y(top.max.y));
    ui.spacing_mut().item_spacing.y = 12.0;
    let width = ui.available_width();
    let name = "Pick a pull request";
    let title = plain(name, look::title(23.0), look::TEXT);
    write(&mut ui, fit(title, width, 1), name);
    shell.write_status(&mut ui);

    let fonts = &mut shell.fonts;
    let list = shell.repository.as_mut().map(|open| &mut open.list);
    let letters = &mut fonts.text;
    let main = match list {
        Some(List::Read {
            commits,
            selected,
            in_view_at,
        }) if !commits.is_empty() => Some(rows(&mut ui, fonts, commits, selected, in_view_at)),
        Some(List::Read { .. }) => {
            write_aloud(&mut ui, letters, words::NO_COMMIT, look::TEXT);
            Some(another.clone())
        }
        Some(List::Failed(reason)) => {
            write_aloud(&mut ui, letters, reason, look::REMOVED_TEXT);
            Some(another.clone())
        }
        Some(List::Reading) | None => {
            write_aloud(&mut ui, letters, words::READING, look::SECONDARY_TEXT);
            None
        }
    };
    if let Some(main) = main {
        shell.focus(&main);
    }
    another.clicked()
}

/// The rows in all the room that is left. They are one stop for the focus.
fn rows(
    ui: &mut Ui,
    fonts: &mut Fonts,
    commits: &[HistoryEntry],
    selected: &mut usize,
    in_view_at: &mut f32,
) -> Response {
    let sense = Sense::focusable_noninteractive();
    let (room, list) = ui.allocate_exact_size(ui.available_size(), sense);
    list.widget_info(|| WidgetInfo::labeled(Role::ListBox, true, "Commits"));
    let page = ((room.height() / ROW) as usize).saturating_sub(1).max(1);
    let last = commits.len() - 1;
    // A new list, or room of another height, can leave the selected row out of view.
    let mut is_to_be_seen = *in_view_at != room.height();
    *in_view_at = room.height();
    for key in keys(ui, &[list.id]) {
        let to = match key {
            Key::ArrowUp => selected.saturating_sub(1),
            Key::ArrowDown => *selected + 1,
            Key::PageUp => selected.saturating_sub(page),
            Key::PageDown => *selected + page,
            _ => continue,
        };
        *selected = to.min(last);
        is_to_be_seen = true;
    }

    let inside = UiBuilder::new().max_rect(room);
    let mut place = ui.new_child(inside.accessibility_parent(list.id));
    let area = ScrollArea::vertical().id_salt("commits").auto_shrink(false);
    let area = area.min_scrolled_height(0.0);
    area.show(&mut place, |ui| {
        ui.spacing_mut().item_spacing.y = 0.0;
        for (i, commit) in commits.iter().enumerate() {
            let size = vec2(ui.available_width(), ROW);
            let (room, row) = ui.allocate_exact_size(size, Sense::CLICK);
            if row.clicked() {
                *selected = i;
                list.request_focus();
            }
            let is_selected = i == *selected;
            if is_selected && is_to_be_seen {
                ui.scroll_to_rect_animation(room, None, ScrollAnimation::none());
            }
            draw_row(ui, fonts, room, commit, is_selected);
            tell_row(ui, &list, &row, commit, is_selected);
        }
    });
    draw::focus_ring(ui, &list);
    list
}

fn draw_row(ui: &Ui, fonts: &mut Fonts, room: Rect, commit: &HistoryEntry, is_selected: bool) {
    let painter = ui.painter();
    if is_selected {
        painter.rect_filled(room, 0, look::CURRENT_STEP);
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
