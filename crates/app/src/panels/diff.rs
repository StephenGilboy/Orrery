//! The diff pane: the changed lines of the current Step, File by File.

use std::ops::Range;

use egui::accesskit::{Live, Role};
use egui::{
    Align2, Color32, FontId, Id, Key, Rect, Sense, Stroke, Ui, UiBuilder, WidgetInfo, pos2, vec2,
};
use service::api::queries::{FileDiff, StepDiff};
use service::api::{ChangeInFile, LineMark};
use service::map::{BlockId, Kind};

use super::choice::Part;
use super::draw::{ARROW, BESIDE_PICTURE, Look, fit, focus_ring_at, write};
use super::held;
use super::letters::{Letters, told, told_start};
use super::notes::{Buttons, Lit, To};
use super::place::Kept;
use super::rows::{self, Item, LETTERS, Row, Rows, Widths};
use super::scroll::ROW;
use super::{
    DiffPane, Fonts, Panes, Read, Target, bar, choice, draw, is_focus_lost, narration_of, notes,
    words,
};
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
/// Where the picture of a File stands, beside its arrow.
const PAGE: f32 = SIDE + ARROW + SIDE;
/// With less room than this the button for the map of a Function is short.
const SHORT: f32 = 400.0;
/// How wide the bar is at the left of what the diff was last led to.
const BAR: f32 = 3.0;

/// The rows of a diff for one size of the pane.
pub(super) struct Fitted {
    columns: Columns,
    pixels_per_point: f32,
    /// How high the pane was.
    height: f32,
    pub(super) rows: Rows,
    /// Whether the notes are among them that belong there.
    pub(super) has_its_notes: bool,
    /// Those of the note that you are at, with their File, if it is among the rows.
    lit: Option<Lit>,
}

/// Where a line has its parts, from the left edge of the pane.
#[derive(Clone, Copy, PartialEq)]
struct Columns {
    /// Where the number ends.
    number: f32,
    sign: f32,
    text: f32,
    /// Where a path starts, beside its picture. The picture of a change stands under it, and the
    /// words of one without a picture.
    path: f32,
    /// Where the name of a change starts.
    name: f32,
    /// How wide the button is that opens the map of a Function, and what is free after it.
    button: f32,
    after_button: f32,
    /// Whether that is short.
    is_short: bool,
    widths: Widths,
}

impl Columns {
    fn new(ui: &Ui, letters: &mut Letters, diff: &StepDiff, width: f32) -> Self {
        let digit = ui.fonts_mut(|fonts| fonts.glyph_width(&look::code(NUMBER), '0'));
        let number = SIDE + rows::digits(diff) as f32 * digit;
        let sign = number + SIDE;
        let text = sign + letters.width(ui, '+').unwrap_or_default() + SIDE / 2.0;
        let path = PAGE + BESIDE_PICTURE;
        let name = path + BESIDE_PICTURE;
        let files = diff.files.iter();
        let all = files.flat_map(|file| {
            let changes = (0..file.changes.len()).map(move |at| lines_of(file, at));
            changes.chain(lines_of_all(file))
        });
        let longest = all.max_by_key(|lines| lines.chars().count());
        let lines = letters.length(ui, &longest.unwrap_or_default());
        let is_short = width < SHORT;
        let button = draw::map_button_width(ui, is_short);
        let change = width - name - lines - 3.0 * SIDE;
        Self {
            number,
            sign,
            text,
            path,
            name,
            button,
            after_button: 2.0 * SIDE,
            is_short,
            widths: Widths {
                name: change - button - SIDE,
                line: width - text - SIDE / 2.0,
                change,
                words: width - name - SIDE,
                path: width - path - lines - 3.0 * SIDE,
                under_path: width - path - SIDE,
                other: width - 2.0 * SIDE,
            },
        }
    }

    /// Where the button of a Function is, before its lines, which are so wide.
    fn button_at(&self, row: Rect, lines: f32) -> Rect {
        let end = row.max.x - lines - self.after_button;
        let size = vec2(self.button, ROW - 2.0);
        Rect::from_min_size(pos2(end - self.button, row.min.y + 1.0), size)
    }
}

