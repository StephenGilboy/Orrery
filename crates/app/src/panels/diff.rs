//! The diff pane: the changed lines of the current Step, File by File.

use egui::accesskit::{Live, Role};
use egui::{
    Align2, Color32, FontId, Id, Rect, Sense, Stroke, Ui, UiBuilder, WidgetInfo, pos2, vec2,
};
use service::api::LineMark;
use service::api::queries::{FileDiff, StepDiff};
use service::map::{BlockId, Kind};

use super::draw::{BESIDE_PICTURE, BOX, Look, fit, focus_ring_at, write};
use super::letters::{Letters, told, told_start};
use super::place::Kept;
use super::rows::{self, Item, LETTERS, Row, Rows, Widths};
use super::scroll::ROW;
use super::{DiffPane, Panes, Read, Target, bar, draw, is_focus_lost, words};
use crate::look::{
    self,
    pictures::{self, Picture},
    words as happened,
};

/// How high the letters of the diff are.
pub(super) const SIZE: f32 = 11.5;
/// The same for the numbers of the lines.
const NUMBER: f32 = 10.0;
/// What stays free at the sides, and between a number, its sign and the text.
const SIDE: f32 = 5.0;
/// How far the rows of a change are set in from those of its File.
const SET_IN: f32 = 24.0;
/// How wide the bar is at the left of what is selected on the map.
const BAR: f32 = 3.0;

/// The rows of a diff for one size of the pane.
pub(super) struct Fitted {
    columns: Columns,
    pixels_per_point: f32,
    /// How high the pane was.
    height: f32,
    pub(super) rows: Rows,
}

/// Where a line has its parts, from the left edge of the pane.
#[derive(Clone, Copy, PartialEq)]
struct Columns {
    /// Where the number ends.
    number: f32,
    sign: f32,
    text: f32,
    /// Where a path starts, beside its picture.
    path: f32,
    /// Where the picture of a change stands, beside its checkbox if it has one, and the words of
    /// one without a picture.
    picture: f32,
    /// Where the name of a change starts.
    name: f32,
    has_boxes: bool,
    widths: Widths,
}

impl Columns {
    fn new(ui: &Ui, letters: &mut Letters, diff: &StepDiff, has_boxes: bool, width: f32) -> Self {
        let digit = ui.fonts_mut(|fonts| fonts.glyph_width(&look::code(NUMBER), '0'));
        let number = SIDE + rows::digits(diff) as f32 * digit;
        let sign = number + SIDE;
        let text = sign + letters.width(ui, '+').unwrap_or_default() + SIDE / 2.0;
        let path = SIDE + BESIDE_PICTURE;
        let picture = SIDE + SET_IN + if has_boxes { BOX + SIDE } else { 0.0 };
        let name = picture + BESIDE_PICTURE;
        let files = diff.files.iter();
        let all = files.flat_map(|file| (0..file.changes.len()).map(move |at| lines_of(file, at)));
        let longest = all.max_by_key(|lines| lines.chars().count());
        let lines = letters.length(ui, &longest.unwrap_or_default());
        Self {
            number,
            sign,
            text,
            path,
            picture,
            name,
            has_boxes,
            widths: Widths {
                line: width - text - SIDE / 2.0,
                change: width - name - lines - 3.0 * SIDE,
                words: width - name - SIDE,
                path: width - path - SIDE,
                other: width - 2.0 * SIDE,
            },
        }
    }
}

/// What was pressed in the pane.
pub(super) enum Pressed {
    /// Try to read the diff again.
    Again,
    /// Hide this change, or show it again.
    Switch(BlockId),
    /// Show this change alone.
    Only(BlockId),
    /// Show every change.
    All,
    /// Show the whole File around the changes, or only the lines near them.
    WholeFile,
}

