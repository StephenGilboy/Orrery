//! How a row looks, and what a reader hears of it.

use std::borrow::Cow;
use std::cell::OnceCell;
use std::collections::BTreeMap;

use egui::accesskit::{Action, Role};
use egui::text::LayoutJob;
use egui::{Id, Rangef, Rect, Response, Sense, Stroke, StrokeKind, Ui, WidgetInfo, pos2, vec2};
use service::steps::StepNumber;
use service::touched::Touched;

use super::rows::{self, Key, Row, Rows, Thing};
use super::words;
use crate::look;
use crate::look::pictures;
use crate::panels::draw::{self, Look, fit, plain};
use crate::panels::letters::{Letters, cut};
use crate::panels::words::{go_to, lines};

/// How high a row is.
pub(super) const HIGH: f32 = 22.0;
/// How high the line with the keys is, below the list.
const KEYS: f32 = 24.0;

/// What is free at both sides.
const SIDE: f32 = 12.0;
/// How much further in a row stands than the one that it is in.
const IN: f32 = 16.0;
/// Where the middle of the dot is from where the row begins, and where what follows it does.
const DOT: f32 = 18.0;
const AFTER_DOT: f32 = 28.0;
/// Between two things in a row, and between our words and the old path after them.
const GAP: f32 = 8.0;
const BEFORE_PATH: f32 = 4.0;
/// With less room than this an old path or the name in the manifest isn't there at all.
const LEAST_OF_OTHER: f32 = 40.0;
/// Before the name has less room than this, the word goes.
const LEAST_OF_NAME: f32 = 100.0;
/// How large the letters of our words are.
const WORDS: f32 = 12.5;
/// With less room than this the buttons in a row are short.
const SHORT: f32 = 480.0;
/// How much egui can move the letters of a line apart, over the width of each by itself.
const SPARE: f32 = 4.0;

/// What each font can draw.
pub(super) struct Fonts {
    package: Letters,
    name: Letters,
    words: Letters,
}

impl Fonts {
    pub(super) fn new() -> Self {
        Self {
            package: Letters::new(look::semibold(14.0)),
            name: Letters::new(look::code(12.0)),
            words: Letters::new(look::text(WORDS)),
        }
    }
}

/// What tells a row from the others.
#[derive(Clone, Copy)]
pub(super) struct Marks {
    pub(super) is_selected: bool,
    /// Whether the diff was last led to what it stands for.
    pub(super) is_led_to: bool,
}

/// How the rows fit in a pane of one width.
pub(super) struct Fitted {
    width: f32,
    pixels_per_point: f32,
    /// The rows with the Packages that weren't touched, by the place of their folder.
    of_others: BTreeMap<usize, OfOthers>,
    /// Where each row starts, and where the last ends.
    tops: Vec<f32>,
    /// What stands in each row that was in view.
    said: Vec<Option<Said>>,
    /// What a reader heard of each other row, if there is one.
    told: Vec<OnceCell<String>>,
}

/// What the Packages of a folder that weren't touched take, whatever is open.
struct OfOthers {
    lines: usize,
    told: OnceCell<String>,
}

/// What stands in a row.
struct Said {
    /// Whether the button had the place of the lines.
    has_button: bool,
    /// Whether some of a name isn't there.
    is_cut: bool,
    /// Each with how far right it starts, and on which line of the row.
    pieces: Vec<(f32, usize, LayoutJob)>,
}