/// What was pressed in the pane.
pub(super) enum Pressed {
    /// Try to read the diff again.
    Again,
    /// Fold this, or open it again.
    Switch(Part),
    /// Open this change alone.
    Only(BlockId),
    /// Fold every change.
    FoldAll,
    /// Open every change and every File.
    UnfoldAll,
    /// Show the whole File around the changes, or only the lines near them.
    WholeFile,
    /// Put the notes away, or bring them back.
    Notes,
    /// Go to a note.
    Go(To),
    /// Open the map of this Function.
    Map(BlockId),
}

/// Draws the pane, and gives what was pressed in it.
pub(super) fn show(panes: &mut Panes, ui: &mut Ui) -> Vec<Pressed> {
    let has_notes = !notes::of(narration_of(&panes.state)).is_empty();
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
        has_notes,
        &mut fonts.code,
        &mut stops,
        &mut pressed,
    );
    let below = room.with_min_y(end.min(room.max.y));
    let mut marked = Vec::new();
    if let Read::Done { .. } = diff.diff {
        marked = lines(
            diff,
            fonts,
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
            let name = words::TRY_AGAIN;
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
/// thing that the diff was last led to. But every arrow is there for Tab and for a screen reader,
/// whether or not it is in view.
fn lines(
    pane: &mut DiffPane,
    fonts: &mut Fonts,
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
    let has_its_notes = pane.rows.as_ref().is_some_and(|its| its.has_its_notes);
    let is_moved = !is_fitted || !is_as_high || !has_its_notes;
    if is_moved {
        pane.keep_place();
    }
    let mut marked = Vec::new();
    let Read::Done { diff, wanted } = &pane.diff else {
        return marked;
    };
    let fitted = pane.rows.take().filter(|_| is_fitted);
    let shown = rows::Shown {
        folded: pane.choice.folded(),
        folded_files: pane.choice.folded_files(),
        is_by_change: wanted.lines.is_by_change(),
        origins: Some(&pane.origins),
    };
    let mut fitted = fitted.unwrap_or_else(|| {
        let letters = &mut fonts.code;
        let columns = Columns::new(&ui, letters, diff, room.width());
        let mut measure = |c| letters.width(&ui, c);
        Fitted {
            columns,
            pixels_per_point,
            height: room.height(),
            rows: Rows::new(diff, shown, columns.widths, LETTERS, &mut measure),
            has_its_notes: false,
            lit: None,
        }
    });
    if !fitted.has_its_notes {
        let rows = &mut fitted.rows;
        fitted.lit = pane.notes.put(&ui, fonts, diff, shown, rows, room.width());
        fitted.has_its_notes = true;
    }
    fitted.height = room.height();
    let rows = &fitted.rows;
    let all = rows.len() as f32 * ROW;
    pane.scroll.fit(all, room.height());
    let is_awaited = pane.is_awaited();
    let is_reading = pane.is_reading;
    let target = pane.target.take_if(|target| match target {
        // It is opened first, and that can ask for other lines.
        Target::Note { to, .. } => !is_awaited && pane.notes.is_there(*to) != Some(false),
        Target::Change(_) | Target::Block(_) => !is_awaited,
        // Notes that came since then are on their way (D-202).
        Target::Start => !is_reading,
    });
    let focused = ui.memory(|memory| memory.focused());
    let mut focus_due = None;
    let row = target.and_then(|target| match target {
        Target::Change(id) => rows.first_of(diff, &id),
        Target::Block(id) => rows.of_block(diff, &id),
        Target::Note { to, focus } => {
            // Unless you have put it somewhere else since then.
            let is_there = focused.is_none() || focused == focus;
            focus_due = is_there.then_some(to.note);
            rows.of_note(to.note)
        }
        Target::Start => rows.of_note(0),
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
    let led_to = pane.led_to.as_ref();
    let kind = pane.choice.kind();
    let choice = &pane.choice;
    let notes = &pane.notes;
    let lit = &fitted.lit;
    let held = &mut pane.held;
    let mut pressed_notes = Vec::new();
    let columns = fitted.columns;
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
        let mut notes_in_view = Vec::new();
        let mut told_of = None;
        // The File whose only change was clicked. Its one arrow gets the focus.
        let mut clicked = None;
        for row in rows.get(diff, in_view) {
            if let Item::Note {
                note,
                is_shown,
                is_cut,
            } = row.item
            {
                // Its first row can be above the pane.
                if told_of.replace(row.first) != Some(row.first) {
                    let its = rows.item_at(row.first).and_then(|at| rows.rows_of(at));
                    let its = its.unwrap_or_default();
                    let place = room
                        .with_min_y(top_of(its.start))
                        .with_max_y(top_of(its.end));
                    let how = (note, is_shown, is_cut);
                    let its_buttons = notes.draw(ui, fonts, how, place, pane_id);
                    notes_in_view.extend(its_buttons.map(|buttons| (its, buttons)));
                }
                continue;
            }
            let at = pos2(room.min.x, top_of(row.number));
            let place = Rect::from_min_size(at, vec2(room.width(), ROW));
            let shown = Shown {
                diff,
                rows,
                row: &row,
                columns: fitted.columns,
                kind,
                is_marked: led_to.is_some_and(|id| rows.is_of(diff, row.item, id)),
                lit: lit.as_ref().filter(|lit| lit.has(diff, row.item)),
            };
            shown.draw(ui, &mut fonts.code, place);
            marked.extend(shown.is_marked.then_some(place));
            if told_of.replace(row.first) != Some(row.first) {
                shown.tell(ui, place);
            }
            // Its words are part of its File, which has the arrow.
            if let Some((at, file)) = shown.of_whole_file() {
                let id = pane_id.with(("all of the file", row.number));
                let words = ui.interact(place, id, Sense::CLICK);
                if words.clicked() {
                    clicked = Some(at);
                    pressed.push(Pressed::Switch(Part::File(file)));
                    is_switched = true;
                }
            }
        }
        // The File of the last arrow of a change, and its path for the tree.
        let mut path = (None, String::new());
        // The buttons of the notes stand among the arrows for Tab, from the top down.
        let mut notes_in_view = notes_in_view.into_iter().peekable();
        let mut show_buttons = |ui: &mut Ui,
                                stops: &mut Vec<Id>,
                                in_focus: &mut Option<[f32; 2]>,
                                its: Range<usize>,
                                buttons: Buttons| {
            let is_due = focus_due == Some(buttons.note);
            for (button, to) in buttons.show(ui, is_due) {
                stops.push(button.id);
                if button.gained_focus() && !is_due {
                    *in_focus = Some([its.start, its.end].map(|row| row as f32 * ROW));
                }
                pressed_notes.extend(held::pressed(ui, held, &button, to).flatten());
            }
        };
        for (item, its) in rows.arrows() {
            while let Some((rows, buttons)) =
                notes_in_view.next_if(|(rows, _)| rows.start < its.start)
            {
                show_buttons(ui, stops, &mut in_focus, rows, buttons);
            }
            let (at, change) = match item {
                Item::Path(file) => (file, None),
                Item::Change { file, change } => (file, Some(change)),
                _ => continue,
            };
            let Some(file) = diff.files.get(at) else {
                continue;
            };
            let part = match change {
                None => Part::File(BlockId::file(&file.path)),
                Some(change) => match file.changes.get(change) {
                    Some(change) => Part::Change(change.id.clone()),
                    None => continue,
                },
            };
            let is_open = match &part {
                Part::File(id) => !choice.folded_files().contains(id),
                Part::Change(id) => !choice.folded().contains(id),
            };
            let place = room
                .with_min_y(top_of(its.start))
                .with_max_y(top_of(its.end));
            // It keeps the focus when others go.
            let arrow = ui.interact(place, pane_id.with((at, change)), Sense::click());
            arrow.widget_info(|| {
                let mut told = match change {
                    Some(change) => told_change(rows, file, change),
                    None => told_file(file),
                };
                if led_to.is_some_and(|id| rows.is_of(diff, item, id)) {
                    told.push_str(words::LED_TO);
                }
                WidgetInfo::labeled(Role::Button, true, told)
            });
            ui.ctx().accesskit_node_builder(arrow.id, |node| {
                node.set_expanded(is_open);
                // Two Files can have changes of the same name.
                if change.is_some() {
                    if path.0 != Some(at) {
                        path = (Some(at), told_path(file));
                    }
                    node.set_description(path.1.as_str());
                }
            });
            stops.push(arrow.id);
            if arrow.clicked() || clicked == Some(at) {
                arrow.request_focus();
            }
            let is_pressed = draw::is_pressed(ui, &arrow);
            // One can keep the focus and be scrolled away.
            if is_pressed || arrow.gained_focus() {
                in_focus = Some([its.start, its.end].map(|row| row as f32 * ROW));
            }
            if place.intersects(room) {
                let middle = if change.is_some() {
                    PAGE + pictures::SIZE / 2.0
                } else {
                    SIDE + ARROW / 2.0
                };
                draw::arrow(ui, place.left_top() + vec2(middle, ROW / 2.0), is_open);
                focus_ring_at(ui, &arrow, place.shrink(2.0));
            }
            let function = change.map(|change| words::change(&file.changes, change).0);
            if let Some(name) = function.filter(|name| !name.is_empty()) {
                let lines = change.map(|change| lines_of(file, change));
                let lines = fonts.code.length(ui, &lines.unwrap_or_default());
                let button = columns.button_at(place, lines);
                let id = arrow.id.with("map");
                let button = ui.interact(button, id, Sense::click());
                let button = draw::map_button(ui, button, name, columns.is_short);
                stops.push(button.id);
                // A click leaves the diff at the same lines, whatever is in view of the change.
                if button.gained_focus() && !button.clicked() {
                    in_focus = Some([its.start, its.end].map(|row| row as f32 * ROW));
                }
                let is_typed = draw::is_typed(ui, Key::M);
                let is_wanted = is_typed && (arrow.has_focus() || button.has_focus());
                if draw::is_pressed(ui, &button) || is_wanted {
                    pressed.push(Pressed::Map(part.id().clone()));
                }
            }
            if is_pressed {
                pressed.push(Pressed::Switch(part));
                is_switched = true;
            }
        }
        for (rows, buttons) in notes_in_view {
            show_buttons(ui, stops, &mut in_focus, rows, buttons);
        }
    });
    let let_go = held::let_go(&ui, &mut pane.held).flatten();
    pressed.extend(pressed_notes.into_iter().chain(let_go).map(Pressed::Go));
    pane.scroll.drawn(&output);
    // It is remembered until you scroll or press an arrow, which stays where it is then (D-108).
    let offset = pane.scroll.at();
    if offset != before {
        // You scrolled while the lines to go to are still being read.
        pane.target = None;
    }
    let kept = pane.kept.take().filter(|kept| kept.offset == offset);
    pane.kept = kept.filter(|_| !is_switched);
    if let Some([top, end]) = in_focus {
        pane.scroll.show(top, end);
        // You have gone on from where it would open.
        pane.target
            .take_if(|target| matches!(target, Target::Start));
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
    /// Whether it stands for what the diff was last led to.
    is_marked: bool,
    /// If it is a line of the note that you are at.
    lit: Option<&'a Lit>,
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
        // Its sign keeps the colour that says whether it is new or gone.
        let sign_color = color;
        let (behind, color) = if self.lit.is_some() {
            (look::LIT, look::TEXT)
        } else {
            (behind, color)
        };
        painter.rect_filled(place, 0, behind);
        if self.lit.is_some() {
            let bar = place.with_max_x(place.min.x + BAR);
            painter.rect_filled(bar, 0, look::TEXT);
        }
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
                    sign_color,
                );
            }
        }
        let is_first = row.number == row.first;
        let write_lines = |lines: &str| {
            let end = place.width() - SIDE;
            let font = look::code(SIZE);
            write(end, Align2::RIGHT_CENTER, lines, font, look::SECONDARY_TEXT);
        };
        let text = self.rows.text(self.diff, row.item);
        // Where a name ends in the text. What happened to it is no part of it.
        let mut name_ends = 0;
        let mut picture = None;
        if let Item::Path(file) | Item::Happened(file) | Item::InPart { file, .. } = row.item {
            left = self.columns.path;
            let file = self.diff.files.get(file);
            let file = file.filter(|_| matches!(row.item, Item::Path(_)));
            picture = file.map(|file| (PAGE, Picture::of_file(self.kind, &file.status)));
            if let Some(lines) = file.filter(|_| is_first).and_then(lines_of_all) {
                write_lines(&lines);
            }
        }
        if let Item::Change { file, change } = row.item
            && let Some(file) = self.diff.files.get(file)
        {
            let its = file.changes.get(change).and_then(words::picture);
            picture = its.map(|its| (self.columns.path, its));
            left = if picture.is_some() {
                self.columns.name
            } else {
                self.columns.path
            };
            name_ends = words::change(&file.changes, change).0.len();
            if is_first {
                write_lines(&lines_of(file, change));
            }
        }
        if let Some((x, picture)) = picture.filter(|_| is_first) {
            let above = (ROW - pictures::SIZE) / 2.0;
            draw::picture(ui, picture, place.min + vec2(x, above));
        }
        let in_row = |at: usize| at.clamp(row.bytes.start, row.bytes.end);
        let middle = in_row(name_ends);
        let part = self.lit.and_then(|lit| lit.part.clone());
        let part = part.map_or(middle..middle, |part| in_row(part.start)..in_row(part.end));
        for (bytes, color) in [
            (row.bytes.start..middle, look::TEXT),
            (middle..part.start, color),
            (part.clone(), look::PANE),
            (part.end..row.bytes.end, color),
        ] {
            let text = text.get(bytes.clone()).unwrap_or_default();
            if bytes == part && !part.is_empty() {
                let width = letters.length(ui, text);
                let its = Rect::from_min_size(place.min + vec2(left, 1.0), vec2(width, ROW - 2.0));
                painter.rect_filled(its, 0, look::TEXT);
            }
            for (x, piece) in letters.row(ui, text, color) {
                let galley = painter.layout_job(piece);
                let y = (ROW - galley.size().y) / 2.0;
                painter.galley(place.min + vec2(left + x, y), galley, color);
            }
            left += letters.length(ui, text);
        }
    }

    /// The File of these words, and where it is among those of the Step, if they are `All of this
    /// file`. They have no arrow of their own.
    fn of_whole_file(&self) -> Option<(usize, BlockId)> {
        let Item::Change { file: at, .. } = self.row.item else {
            return None;
        };
        let file = self.diff.files.get(at)?;
        let is_one = choice::is_one(file.changes.iter().map(|change| &change.part));
        is_one.then(|| (at, BlockId::file(&file.path)))
    }

    /// Puts the whole item into the accessibility tree.
    fn tell(&self, ui: &Ui, place: Rect) {
        if let Item::Change { file, change } = self.row.item {
            if self.of_whole_file().is_some()
                && let Some(file) = self.diff.files.get(file)
            {
                self.tell_this(ui, place, &told_change(self.rows, file, change));
            }
            // Any other has an arrow, which tells it.
            return;
        }
        if let Item::Path(file) = self.row.item {
            if let Some(file) = self.diff.files.get(file)
                && file.changes.is_empty()
            {
                self.tell_this(ui, place, &told_path(file));
            }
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
        let more = if self.is_marked { words::LED_TO } else { "" };
        response.widget_info(|| WidgetInfo::labeled(Role::Label, true, format!("{told}{more}")));
    }
}