/// Draws the pane, and gives what was pressed in it.
pub(super) fn show(panes: &mut Panes, ui: &mut Ui) -> Vec<Pressed> {
    let Panes {
        state, fonts, diff, ..
    } = panes;
    let (room, pane) = ui.allocate_exact_size(ui.available_size(), Sense::click());
    let walk = &state.walkthrough;
    let name = format!("Diff of Step {} of {}", walk.marker(), walk.steps().len());
    pane.widget_info(|| WidgetInfo::labeled(Role::Group, true, &name));
    if pane.clicked() {
        pane.request_focus();
    }
    let mut stops = vec![pane.id];

    let inside = UiBuilder::new().max_rect(room);
    let mut ui = ui.new_child(inside.accessibility_parent(pane.id));
    ui.shrink_clip_rect(room);
    draw::set_up(&mut ui);
    ui.painter().rect_filled(room, 0, look::PANE);
    let mut pressed = Vec::new();
    let end = bar::show(
        &mut ui,
        room,
        diff,
        &mut fonts.code,
        &mut stops,
        &mut pressed,
    );
    let below = room.with_min_y(end.min(room.max.y));
    let mut marked = Vec::new();
    if let Read::Done { .. } = diff.diff {
        marked = lines(
            diff,
            &mut fonts.code,
            &mut ui,
            below,
            pane.id,
            &mut stops,
            &mut pressed,
        );
    } else {
        let inside = UiBuilder::new().max_rect(below.shrink(20.0));
        let mut place = ui.new_child(inside);
        place.spacing_mut().item_spacing.y = 12.0;
        let text = match &diff.diff {
            Read::Failed(reason) => words::unreadable(reason),
            _ => words::READING.to_owned(),
        };
        let job = fonts.text.drawn(&place, &text, look::TEXT);
        let width = place.available_width();
        let line = write(&mut place, fit(job, width, usize::MAX), &told(&text));
        place.ctx().accesskit_node_builder(line.id, |node| {
            node.set_live(Live::Polite);
        });
        if let Read::Failed(_) = diff.diff {
            let name = "Try again";
            let button = draw::button(&mut place, name, name, Look::Other);
            stops.push(button.id);
            pressed.extend(button.clicked().then_some(Pressed::Again));
        }
    }
    if is_focus_lost(&ui, &diff.stops, &stops) {
        pane.request_focus();
    }
    diff.stops = stops;
    focus_ring_at(&ui, &pane, room.shrink(2.0));
    // Over the lines around what has the focus, which would leave little of it.
    let painter = ui.painter_at(below);
    for place in marked {
        let bar = place.with_max_x(place.min.x + BAR);
        painter.rect_filled(bar, 0, look::DONE);
    }
    pressed
}