impl Fitted {
    /// Fits them. Of the fit before, if it was for this width, it takes what can't be another one:
    /// that would take the longest to find out again.
    pub(super) fn new(
        ui: &Ui,
        fonts: &mut Fonts,
        (touched, rows): (&Touched, &Rows),
        width: f32,
        before: Option<Self>,
    ) -> Self {
        let mut of_others = before.map(|its| its.of_others).unwrap_or_default();
        let mut end = 0.0;
        let mut tops = vec![end];
        for row in &rows.all {
            let lines = match row {
                Row::Others { depth, folder } => {
                    let known = of_others.entry(*folder).or_insert_with(|| OfOthers {
                        lines: others(ui, fonts, touched, (*depth, *folder), width).len(),
                        told: OnceCell::new(),
                    });
                    known.lines
                }
                _ => 1,
            };
            end += HIGH * lines as f32;
            tops.push(end);
        }
        Self {
            width,
            pixels_per_point: ui.pixels_per_point(),
            of_others,
            tops,
            said: rows.all.iter().map(|_| None).collect(),
            told: vec![OnceCell::new(); rows.all.len()],
        }
    }

    pub(super) fn fits(&self, ui: &Ui, width: f32) -> bool {
        self.width == width && self.pixels_per_point == ui.pixels_per_point()
    }

    /// How high all of it is.
    pub(super) fn height(&self) -> f32 {
        self.tops.last().copied().unwrap_or_default()
    }

    /// From where to where a row goes.
    pub(super) fn of(&self, row: usize) -> Rangef {
        let at = |place| self.tops.get(place).copied().unwrap_or_default();
        Rangef::new(at(row), at(row + 1))
    }

    /// Whether some of a name isn't there, in a row that is in view.
    pub(super) fn is_cut(&self, row: usize) -> bool {
        matches!(self.said.get(row), Some(Some(said)) if said.is_cut)
    }

    /// What a reader hears of a row. That is made when it is first asked for.
    pub(super) fn told(&self, touched: &Touched, (at, row): (usize, &Row)) -> &str {
        let told = match row {
            Row::Others { folder, .. } => self.of_others.get(folder).map(|its| &its.told),
            _ => self.told.get(at),
        };
        told.map_or("", |told| told.get_or_init(|| row.told(touched)))
    }

    /// Draws a row in its place.
    pub(super) fn draw(
        &mut self,
        ui: &Ui,
        (fonts, touched): (&mut Fonts, &Touched),
        (at, row): (usize, &Row),
        place: Rect,
        marks: Marks,
    ) {
        let mut has_button = false;
        if row.is_of_the_step() {
            ui.painter().rect_filled(place, 0, look::CURRENT_STEP);
        }
        if let Row::Thing(thing) = row {
            has_button = marks.is_selected && thing.elsewhere.is_some();
            draw_before(ui, thing, place);
        }
        if let Some(said) = self.said.get_mut(at) {
            if said.as_ref().is_none_or(|it| it.has_button != has_button) {
                *said = Some(say(ui, (fonts, touched), row, place.width(), has_button));
            }
            for (left, line, job) in said.iter().flat_map(|said| &said.pieces) {
                let galley = ui.painter().layout_job(job.clone());
                let middle = place.min.y + (*line as f32 + 0.5) * HIGH;
                let at = pos2(place.min.x + left, middle - galley.size().y / 2.0);
                ui.painter().galley(at, galley, look::TEXT);
            }
        }
        if marks.is_selected {
            let line = Stroke::new(1.0, look::TEXT);
            let kind = StrokeKind::Inside;
            ui.painter().rect_stroke(place, 0, line, kind);
        }
        if marks.is_led_to {
            // Beside the line around the list when that has the focus.
            let bar = place.min.x + 3.0..=place.min.x + 6.0;
            let bar = Rect::from_x_y_ranges(bar, place.y_range());
            ui.painter().rect_filled(bar, 0, look::DONE);
        }
    }
}

/// What stands before the name.
fn draw_before(ui: &Ui, thing: &Thing, place: Rect) {
    let start = place.min.x + begins(thing.depth);
    let middle = place.center().y;
    if let Some(is_open) = thing.is_open {
        draw::arrow(ui, pos2(start + draw::ARROW / 2.0, middle), is_open);
    }
    if thing.is_touched {
        let at = pos2(start + DOT, middle);
        ui.painter().circle_filled(at, 3.5, look::CHANGED_EDGE);
    }
    if let Some(picture) = thing.picture {
        let at = pos2(start + AFTER_DOT, middle - pictures::SIZE / 2.0);
        draw::picture(ui, picture, at);
    }
}