/// A File in one line, such as `file src/lib.rs`.
fn told_path(file: &FileDiff) -> String {
    format!("file {}", told_start(file.path.as_str()))
}

/// A change in one line, such as `function claims_for_routed, its code changed, +3 −8`.
fn told_change(rows: &Rows, file: &FileDiff, change: usize) -> String {
    let lines = lines_of(file, change);
    let (name, words) = rows.change(file, change);
    match (name, told_start(&words)) {
        ("", words) => format!("{words}, {lines}"),
        (name, words) => {
            let words = happened::after_a_name(&words);
            format!("function {}, {words}, {lines}", told_start(name))
        }
    }
}

/// The same for what is before the path of a File: its number of lines too, if they are counted.
fn told_file(file: &FileDiff) -> String {
    let path = told_path(file);
    lines_of_all(file).map_or(path.clone(), |lines| format!("{path}, {lines}"))
}

/// How many lines all changes of a File have. None if they aren't counted, as in a binary one.
fn lines_of_all(file: &FileDiff) -> Option<String> {
    let changes = file.changes.iter();
    let added = changes.clone().map(ChangeInFile::added).sum();
    let removed = changes.map(ChangeInFile::removed).sum();
    (!file.changes.is_empty()).then(|| words::lines(added, removed))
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