/// Lays out what is in view, and nothing else, and gives the places of the rows that stand for the
/// Block selected on the map. But every checkbox is there for Tab and for a screen reader, whether
/// or not it is in view.
fn lines(
    pane: &mut DiffPane,
    letters: &mut Letters,
    ui: &mut Ui,
    room: Rect,
    pane_id: Id,
    stops: &mut Vec<Id>,
    pressed: &mut Vec<Pressed>,
) -> Vec<Rect> {
    let mut ui = ui.new_child(UiBuilder::new().max_rect(room));
    let pixels_per_point = ui.pixels_per_point();
    let is_fitted = pane.rows.as_ref().is_some_and(|fitted| {
        fitted.pixels_per_point == pixels_per_point
            && fitted.columns.widths.other == room.width() - 2.0 * SIDE
    });
    let is_as_high = pane
        .rows
        .as_ref()
        .is_some_and(|its| its.height == room.height());
    let is_moved = !is_fitted || !is_as_high;
    if is_moved {
        pane.keep_place();
    }
    let mut marked = Vec::new();
    let Read::Done { diff, is_by_change } = &pane.diff else {
        return marked;
    };
    let fitted = pane.rows.take().filter(|_| is_fitted);
    let mut fitted = fitted.unwrap_or_else(|| {
        let columns = Columns::new(&ui, letters, diff, pane.choice.is_there(), room.width());
        let mut measure = |c| letters.width(&ui, c);
        let shown = rows::Shown {
            hidden: pane.choice.hidden(),
            is_by_change: *is_by_change,
        };
        Fitted {
            columns,
            pixels_per_point,
            height: room.height(),
            rows: Rows::new(diff, shown, columns.widths, LETTERS, &mut measure),
        }
    });
    fitted.height = room.height();
    let rows = &fitted.rows;
    let all = rows.len() as f32 * ROW;
    pane.scroll.fit(all, room.height());
    let target = pane.target.take_if(|_| !pane.is_reading);
    let row = target.and_then(|target| match target {
        Target::Change(id) => rows.first_of(diff, &id),
        Target::Block(id) => rows.of_block(diff, &id),
    });
    if let Some(row) = row {
        pane.kept = Kept::at(rows, diff, row as f32 * ROW);
    }
    if is_moved || row.is_some() {
        let kept = pane.kept.as_ref();
        let top = kept.map_or(pane.scroll.at(), |kept| kept.top(rows, diff));
        pane.scroll.go_to(top);
        if let Some(kept) = &mut pane.kept {
            kept.offset = pane.scroll.at();
        }
    }
    let before = pane.scroll.at();
    for key in pane.keys.drain(..) {
        pane.scroll.press(key);
    }
    let selected = pane.selected.as_ref();
    let kind = pane.choice.kind();
    let choice = pane.choice.is_there().then_some(&pane.choice);
    let mut in_focus = None;
    let mut is_switched = false;
    let area = pane.scroll.area(&mut ui, "diff pane");
    let output = area.show_viewport(&mut ui, |ui, view| {
        ui.set_width(room.width());
        ui.set_height(all);
        // A place in millions of rows is too large a number to draw at. So rows are placed from
        // the edge of the pane.
        let first = (view.min.y / ROW).floor();
        let above = view.min.y - first * ROW;
        let top_of = |row: usize| room.min.y + (row as f32 - first) * ROW - above;
        let in_view = first as usize..(view.max.y / ROW).ceil() as usize;
        let mut told_of = None;
        for row in rows.get(diff, in_view) {
            let at = pos2(room.min.x, top_of(row.number));
            let place = Rect::from_min_size(at, vec2(room.width(), ROW));
            let shown = Shown {
                diff,
                rows,
                row: &row,
                columns: fitted.columns,
                kind,
                is_selected: selected.is_some_and(|id| rows::is_of(diff, row.item, id)),
            };
            shown.draw(ui, letters, place);
            marked.extend(shown.is_selected.then_some(place));
            if told_of.replace(row.first) != Some(row.first) {
                shown.tell(ui, place);
            }
        }
        // The File of the last checkbox, and its path for the tree.
        let mut path = (None, String::new());
        for (i, (item, its)) in rows.changes().enumerate() {
            let Some(choice) = choice else {
                break;
            };
            let Item::Change { file, change } = item else {
                continue;
            };
            let at = Some(file);
            let Some(file) = diff.files.get(file) else {
                continue;
            };
            let Some(id) = file.changes.get(change).map(|change| &change.id) else {
                continue;
            };
            let place = room
                .with_min_y(top_of(its.start))
                .with_max_y(top_of(its.end));
            let is_shown = !choice.hidden().contains(id);
            let checkbox = ui.interact(place, pane_id.with(i), Sense::click());
            checkbox.widget_info(|| {
                let mut told = told_change(file, change);
                if selected.is_some_and(|id| rows::is_of(diff, item, id)) {
                    told.push_str(words::SELECTED);
                }
                WidgetInfo::selected(Role::CheckBox, true, is_shown, told)
            });
            // Two Files can have changes of the same name.
            ui.ctx().accesskit_node_builder(checkbox.id, |node| {
                if path.0 != at {
                    path = (at, told_path(file));
                }
                node.set_description(path.1.as_str());
            });
            stops.push(checkbox.id);
            if checkbox.clicked() {
                checkbox.request_focus();
            }
            let is_pressed = draw::is_pressed(ui, &checkbox);
            if is_pressed {
                pressed.push(Pressed::Switch(id.clone()));
                is_switched = true;
            }
            // One can keep the focus and be scrolled away.
            if is_pressed || checkbox.gained_focus() {
                in_focus = Some([its.start, its.end].map(|row| row as f32 * ROW));
            }
            if place.intersects(room) {
                let middle = place.left_top() + vec2(SIDE + SET_IN + BOX / 2.0, ROW / 2.0);
                draw::tick_box(ui, middle, is_shown);
                focus_ring_at(ui, &checkbox, place.shrink(2.0));
            }
        }
    });
    pane.scroll.drawn(&output);
    // It is remembered until you scroll or press a checkbox, which stays where it is then (D-108).
    let offset = pane.scroll.at();
    if offset != before {
        // You scrolled while the lines to go to are still being read.
        pane.target = None;
    }
    let kept = pane.kept.take().filter(|kept| kept.offset == offset);
    pane.kept = kept.filter(|_| !is_switched);
    if let Some([top, end]) = in_focus {
        pane.scroll.show(top, end);
        ui.ctx().request_repaint();
    }
    pane.rows = Some(fitted);
    marked
}