/// Where a row that stands so far in begins.
fn begins(depth: usize) -> f32 {
    SIDE + depth as f32 * IN
}

/// Up to where a click is one on the arrow.
pub(super) fn end_of_arrow(row: Rect, depth: usize) -> f32 {
    row.min.x + begins(depth) + draw::ARROW + 4.0
}

/// Whether some of the path of a folder isn't there in a pane so wide.
pub(super) fn is_heading_cut(ui: &Ui, fonts: &mut Fonts, path: &str, width: f32) -> bool {
    let room = (width - 2.0 * SIDE).max(0.0);
    loses_its_start(ui, &mut fonts.name, path, room)
}

fn loses_its_start(ui: &Ui, letters: &mut Letters, name: &str, room: f32) -> bool {
    let its = letters.end(ui, name, look::SECONDARY_TEXT, room);
    its.text != letters.drawn(ui, name, look::SECONDARY_TEXT).text
}

fn say(
    ui: &Ui,
    (fonts, touched): (&mut Fonts, &Touched),
    row: &Row,
    width: f32,
    has_button: bool,
) -> Said {
    let one = |left, job| Said {
        has_button,
        is_cut: false,
        pieces: vec![(left, 0, job)],
    };
    match row {
        Row::Thing(thing) => say_thing(ui, fonts, thing, width, has_button),
        Row::Heading(path) => {
            let room = (width - 2.0 * SIDE).max(0.0);
            let job = fonts.name.end(ui, path, look::SECONDARY_TEXT, room);
            Said {
                is_cut: is_heading_cut(ui, fonts, path, width),
                ..one(SIDE, job)
            }
        }
        Row::More { depth, words, .. } => {
            let left = begins(*depth) + AFTER_DOT;
            let job = plain(words, look::text(WORDS), look::SECONDARY_TEXT);
            one(left, fit(job, (width - left - SIDE).max(0.0), 1))
        }
        Row::Others { depth, folder } => {
            let left = begins(*depth) + AFTER_DOT;
            let lines = others(ui, fonts, touched, (*depth, *folder), width);
            let room = room_of_others(*depth, width);
            // Only one with a line to itself can be cut.
            let is_cut = lines.iter().any(|line| match &line[..] {
                [name] if name.is_name => {
                    let room = room - fonts.words.length(ui, name.after);
                    loses_its_start(ui, &mut fonts.name, &name.text, room)
                }
                _ => false,
            });
            let lines = lines.into_iter().enumerate();
            let lines = lines.map(|(at, pieces)| (left, at, line(ui, fonts, &pieces, room)));
            Said {
                has_button,
                is_cut,
                pieces: lines.collect(),
            }
        }
    }
}

/// Fits a row between its pictures and its right side. The lines are whole, and what else has to
/// give way does as D-188 has it.
fn say_thing(ui: &Ui, fonts: &mut Fonts, thing: &Thing, width: f32, has_button: bool) -> Said {
    let wide = |job: &LayoutJob| ui.painter().layout_job(job.clone()).size().x;
    let ours = |text: &str| plain(text, look::text(WORDS), look::SECONDARY_TEXT);
    let picture = thing.picture.map_or(0.0, |_| draw::BESIDE_PICTURE);
    let mut at = begins(thing.depth) + AFTER_DOT + picture;
    let letters = letters_of(fonts, &thing.key);
    // Wider than the pane is wide enough to know that it has to be cut.
    let mut name = letters.end(ui, &thing.name, look::TEXT, width);

    let mut happened = thing.happened.as_ref().map(|it| ours(it.words.trim_end()));
    let of_word = |job: &Option<LayoutJob>| job.as_ref().map_or(0.0, |job| GAP + wide(job));

    let mut is_cut = false;
    let mut pieces = Vec::new();
    let mut end = width - SIDE;
    if let Key::Function(_) = thing.key {
        end -= draw::map_button_width(ui, is_short(width)) + GAP;
    }
    if let Some(step) = thing.elsewhere.filter(|_| has_button) {
        end -= draw::small_width(ui, &to_step(step, width)) + GAP;
    } else if let Some(its) = thing.lines {
        let its = lines(its.added, its.removed);
        let count = |text: &str| plain(text, look::code(12.0), look::SECONDARY_TEXT);
        let mut job = count(&its);
        if let Some(files) = &thing.files {
            let both = count(&format!("{files}, {its}"));
            let room = end - wide(&both) - GAP - at - of_word(&happened);
            if room >= wide(&name).min(LEAST_OF_NAME) {
                job = both;
            } else {
                is_cut = true;
            }
        }
        end -= wide(&job);
        pieces.push((end, 0, job));
        end -= GAP;
    }
    let room = (end - at).max(0.0);

    let from = thing.happened.as_ref().and_then(|it| it.from.as_deref());

    // Without room for the number of Files there is none for the name in the manifest.
    let other = from.or(thing.manifest.as_deref()).filter(|_| !is_cut);
    let mut other = other.map(|other| {
        let color = look::SECONDARY_TEXT;
        let whole = fonts.words.end(ui, other, color, width);
        let left = room - wide(&name) - of_word(&happened) - GAP;
        if wide(&whole) <= left {
            (whole, false)
        } else {
            (fonts.words.end(ui, other, color, left.max(0.0)), true)
        }
    });
    is_cut |= matches!(other, Some((_, true)));
    if let Some((job, true)) = &other
        && wide(job) < LEAST_OF_OTHER
    {
        other = None;
        let short = thing.happened.as_ref().filter(|it| it.from.is_some());
        happened = short.map(|it| ours(it.short)).or(happened);
    }
    if wide(&name) + of_word(&happened) > room {
        is_cut = true;
        if room - of_word(&happened) < wide(&name).min(LEAST_OF_NAME) {
            happened = None;
        }
        let left = room - of_word(&happened);
        name = letters_of(fonts, &thing.key).end(ui, &thing.name, look::TEXT, left);
    }

    let mut put = |job: LayoutJob, gap| {
        let its = wide(&job);
        pieces.push((at, 0, job));
        at += its + gap;
    };
    put(name, GAP);
    let other = other.map(|(job, _)| job);
    // The other name of a Package stands beside its name, and an old path after our words.
    let rest = if from.is_some() {
        [(happened, BEFORE_PATH), (other, GAP)]
    } else {
        [(other, GAP), (happened, GAP)]
    };
    for (job, gap) in rest {
        if let Some(job) = job {
            put(job, gap);
        }
    }
    Said {
        has_button,
        is_cut,
        pieces,
    }
}

/// All that a row stands for, at the pointer. What the fonts can't draw is there as its number, as
/// it is in the row (D-95). It stands on egui's dark ground, as a name at the pointer on the map does.
pub(super) fn whole(ui: &mut Ui, fonts: &mut Fonts, lines: &[String]) {
    let mut job = LayoutJob::default();
    let format = fonts.words.format(look::ON_MAP);
    for (at, line) in lines.iter().enumerate() {
        if at > 0 {
            job.append("\n", 0.0, format.clone());
        }
        let start = cut(line);
        fonts
            .words
            .add(ui, &mut job, start.unwrap_or(line), 0.0, &format);
        if start.is_some() {
            job.append("…", 0.0, format.clone());
        }
    }
    ui.label(job);
}

fn letters_of<'a>(fonts: &'a mut Fonts, key: &Key) -> &'a mut Letters {
    match key {
        Key::Package(_) => &mut fonts.package,
        Key::Step(..) => &mut fonts.words,
        Key::File(_) | Key::Function(_) => &mut fonts.name,
    }
}