/// A row that is in view.
struct Shown<'a> {
    diff: &'a StepDiff,
    rows: &'a Rows,
    row: &'a Row,
    columns: Columns,
    /// That of every File of the Step.
    kind: Kind,
    /// Whether it stands for the Block that is selected on the map.
    is_selected: bool,
}

impl Shown<'_> {
    fn draw(&self, ui: &Ui, letters: &mut Letters, place: Rect) {
        let painter = ui.painter();
        let row = self.row;
        let line = rows::line(self.diff, row.item);
        let (behind, color) = match (row.item, line.map(|line| &line.mark)) {
            (_, Some(LineMark::Added { .. })) => (look::ADDED, look::ADDED_TEXT),
            (_, Some(LineMark::Removed { .. })) => (look::REMOVED, look::REMOVED_TEXT),
            (Item::Path(_), _) => (look::TILE, look::TEXT),
            (Item::Happened(_) | Item::InPart { .. } | Item::Change { .. }, _) => {
                (look::TILE, look::SECONDARY_TEXT)
            }
            (Item::Line { .. }, _) => (look::PANE, look::TEXT),
            _ => (look::PANE, look::SECONDARY_TEXT),
        };
        painter.rect_filled(place, 0, behind);
        if row.item == Item::Gap {
            let line = Stroke::new(1.0, look::SECONDARY_TEXT);
            painter.hline(place.x_range().shrink(SIDE), place.center().y, line);
        }
        let write = |x, align, text: &str, font: FontId, color: Color32| {
            painter.text(place.left_center() + vec2(x, 0.0), align, text, font, color);
        };
        let mut left = SIDE;
        if let Some(line) = line {
            left = self.columns.text;
            if row.number == row.first {
                let number = rows::number(line).map(|number| number.to_string());
                let font = look::code(NUMBER);
                let number = number.unwrap_or_default();
                let end = self.columns.number;
                write(
                    end,
                    Align2::RIGHT_CENTER,
                    &number,
                    font,
                    look::SECONDARY_TEXT,
                );
                let font = look::code(SIZE);
                write(
                    self.columns.sign,
                    Align2::LEFT_CENTER,
                    sign(&line.mark),
                    font,
                    color,
                );
            }
        }
        let text = self.rows.text(self.diff, row.item);
        // Where a name ends in the text. What happened to it is no part of it.
        let mut name_ends = 0;
        let mut picture = None;
        if let Item::Path(file) | Item::Happened(file) | Item::InPart { file, .. } = row.item {
            left = self.columns.path;
            let file = self.diff.files.get(file);
            let file = file.filter(|_| matches!(row.item, Item::Path(_)));
            picture = file.map(|file| (SIDE, Picture::of_file(self.kind, &file.status)));
        }
        if let Item::Change { file, change } = row.item
            && let Some(file) = self.diff.files.get(file)
        {
            let its = file.changes.get(change).and_then(words::picture);
            picture = its.map(|its| (self.columns.picture, its));
            left = if picture.is_some() {
                self.columns.name
            } else {
                self.columns.picture
            };
            name_ends = words::change(&file.changes, change).0.len();
            if row.number == row.first {
                let lines = lines_of(file, change);
                let end = place.width() - SIDE;
                write(end, Align2::RIGHT_CENTER, &lines, look::code(SIZE), color);
            }
        }
        if let Some((x, picture)) = picture.filter(|_| row.number == row.first) {
            let above = (ROW - pictures::SIZE) / 2.0;
            draw::picture(ui, picture, place.min + vec2(x, above));
        }
        let middle = name_ends.clamp(row.bytes.start, row.bytes.end);
        for (bytes, color) in [
            (row.bytes.start..middle, look::TEXT),
            (middle..row.bytes.end, color),
        ] {
            let text = text.get(bytes).unwrap_or_default();
            for (x, piece) in letters.row(ui, text, color) {
                let galley = painter.layout_job(piece);
                let y = (ROW - galley.size().y) / 2.0;
                painter.galley(place.min + vec2(left + x, y), galley, color);
            }
            left += letters.length(ui, text);
        }
    }

    /// Puts the whole item into the accessibility tree.
    fn tell(&self, ui: &Ui, place: Rect) {
        if let Item::Change { file, change } = self.row.item {
            // It has a checkbox otherwise, which tells it.
            if !self.columns.has_boxes
                && let Some(file) = self.diff.files.get(file)
            {
                self.tell_this(ui, place, &told_change(file, change));
            }
            return;
        }
        if let Item::Path(file) = self.row.item
            && let Some(file) = self.diff.files.get(file)
        {
            self.tell_this(ui, place, &told_path(file));
            return;
        }
        let text = self.rows.text(self.diff, self.row.item);
        if text.is_empty() && rows::line(self.diff, self.row.item).is_none() {
            return;
        }
        let line = rows::line(self.diff, self.row.item);
        let sign = line.map_or("", |line| sign(&line.mark));
        self.tell_this(ui, place, &format!("{sign}{}", told_start(&text)));
    }

    fn tell_this(&self, ui: &Ui, place: Rect, told: &str) {
        let id = ui.scope_id().with(self.row.first);
        let response = ui.interact(place, id, Sense::hover());
        let more = if self.is_selected {
            words::SELECTED
        } else {
            ""
        };
        response.widget_info(|| WidgetInfo::labeled(Role::Label, true, format!("{told}{more}")));
    }
}

/// A File in one line, such as `file src/lib.rs`.
fn told_path(file: &FileDiff) -> String {
    format!("file {}", told_start(file.path.as_str()))
}

/// A change in one line, such as `function claims_for_routed, its code changed, +3 −8`.
fn told_change(file: &FileDiff, change: usize) -> String {
    let lines = lines_of(file, change);
    match words::change(&file.changes, change) {
        ("", words) => format!("{words}, {lines}"),
        (name, words) => {
            let words = happened::after_a_name(words);
            format!("function {}, {words}, {lines}", told_start(name))
        }
    }
}

/// How many lines a change has.
fn lines_of(file: &FileDiff, change: usize) -> String {
    let change = file.changes.get(change);
    change.map_or(String::new(), |change| {
        words::lines(change.added(), change.removed())
    })
}

/// What a line starts with, as text.
fn sign(mark: &LineMark) -> &'static str {
    match mark {
        LineMark::Added { .. } => "+",
        LineMark::Removed { .. } => "-",
        LineMark::Context { .. } => " ",
    }
}