/// A name in the line of what wasn't touched, or some of our words in it.
struct Piece<'a> {
    text: Cow<'a, str>,
    is_name: bool,
    /// A comma, or nothing.
    after: &'static str,
}

fn room_of_others(depth: usize, width: f32) -> f32 {
    (width - begins(depth) - AFTER_DOT - SIDE).max(0.0)
}

/// What stands on each line of the row with the Packages that weren't touched. No name is broken.
fn others<'a>(
    ui: &Ui,
    fonts: &mut Fonts,
    touched: &'a Touched,
    (depth, folder): (usize, usize),
    width: f32,
) -> Vec<Vec<Piece<'a>>> {
    let (names, more) = rows::others(touched, folder);
    let ours = |text: Cow<'a, str>| Piece {
        text,
        is_name: false,
        after: "",
    };
    let mut names = names.peekable();
    let its = std::iter::from_fn(|| {
        let name = names.next()?;
        Some(Piece {
            text: words::without_comma(name),
            is_name: true,
            after: if names.peek().is_some() { "," } else { "" },
        })
    });
    let all = [ours(words::OTHERS.trim_end().into())].into_iter();
    let all = all.chain(its).chain(more.map(|more| ours(more.into())));

    let room = room_of_others(depth, width) - SPARE;
    let mut lines: Vec<Vec<_>> = vec![];
    let mut end = 0.0;
    for piece in all {
        let its = estimate(ui, fonts, &piece, room);
        match lines.last_mut() {
            Some(line) if end + its <= room => line.push(piece),
            _ => {
                lines.push(vec![piece]);
                end = 0.0;
            }
        }
        end += its;
    }
    lines
}

/// How wide a piece is with the blank before it, from the width of each letter. What is wider than
/// the room isn't measured to its end.
fn estimate(ui: &Ui, fonts: &mut Fonts, piece: &Piece<'_>, room: f32) -> f32 {
    let beside = fonts.words.length(ui, " ") + fonts.words.length(ui, piece.after);
    let letters = if piece.is_name {
        &mut fonts.name
    } else {
        &mut fonts.words
    };
    beside + letters.length_within(ui, &piece.text, room)
}

fn line(ui: &Ui, fonts: &mut Fonts, pieces: &[Piece<'_>], room: f32) -> LayoutJob {
    let color = look::SECONDARY_TEXT;
    let blank = fonts.words.length(ui, " ");
    let words = fonts.words.format(color);
    let mut job = LayoutJob::default();
    for piece in pieces {
        let free = if job.is_empty() { 0.0 } else { blank };
        if !piece.is_name {
            job.append(&piece.text, free, words.clone());
            continue;
        }
        let after = fonts.words.length(ui, piece.after);
        // One that is wider than the pane has a line to itself.
        if pieces.len() == 1 {
            job = fonts.name.end(ui, &piece.text, color, room - after);
        } else {
            let format = fonts.name.format(color);
            fonts.name.add(ui, &mut job, &piece.text, free, &format);
        }
        job.append(piece.after, 0.0, words.clone());
    }
    job
}

fn is_short(width: f32) -> bool {
    width < SHORT
}

fn to_step(step: StepNumber, width: f32) -> String {
    if is_short(width) {
        format!("Step {step}")
    } else {
        go_to(step)
    }
}

/// The button that opens the map of a Function, at the right side of its row, and whether it was
/// pressed. The keys get only to that of the selected row.
pub(super) fn to_map(ui: &Ui, id: Id, row: Rect, (name, is_selected): (&str, bool)) -> (Id, bool) {
    let is_short = is_short(row.width());
    let wide = draw::map_button_width(ui, is_short);
    let place = button_at(row, 0.0, wide);
    let sense = if is_selected {
        Sense::click()
    } else {
        Sense::CLICK
    };
    let response = draw::map_button(ui, ui.interact(place, id, sense), name, is_short);
    (id, draw::is_pressed(ui, &response))
}

/// The button to the Step of the selected row, left of that. Gives its id and whether it was
/// pressed.
pub(super) fn button(ui: &Ui, id: Id, row: Rect, (step, key): (StepNumber, &Key)) -> (Id, bool) {
    let shown = to_step(step, row.width());
    let after = match key {
        Key::Function(_) => draw::map_button_width(ui, is_short(row.width())) + GAP,
        _ => 0.0,
    };
    let place = button_at(row, after, draw::small_width(ui, &shown));
    let told = go_to(step);
    let response = ui.interact(place, id, Sense::click());
    draw::small_button_at(ui, &response, (&shown, &told), Look::Other);
    (id, draw::is_pressed(ui, &response))
}

/// Where a button so wide is in a row, with so much right of it.
fn button_at(row: Rect, after: f32, wide: f32) -> Rect {
    let at = pos2(row.max.x - SIDE - after - wide, row.min.y + 1.0);
    Rect::from_min_size(at, vec2(wide, HIGH - 2.0))
}

/// The room of the rows, and that of the keys below them.
pub(super) fn above_keys(room: Rect) -> (Rect, Rect) {
    let edge = (room.max.y - KEYS).max(room.min.y);
    (room.with_max_y(edge), room.with_min_y(edge))
}

/// Writes the keys.
pub(super) fn keys(ui: &Ui, id: Id, room: Rect) {
    let line = |words| plain(words, look::text(12.0), look::SECONDARY_TEXT);
    let wide = (room.width() - 2.0 * SIDE).max(0.0);
    let mut galley = ui.painter().layout_job(line(words::KEYS));
    if galley.size().x > wide {
        let short = fit(line(words::SHORT_KEYS), wide, 1);
        galley = ui.painter().layout_job(short);
    }
    let at = pos2(room.min.x + SIDE, room.center().y - galley.size().y / 2.0);
    ui.painter().galley(at, galley, look::TEXT);
    let line = ui.interact(room, id, Sense::hover());
    line.widget_info(|| WidgetInfo::labeled(Role::Label, true, words::KEYS));
}

/// Tells a reader of a row that can't be selected.
pub(super) fn tell_text<'a>(ui: &Ui, id: Id, place: Rect, told: impl Fn() -> &'a str) -> Response {
    let line = ui.interact(place, id, Sense::hover());
    line.widget_info(|| WidgetInfo::labeled(Role::Label, true, told()));
    line
}

/// How many rows a row stands in, with itself. A Package stands in none, however far in the heading
/// of its folder puts it: a reader would else have it in the Package above it.
fn level(thing: &Thing) -> usize {
    let in_a_package = match thing.key {
        Key::Package(_) => 0,
        Key::Step(..) | Key::File(_) => 1,
        Key::Function(_) => 2,
    };
    // What another Step has stands in the row of that.
    1 + in_a_package + usize::from(thing.elsewhere.is_some())
}

/// Tells a reader of a row that can.
pub(super) fn tell<'a>(
    ui: &Ui,
    (list, row): (&Response, &Response),
    (thing, is_selected): (&Thing, bool),
    told: impl Fn() -> &'a str,
) {
    row.widget_info(|| WidgetInfo::labeled(Role::TreeItem, true, told()));
    ui.ctx().accesskit_node_builder(row.id, |node| {
        node.set_level(level(thing));
        node.set_selected(is_selected);
        if let Some(is_open) = thing.is_open {
            node.set_expanded(is_open);
            node.add_action(if is_open {
                Action::Collapse
            } else {
                Action::Expand
            });
        }
    });
    if is_selected {
        ui.ctx().accesskit_node_builder(list.id, |node| {
            node.set_active_descendant(row.id.accesskit_id());
        });
    }
}
