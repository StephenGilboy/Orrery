//! The names on the map: what they say, and which of them find room where (D-138, D-147).

use std::collections::BTreeMap;
use std::ops::Range;

use egui::text::{LayoutJob, TextFormat};
use egui::{Align, Color32, Pos2, Rect, Stroke, Ui, Vec2, pos2, vec2};
use service::api::inside::CanEnd;
use service::api::queries::Side;
use service::world::{Area, BlockId, File, Group, World};

use super::camera::{Point, rounded};
use super::parts::{CallTo, Part, Spot};
use super::scene::{Answer, Empty, Hit, Piece, Scene, corners_of};
use super::things::{Holds, Map, On, Stands};
use super::words::{self, Also};
use super::{looks, outline};
use crate::look;
use crate::look::marks;
use crate::look::words::can_end;
use crate::panels::letters::Letters;

/// How high letters are, and how low where a name finds room only then.
const SIZES: [f32; 4] = [13.0, 12.0, 11.0, 10.0];
/// The name of a thing narrower than this isn't drawn. What changed has it from the second on.
const NAMED_FROM: f64 = 40.0;
const CHANGED_NAMED_FROM: f64 = 16.0;
/// And of a part of a Function, of which there are fewer beside each other than of anything else.
const PART_NAMED_FROM: f64 = 26.0;
/// How wide a row may be, as a part of the thing's width, and at least. A File has one row.
const ROW: f64 = 1.25;
const LEAST_ROW: f64 = 72.0;
const ROW_OF_FILE: f64 = 1.13;
/// The row of a changed File is at least this wide, if its whole name has room there.
const ROW_OF_CHANGED: f64 = 120.0;
const ROWS: usize = 3;
/// And for a part of a Function: a little less than its cell is wide (D-174).
const ROW_OF_PART: f64 = 1.42;
const ROWS_OF_PART: usize = 4;
/// How high the letters on a sheet are, as a part of their row.
const HIGH: f32 = 0.6;
/// The most rows of what a band is for.
const ROWS_OF_ANSWER: usize = 3;
/// And between it and what else is said, if that stands behind it.
const BEFORE_MORE: f32 = 12.0;
/// How that is laid out, from the first choice to the last.
const SAID: [Said; 6] = [
    Said::Below(ROWS_OF_ANSWER, false, 1),
    Said::Behind,
    Said::Below(ROWS_OF_ANSWER, true, ROWS_OF_ANSWER),
    Said::Below(1, true, ROWS_OF_ANSWER),
    Said::Alone(ROWS_OF_ANSWER, false),
    Said::Alone(1, true),
];
/// Between a thing and its name.
const BELOW: f32 = 3.0;
/// From the front right corner of an area to its name, and what stays free on both sides together.
const IN_AREA: Vec2 = Vec2::new(6.0, 3.0);
const BESIDE_AREA: f64 = 14.0;
/// The most rows of the selected thing's name, what stays free of the pane's width, and how much
/// larger the ground is than the name on each side.
const ROWS_OF_SELECTED: usize = 6;
const BESIDE_SELECTED: f32 = 24.0;
const GROUND: Vec2 = Vec2::new(6.0, 4.0);
/// How wide a row on an empty floor may be, as a part of what is in the pane of that floor. The floor
/// slants, so a long line can have room in narrower rows only.
const ROWS_ON_EMPTY: [f32; 3] = [0.9, 0.75, 0.6];
/// How much of a name is looked at.
pub(super) const LETTERS: usize = 1_000;

/// What a name belongs to.
#[derive(Debug, Clone, Copy)]
pub(super) enum Of<'a> {
    Thing(Stands<'a>),
    Part(NamedPart<'a>),
    Area(&'a Area),
}

/// A part of a Function, as the shown Commit has it.
#[derive(Debug, Clone, Copy)]
pub(super) struct NamedPart<'a> {
    /// What it stands on the floor of.
    pub(super) on: &'a On,
    /// Its number on that floor.
    pub(super) number: usize,
    pub(super) part: &'a Part,
    pub(super) side: Side,
}

impl NamedPart<'_> {
    pub(super) fn spot(self) -> Spot {
        Spot::Part(self.on.clone(), self.number)
    }

    /// What is looked at of its whole name.
    pub(super) fn whole(self) -> String {
        self.part.whole(self.side, LETTERS)
    }
}

impl Of<'_> {
    /// None for an area, whose name counts as the floor around it.
    fn spot(self) -> Option<Spot> {
        match self {
            Of::Thing(stands) => Some(Spot::Thing(stands.thing().id.clone())),
            Of::Part(part) => Some(part.spot()),
            Of::Area(_) => None,
        }
    }
}

/// The top of a sheet, on which its name stands if there is no room below it. The sheets of what
/// goes in stand close behind each other.
#[derive(Debug, Clone, Copy)]
pub(super) struct Top {
    pub(super) corners: [Point; 4],
    /// What the name is written in there.
    pub(super) colour: Color32,
}

/// Something that can have its name on the map.
#[derive(Debug, Clone, Copy)]
pub(super) struct Named<'a> {
    pub(super) of: Of<'a>,
    /// The middle of the thing's front edge, or the front right corner of an area.
    pub(super) at: Point,
    /// How wide it is on screen.
    pub(super) width: f64,
    /// How much of the name is there.
    pub(super) there: f64,
    pub(super) top: Option<Top>,
    /// Whether it is of a step that has nothing to do with the value that is followed. It then has
    /// the room that the others leave.
    pub(super) is_faint: bool,
}

impl Named<'_> {
    /// Whether the Pull request changed it, or something in it.
    fn is_changed(&self) -> bool {
        match self.of {
            Of::Thing(stands) => !stands.thing().steps.is_empty(),
            Of::Part(part) => part.part.is_marked(),
            Of::Area(_) => false,
        }
    }
}

/// Writes the names of one World.
pub(super) struct Names {
    letters: Letters,
    /// What each File is called.
    files: BTreeMap<BlockId, String>,
}

/// A character of a name as it is drawn.
struct Sign {
    text: String,
    /// At the largest size.
    width: f32,
    is_number: bool,
    /// Whether a row can end behind it without cutting a word.
    ends_a_word: bool,
}

/// The start of a name.
struct Signs {
    all: Vec<Sign>,
    /// How wide `…` is.
    end: f32,
    /// Whether the name is longer than what is here.
    goes_on: bool,
}

impl Signs {
    /// Lets rows end behind what opens a bracket and before a capital too, and not within `::`. In
    /// code there is often nothing else in a row that is as short as those of a part.
    fn end_words_as_code_does(&mut self) {
        let is = |sign: &Sign, of: fn(char) -> bool| sign.text.chars().all(of);
        let ends = self.all.windows(2).map(|pair| match pair {
            [one, next] if one.text == ":" => next.text != ":",
            [one, next] => {
                one.ends_a_word
                    || is(one, |c| "(<[{,&|=".contains(c))
                    || is(one, char::is_lowercase) && is(next, char::is_uppercase)
            }
            _ => false,
        });
        let ends: Vec<_> = ends.collect();
        for (sign, ends) in self.all.iter_mut().zip(ends) {
            sign.ends_a_word = ends;
        }
    }
}

/// A name that is laid out: its rows, and how high its letters are.
struct Laid {
    rows: Vec<(LayoutJob, f32)>,
    row: f32,
    /// Whether no row ends within a word.
    is_at_words: bool,
}

impl Laid {
    /// Puts below it where a call leads and that the call can end there, on one row or, if that is
    /// too wide, on two. None if there is nothing to say, or if a row of these is too wide.
    fn says(
        &mut self,
        ui: &Ui,
        (call, end): (Option<CallTo>, Option<CanEnd>),
        size: f32,
        width: f32,
        there: f64,
    ) -> Option<()> {
        let call = call.map(|call| (words::call_to(call), looks::BOUND_TO));
        let end = end.map(|end| (can_end(end), looks::CAN_END));
        // Not in the letters of code, so that no name can pass for it.
        let font = look::text(size);
        let row = |parts: &[(&str, Color32)]| {
            let mut job = LayoutJob::default();
            for (words, colour) in parts {
                let colour = colour.gamma_multiply(there as f32);
                job.append(words, 0.0, TextFormat::simple(font.clone(), colour));
            }
            let wide = ui.fonts_mut(|fonts| fonts.layout_job(job.clone())).size().x;
            (wide <= width).then_some((job, wide))
        };
        let rows = match (call, end) {
            (None, None) => return None,
            (Some(one), None) | (None, Some(one)) => vec![row(&[one])?],
            (Some(call), Some(end)) => match row(&[call, (", ", call.1), end]) {
                Some(both) => vec![both],
                None => vec![row(&[call])?, row(&[end])?],
            },
        };
        self.rows.extend(rows);
        self.row = self.row.max(ui.fonts_mut(|fonts| fonts.row_height(&font)));
        Some(())
    }

    fn size(&self) -> Vec2 {
        let width = self
            .rows
            .iter()
            .map(|(_, width)| *width)
            .fold(0.0, f32::max);
        vec2(width, self.row * self.rows.len() as f32)
    }
}

impl Names {
    pub(super) fn new(world: &World) -> Self {
        Self {
            letters: Letters::new(look::code(SIZES[0])),
            files: world.groups.iter().flat_map(called).collect(),
        }
    }

    /// The names that find room, given from the back to the front, and what is said on the empty
    /// floors. They keep off the solids. What each name belongs to is put on the scene's `hits`,
    /// but for that of an area. Of the hovered thing the name looks for room before the others.
    pub(super) fn write(
        &mut self,
        ui: &Ui,
        pane: Rect,
        scene: &mut Scene<'_>,
        hovered: Option<&Spot>,
    ) -> Vec<Piece> {
        let Scene {
            map,
            named,
            selected,
            solids,
            empty,
            answers,
            hits,
            ..
        } = scene;
        let mut room = Room::new(pane, solids);
        let map = *map;
        let on_top = selected.as_ref();
        let mut on_top = on_top.and_then(|selected| self.selected(ui, pane, map, selected, false));
        room.taken.extend(on_top.iter().map(|(ground, _)| *ground));
        let lines = empty.iter().filter_map(|it| on_empty(ui, it, &mut room));
        let mut pieces: Vec<_> = lines.collect();
        for answer in answers {
            pieces.extend(self.answer(ui, answer, &mut room));
        }
        named.sort_by_key(|it| match it.of {
            _ if hovered.is_some() && it.of.spot().as_ref() == hovered => 0,
            _ if it.is_faint => 4,
            _ if it.is_changed() => 1,
            Of::Thing(_) | Of::Part(_) => 2,
            Of::Area(_) => 3,
        });
        let mut on_parts = vec![];
        for it in named.iter() {
            let name = match it.of {
                Of::Part(part) => match self.of_part(ui, it, part, &mut room) {
                    Some(Written::Below(name)) => {
                        // What it says below its name comes once every name has its place.
                        on_parts.push((it, part, name));
                        continue;
                    }
                    Some(Written::OnTop(name)) => name,
                    None => vec![],
                },
                Of::Thing(_) | Of::Area(_) => self.one(ui, map, it, &mut room),
            };
            if !name.is_empty() {
                hits.extend(room.taken.last().and_then(|place| hit(it, *place)));
            }
            pieces.extend(name);
        }
        for (it, part, name) in on_parts {
            let InRoom { laid, place, .. } = self.with_words(ui, it, part, name, &mut room);
            hits.extend(hit(it, place));
            pieces.extend(texts(laid, place));
        }
        if let (Some(it), Some((ground, name))) = (selected.as_ref(), &mut on_top)
            && let Some(more) = self.selected_with_words(ui, map, it, &room)
        {
            (*ground, *name) = more;
        }
        if let Some((ground, name)) = on_top {
            hits.extend(selected.as_ref().and_then(|it| hit(it, ground)));
            pieces.push(Piece::Ground(ground));
            pieces.extend(name);
        }
        pieces
    }

    /// The name of one thing where it has room, as large as it can be there.
    fn one(&mut self, ui: &Ui, map: Map<'_>, it: &Named<'_>, room: &mut Room<'_>) -> Vec<Piece> {
        let is_wide = it.width >= NAMED_FROM;
        if !is_wide && !(it.is_changed() && it.width >= CHANGED_NAMED_FROM) {
            return vec![];
        }
        let (width, rows) = match it.of {
            Of::Area(_) => (it.width - BESIDE_AREA, 1),
            Of::Thing(Stands::File(_)) => (it.width * ROW_OF_FILE, 1),
            Of::Thing(_) | Of::Part(_) => ((it.width * ROW).max(LEAST_ROW), ROWS),
        };
        let wide = match it.of {
            Of::Thing(Stands::File(_)) if it.is_changed() => width.max(ROW_OF_CHANGED),
            _ => width,
        };
        let signs = self.signs(ui, &self.text(map, it.of));
        let colour = look::ON_MAP.gamma_multiply(it.there as f32);
        let at = pos2(it.at[0] as f32, it.at[1] as f32);
        let whole = SIZES.map(|size| (size, wide, rows, false));
        let cut = is_wide.then_some((SIZES[SIZES.len() - 1], width, 1, true));
        for (size, width, rows, is_cut) in whole.into_iter().chain(cut) {
            let Some(laid) = laid(ui, &signs, size, width as f32, rows, is_cut, colour) else {
                continue;
            };
            let place = match it.of {
                Of::Area(_) => {
                    let end = at - IN_AREA;
                    Rect::from_min_max(end - laid.size(), end)
                }
                Of::Thing(_) | Of::Part(_) => under(at + vec2(0.0, BELOW), laid.size()),
            };
            if room.is_free(place) {
                room.taken.push(place);
                return texts(laid, place);
            }
        }
        vec![]
    }

    /// The name of a part, and in a row below it what its value is bound to or its Type. No word of
    /// the name is broken if it finds room without that at any size, and then the row below isn't
    /// cut if there is a size for that too. The name stands alone if both find no room.
    fn of_part(
        &mut self,
        ui: &Ui,
        it: &Named<'_>,
        part: NamedPart<'_>,
        room: &mut Room<'_>,
    ) -> Option<Written> {
        if it.width < CHANGED_NAMED_FROM || it.width < PART_NAMED_FROM && !it.is_changed() {
            return None;
        }
        let at = pos2(it.at[0] as f32, it.at[1] as f32 + BELOW);
        let least = vec2(1.0, height(ui, SIZES[SIZES.len() - 1]));
        if !room.is_free(under(at, least)) {
            // No name is smaller, and there can be hundreds without room.
            let name = self.on_top(ui, it, part, room);
            return (!name.is_empty()).then_some(Written::OnTop(name));
        }
        let width = (it.width * ROW_OF_PART) as f32;
        let mut name = self.signs(ui, &part.part.name(part.side));
        name.end_words_as_code_does();
        let with = part.part.with(part.side);
        let with = with.map(|with| self.signs(ui, &with));
        let [colour, paler] =
            [look::ON_MAP, looks::BOUND_TO].map(|colour| colour.gamma_multiply(it.there as f32));

        let named = |size| laid(ui, &name, size, width, ROWS_OF_PART, false, colour);
        let both = |size, is_cut| {
            let below = laid(ui, with.as_ref()?, size, width, 1, is_cut, paler)?;
            let mut both = named(size)?;
            both.rows.extend(below.rows);
            Some(both)
        };
        // Whether the row below is there and may be cut, and whether the name ends its rows at words.
        let tries = [
            (Some(false), true),
            (Some(true), true),
            (Some(false), false),
            (Some(true), false),
            (None, true),
            (None, false),
        ];
        let tries = tries.into_iter();
        let tries = tries.flat_map(|it| SIZES.map(|size| (it, size)));
        let whole = tries.filter_map(|((below, at_words), size)| {
            let laid = match below {
                Some(is_cut) => both(size, is_cut),
                None => named(size),
            };
            laid.filter(|laid| laid.is_at_words == at_words)
        });
        let cut = || laid(ui, &name, SIZES[SIZES.len() - 1], width, 1, true, colour);
        let whole = whole.map(|laid| (laid, false));
        let is_wide = it.width >= PART_NAMED_FROM;
        let cut = is_wide.then(cut).flatten().map(|laid| (laid, true));
        for (laid, is_cut) in whole.chain(cut) {
            let place = under(at, laid.size());
            if room.is_free(place) {
                room.taken.push(place);
                return Some(Written::Below(InRoom {
                    laid,
                    place,
                    is_cut,
                    taken: room.taken.len() - 1,
                }));
            }
        }
        None
    }

    /// The name of a part with where its call leads and whether the call can end there below it, if
    /// that finds room beside all other names, and else as it stands. The name is as whole as it was.
    /// First the letters get smaller, then what the value is bound to is cut and left out, then where
    /// the call leads (D-203).
    fn with_words(
        &mut self,
        ui: &Ui,
        it: &Named<'_>,
        part: NamedPart<'_>,
        name: InRoom,
        room: &mut Room<'_>,
    ) -> InRoom {
        let NamedPart { part, side, .. } = part;
        let (call, end) = (part.calls(side), part.ends(side));
        if name.is_cut || call.is_none() && end.is_none() {
            return name;
        }
        // It may be larger, so its own place is free for it.
        if let Some(own) = room.taken.get_mut(name.taken) {
            *own = Rect::NOTHING;
        }
        let at = pos2(it.at[0] as f32, it.at[1] as f32 + BELOW);
        let width = (it.width * ROW_OF_PART) as f32;
        let mut signs = self.signs(ui, &part.name(side));
        signs.end_words_as_code_does();
        let with = part.with(side).map(|with| self.signs(ui, &with));
        let [colour, paler] =
            [look::ON_MAP, looks::BOUND_TO].map(|colour| colour.gamma_multiply(it.there as f32));

        let said = [(call, end), (None, end)].into_iter();
        let said = said.take(if call.is_some() && end.is_some() {
            2
        } else {
            1
        });
        let below = [Some(false), Some(true), None].into_iter();
        let below = below.filter(|below| below.is_none() || with.is_some());
        let tries = said.flat_map(|said| {
            let sizes = move |below| SIZES.map(|size| (said, below, size));
            below.clone().flat_map(sizes)
        });
        for (said, below, size) in tries {
            let least = 2 + usize::from(below.is_some());
            let least = vec2(1.0, least as f32 * height(ui, size));
            if !room.is_free(under(at, least)) {
                continue;
            }
            let laid = || {
                let mut all = laid(ui, &signs, size, width, ROWS_OF_PART, false, colour)?;
                if name.laid.is_at_words && !all.is_at_words {
                    return None;
                }
                if let Some(is_cut) = below {
                    let row = laid(ui, with.as_ref()?, size, width, 1, is_cut, paler)?;
                    all.rows.extend(row.rows);
                }
                all.says(ui, said, size, width.max(LEAST_ROW as f32), it.there)?;
                Some(all)
            };
            let Some(laid) = laid() else {
                continue;
            };
            let place = under(at, laid.size());
            if room.is_free(place) {
                if let Some(own) = room.taken.get_mut(name.taken) {
                    *own = place;
                }
                return InRoom {
                    laid,
                    place,
                    ..name
                };
            }
        }
        if let Some(own) = room.taken.get_mut(name.taken) {
            *own = name.place;
        }
        name
    }

    /// The name of a sheet on its top, as large as it can be there on one row, and cut if it is too
    /// long for the smallest letters.
    fn on_top(
        &mut self,
        ui: &Ui,
        it: &Named<'_>,
        part: NamedPart<'_>,
        room: &Room<'_>,
    ) -> Vec<Piece> {
        let Some(Top { corners, colour }) = it.top else {
            return vec![];
        };
        let name = self.signs(ui, &part.part.name(part.side));
        let colour = colour.gamma_multiply(it.there as f32);
        let points = corners.map(rounded);
        let middle = Rect::from_points(&points).center();
        let [back, right, front, left] = points;
        let deep = (front.y - back.y).max(1.0);
        // What a row of this height has between the slanting sides.
        let width = |row: f32| (right.x - back.x) - (back.x - left.x).abs() * HIGH * row / deep;
        let least = SIZES[SIZES.len() - 1];
        let whole = SIZES.map(|size| (size, false));
        for (size, is_cut) in whole.into_iter().chain([(least, true)]) {
            let row = height(ui, size);
            let laid = laid(ui, &name, size, width(row), 1, is_cut, colour);
            let Some(laid) = laid.filter(|_| row <= deep) else {
                continue;
            };
            let place = Rect::from_center_size(middle, laid.size());
            // No other name comes here, since none is laid over a solid.
            if room.has_none(place) {
                return texts(laid, place);
            }
        }
        vec![]
    }

    /// The whole name of the selected thing or part, as near its place as the pane lets it, and the
    /// ground that it stands on.
    fn selected(
        &mut self,
        ui: &Ui,
        pane: Rect,
        map: Map<'_>,
        it: &Named<'_>,
        with_words: bool,
    ) -> Option<(Rect, Vec<Piece>)> {
        let text = match it.of {
            Of::Thing(stands) => whole(map, stands),
            Of::Part(part) => part.whole(),
            of @ Of::Area(_) => self.text(map, of),
        };
        let signs = self.signs(ui, &text);
        let size = SIZES[0];
        let row = height(ui, size);
        let rows = ((pane.height() - 2.0 * GROUND.y) / row).max(0.0) as usize;
        let rows = rows.min(ROWS_OF_SELECTED);
        let width = pane.width() - BESIDE_SELECTED;
        let whole = laid(ui, &signs, size, width, rows, false, look::ON_MAP);
        let mut laid = whole.or_else(|| laid(ui, &signs, size, width, rows, true, look::ON_MAP))?;
        if with_words {
            let Of::Part(NamedPart { part, side, .. }) = it.of else {
                return None;
            };
            laid.says(ui, (part.calls(side), part.ends(side)), size, width, 1.0)?;
        }
        let at = pos2(it.at[0] as f32, it.at[1] as f32 + BELOW + GROUND.y);
        let ground = under(at, laid.size()).expand2(GROUND);
        let ground = moved_into(ground, pane);
        Some((ground, texts(laid, ground.shrink2(GROUND))))
    }

    /// The same with what is said below the name of a part, if that covers no other name.
    fn selected_with_words(
        &mut self,
        ui: &Ui,
        map: Map<'_>,
        it: &Named<'_>,
        room: &Room<'_>,
    ) -> Option<(Rect, Vec<Piece>)> {
        let all = self.selected(ui, room.pane, map, it, true)?;
        // The first place is that of the name without it.
        let mut others = room.taken.iter().skip(1);
        let is_free = !others.any(|taken| taken.intersects(all.0));
        (is_free && room.pane.contains_rect(all.0)).then_some(all)
    }

    /// What something is called on the way there: as on the map, but a Function by its whole name.
    pub(super) fn on_the_way(&self, map: Map<'_>, it: Holds<'_>) -> String {
        match it {
            Holds::Thing(thing @ Stands::Function(_)) => whole(map, thing),
            Holds::Thing(thing @ (Stands::Group(_) | Stands::File(_))) => {
                self.text(map, Of::Thing(thing))
            }
            Holds::Step(part, _) => part.whole(map.side, LETTERS),
        }
    }

    /// What a band is for, as large as it can be on the ground that it has for that, and what else
    /// there is to say below it, or behind it if there is no room below. If there is room for one
    /// alone, it is what the band is for.
    fn answer(&mut self, ui: &Ui, it: &Answer, room: &mut Room<'_>) -> Vec<Piece> {
        let paler = |colour: Color32| colour.gamma_multiply(it.there as f32);
        let mut name = self.signs(ui, &it.name);
        name.end_words_as_code_does();
        let more = it.more.as_ref().map(|more: &Also| {
            let colour = if more.is_change {
                look::CHANGED_EDGE
            } else {
                looks::BOUND_TO
            };
            (self.signs(ui, &more.words), paler(colour))
        });
        let Rect { min, max } = it.place;
        let width = max.x - min.x;
        let laid_out = |how, at_words, size| {
            let of_name = |size, rows, is_cut| {
                let laid = laid(ui, &name, size, width, rows, is_cut, paler(look::ON_MAP));
                laid.filter(|laid| laid.is_at_words == at_words)
            };
            let more = more.as_ref().map(|(more, colour)| (more, *colour));
            match how {
                Said::Alone(rows, is_cut) => Some(vec![(0.0, of_name(size, rows, is_cut)?)]),
                Said::Below(rows, is_cut, of_more) => {
                    let mut all = of_name(size, rows, is_cut)?;
                    if let Some((more, colour)) = more {
                        let more = laid(ui, more, size, width, of_more, false, colour)?;
                        all.rows
                            .extend(Some(more).filter(|it| it.is_at_words)?.rows);
                    }
                    Some(vec![(0.0, all)])
                }
                Said::Behind => {
                    let (more, colour) = more?;
                    let name = of_name(size, 1, false)?;
                    let begins = name.size().x + BEFORE_MORE;
                    let more = laid(ui, more, size, width - begins, 1, false, colour)?;
                    Some(vec![(0.0, name), (begins, more)])
                }
            }
        };
        // In smaller letters rather than with a word broken.
        let tries = SAID.into_iter().flat_map(|how| {
            let of = move |at_words| SIZES.map(|size| (how, at_words, size));
            [true, false].into_iter().flat_map(of)
        });
        for (how, at_words, size) in tries {
            let Some(parts) = laid_out(how, at_words, size) else {
                continue;
            };
            let placed = parts.into_iter().map(|(right, part)| {
                let size = part.size();
                let left = pos2(min.x + right, (min.y + max.y - size.y) / 2.0);
                (part, Rect::from_min_size(left, size))
            });
            let placed: Vec<_> = placed.collect();
            let all = placed.iter().fold(Rect::NOTHING, |all, (_, it)| all | *it);
            if all.height() <= max.y - min.y && room.is_free(all) {
                room.taken.push(all);
                let pieces = placed.into_iter().flat_map(|(part, at)| texts(part, at));
                return pieces.collect();
            }
        }
        vec![]
    }

    /// What a thing is called on the map.
    fn text(&self, map: Map<'_>, of: Of<'_>) -> String {
        match of {
            Of::Area(area) => area.name.clone(),
            Of::Part(part) => part.part.name(part.side).into_owned(),
            Of::Thing(Stands::Group(group)) => group.name.clone(),
            Of::Thing(Stands::File(file)) => {
                self.files.get(&file.thing.id).cloned().unwrap_or_default()
            }
            Of::Thing(Stands::Function(function)) => last_part(map.name_of(function)).to_owned(),
        }
    }

    /// The start of a name, each character as it is drawn (D-95).
    fn signs(&mut self, ui: &Ui, name: &str) -> Signs {
        let mut width = |c| self.letters.width(ui, c);
        let cell = width('0').unwrap_or_default();
        let is_blank = name.chars().take(LETTERS).all(char::is_whitespace);
        let shown = if is_blank { 1 } else { LETTERS };
        let sign = |c: char| {
            let drawn = width(c).filter(|_| !is_blank);
            let text = drawn.map_or_else(|| marks::number(c), |_| c.to_string());
            Sign {
                width: drawn.unwrap_or(text.len() as f32 * cell),
                text,
                is_number: drawn.is_none(),
                ends_a_word: matches!(c, ' ' | '-' | '_' | '/' | '.' | ':'),
            }
        };
        Signs {
            all: name.chars().take(shown).map(sign).collect(),
            end: width('…').unwrap_or_default(),
            goes_on: name.chars().nth(shown).is_some(),
        }
    }
}

/// The whole name of a thing.
pub(super) fn whole(map: Map<'_>, stands: Stands<'_>) -> String {
    match stands {
        Stands::Group(group) => group.name.clone(),
        Stands::File(file) => file.path.to_string(),
        Stands::Function(function) => map.name_of(function).to_owned(),
    }
}

/// None for an area, whose name counts as the floor around it.
fn hit(it: &Named<'_>, place: Rect) -> Option<Hit> {
    Some(Hit {
        of: it.of.spot()?,
        outline: corners_of(place).into(),
    })
}

/// The line on an empty floor, as large as it can be in the middle of what is in the pane of it.
fn on_empty(ui: &Ui, it: &Empty, room: &mut Room<'_>) -> Option<Piece> {
    let seen = outline::cut(it.floor.clone(), room.pane);
    let seen: Vec<_> = seen.into_iter().map(rounded).collect();
    let around = Rect::from_points(&seen);
    let colour = look::ON_MAP.gamma_multiply(it.there as f32);
    let mut tries = ROWS_ON_EMPTY.into_iter().flat_map(|part| {
        let width = part * around.width();
        SIZES.map(|size| (size, width))
    });
    tries.find_map(|(size, width)| {
        let mut job = LayoutJob::simple(it.words.clone(), look::text(size), colour, width);
        job.halign = Align::Center;
        let galley = ui.painter().layout_job(job.clone());
        let place = Rect::from_center_size(around.center(), galley.size());
        let corners = [
            place.left_top(),
            place.right_top(),
            place.right_bottom(),
            place.left_bottom(),
        ];
        let is_on_it = corners.iter().all(|at| outline::holds(&it.floor, *at));
        if galley.rows.len() > ROWS || !is_on_it || !room.is_free(place) {
            return None;
        }
        room.taken.push(place);
        let at = place.center_top();
        Some(Piece::Text { at, job })
    })
}

/// The name in letters of this size on at most so many rows, or None if it doesn't fit there. One
/// that is cut fits always, but for a row without room for a letter, and ends with `…`.
fn laid(
    ui: &Ui,
    signs: &Signs,
    size: f32,
    width: f32,
    most: usize,
    is_cut: bool,
    colour: Color32,
) -> Option<Laid> {
    let scale = size / SIZES[0];
    let (width, end) = (width / scale, signs.end);
    let all = &signs.all;
    let both = [true, false].into_iter();
    let mut both = both.filter_map(|at_words| rows(all, width, at_words, most));
    let mut rows = both.next();
    let mut goes_on = signs.goes_on;
    if let Some(last) = rows.as_ref().and_then(|rows| rows.last())
        && goes_on
        && length(all.get(last.clone())?) + end > width
    {
        rows = None;
    }
    if rows.is_none() && is_cut {
        let mut cut = rows_of(all, width, false, most);
        let last = cut.last_mut()?;
        while last.end > last.start && length(all.get(last.clone())?) + end > width {
            last.end -= 1;
        }
        if last.end == last.start {
            return None;
        }
        (rows, goes_on) = (Some(cut), true);
    }
    let rows = rows?;
    let count = rows.len();
    let ends = rows.iter().rev().skip(1);
    let mut ends = ends.filter_map(|row| all.get(row.clone())?.last());
    let is_at_words = ends.all(|sign| sign.ends_a_word);
    let format = TextFormat::simple(look::code(size), colour);
    let drawn = |(at, row): (usize, Range<usize>)| {
        let mut row = all.get(row).unwrap_or_default();
        // The blank at which a row was broken counts for nothing.
        if let [start @ .., last] = row
            && at + 1 < count
            && last.text == " "
        {
            row = start;
        }
        let mut job = LayoutJob::default();
        for part in row.chunk_by(|one, next| !one.is_number && !next.is_number) {
            let is_number = part.iter().any(|sign| sign.is_number);
            let line = if is_number { 1.0 } else { 0.0 };
            let format = TextFormat {
                underline: Stroke::new(line, colour),
                ..format.clone()
            };
            let text: String = part.iter().map(|sign| sign.text.as_str()).collect();
            job.append(&text, 0.0, format);
        }
        let mut width = length(row);
        if goes_on && at + 1 == count {
            job.append("…", 0.0, format.clone());
            width += end;
        }
        (job, width * scale)
    };
    Some(Laid {
        rows: rows.into_iter().enumerate().map(drawn).collect(),
        row: height(ui, size),
        is_at_words,
    })
}

fn length(signs: &[Sign]) -> f32 {
    signs.iter().map(|sign| sign.width).sum()
}

/// On which rows the signs come, all of them. None if they need more than so many, or if one alone
/// is wider than a row.
fn rows(signs: &[Sign], width: f32, at_words: bool, most: usize) -> Option<Vec<Range<usize>>> {
    // Of a long name no more is laid out than it takes to know that.
    let rows = rows_of(signs, width, at_words, most);
    let ends = rows.last().map_or(0, |last| last.end);
    let is_too_wide = signs.iter().any(|sign| sign.width > width);
    (ends == signs.len() && !is_too_wide).then_some(rows)
}

/// The first so many of these rows, each as full as it can be. If it is to end at a word it does
/// so where one ends in it.
fn rows_of(signs: &[Sign], width: f32, at_words: bool, most: usize) -> Vec<Range<usize>> {
    let mut rows = vec![];
    let mut from = 0;
    while from < signs.len() && rows.len() < most {
        let left = signs.get(from..).unwrap_or_default();
        let mut taken = 0.0;
        let fit = left.iter().take_while(|sign| {
            taken += sign.width;
            taken <= width
        });
        // At least one, so that it has an end.
        let mut count = fit.count().max(1);
        let follows = left.get(count..).unwrap_or_default();
        if let [blank, _, ..] = follows
            && at_words
            && blank.text == " "
        {
            // It ends this row, unseen, and doesn't start the next one.
            count += 1;
        } else if at_words && !follows.is_empty() {
            let words = left.iter().take(count).rposition(|sign| sign.ends_a_word);
            count = words.map_or(count, |last| last + 1);
        }
        rows.push(from..from + count);
        from += count;
    }
    rows
}

fn height(ui: &Ui, size: f32) -> f32 {
    ui.fonts_mut(|fonts| fonts.row_height(&look::code(size)))
}

/// A place of this size whose upper edge has its middle here.
fn under(middle: Pos2, size: Vec2) -> Rect {
    Rect::from_min_size(middle - vec2(size.x / 2.0, 0.0), size)
}

/// Moved no further than it takes to be in the pane.
fn moved_into(place: Rect, pane: Rect) -> Rect {
    let most = pane.max - place.size();
    let at = place.min.min(most).max(pane.min);
    Rect::from_min_size(at, place.size())
}

/// The rows of a name in its place, one in the middle under the other.
fn texts(laid: Laid, place: Rect) -> Vec<Piece> {
    let rows = laid.rows.into_iter().enumerate();
    let row = |(row, (job, width)): (usize, (LayoutJob, f32))| {
        let free = (place.width() - width) / 2.0;
        let at = place.min + vec2(free, row as f32 * laid.row);
        Piece::Text { at, job }
    };
    rows.map(row).collect()
}

/// How what a band is for stands beside what else there is to say of it.
#[derive(Debug, Clone, Copy)]
enum Said {
    /// Above it, on so many rows and cut or not, with that on so many rows.
    Below(usize, bool, usize),
    /// Before it on one row.
    Behind,
    /// Without it.
    Alone(usize, bool),
}

/// The name of a part as it found room.
enum Written {
    Below(InRoom),
    /// That of a sheet, on its top.
    OnTop(Vec<Piece>),
}

/// One below its part.
struct InRoom {
    laid: Laid,
    place: Rect,
    is_cut: bool,
    /// Which of the places in the room that are taken this is.
    taken: usize,
}

/// What is left of the pane for names.
struct Room<'a> {
    pane: Rect,
    /// Outlines without dents, each with the rectangle around it.
    solids: Vec<(Rect, &'a [Point])>,
    taken: Vec<Rect>,
}

impl<'a> Room<'a> {
    fn new(pane: Rect, solids: &'a [Vec<Point>]) -> Self {
        let around = |outline: &'a Vec<Point>| {
            let points: Vec<_> = outline
                .iter()
                .map(|[x, y]| pos2(*x as f32, *y as f32))
                .collect();
            (Rect::from_points(&points), outline.as_slice())
        };
        Self {
            pane,
            solids: solids.iter().map(around).collect(),
            taken: vec![],
        }
    }

    /// Whether no name is there, in the pane.
    fn has_none(&self, place: Rect) -> bool {
        self.pane.contains_rect(place) && !self.taken.iter().any(|taken| taken.intersects(place))
    }

    fn is_free(&self, place: Rect) -> bool {
        let is_on = |(around, outline): &(Rect, &[Point])| {
            around.intersects(place) && !outline::cut(outline.to_vec(), place).is_empty()
        };
        self.has_none(place) && !self.solids.iter().any(is_on)
    }
}

/// Each File's name, with as many folders before it as tell it from the other drawn Files of its
/// Package.
fn called(group: &Group) -> Vec<(BlockId, String)> {
    let folders: Vec<_> = group
        .areas
        .iter()
        .map(|area| area.package.to_string())
        .collect();
    let package = |path: &str| {
        let its = folders.iter().filter(|folder| {
            let rest = path.strip_prefix(folder.as_str());
            rest.is_some_and(|rest| folder.is_empty() || rest.starts_with('/'))
        });
        its.max_by_key(|folder| folder.len())
    };
    // The paths of one Package that end with the same name.
    let mut alike: BTreeMap<_, Vec<_>> = BTreeMap::new();
    let files = group.files.iter();
    let files: Vec<_> = files.map(|file| (file, file.path.to_string())).collect();
    let key = |path: &str| {
        let name = path.rsplit('/').next().unwrap_or(path);
        (package(path), name.to_owned())
    };
    for (_, path) in &files {
        alike.entry(key(path)).or_default().push(path.as_str());
    }
    let named = |(file, path): &(&File, String)| {
        let others = alike.get(&key(path)).map(Vec::as_slice).unwrap_or_default();
        (file.thing.id.clone(), told_apart(path, others).to_owned())
    };
    files.iter().map(named).collect()
}

/// The end of this path that none of the others has, from a folder or the name on.
fn told_apart<'a>(path: &'a str, others: &[&str]) -> &'a str {
    let starts = path.rmatch_indices('/').map(|(at, _)| at + 1);
    let mut ends = starts.filter_map(|at| path.get(at..));
    let is_alone = |end: &&str| {
        let has_it = |other: &&str| {
            let before = other.strip_suffix(*end);
            before.is_some_and(|before| before.is_empty() || before.ends_with('/'))
        };
        !others.iter().filter(|other| **other != path).any(has_it)
    };
    ends.find(is_alone).unwrap_or(path)
}

/// What is behind the last `::`, and then behind the last `.`, if there is something. The Core puts
/// Functions in order by the same rule (`last_part` in `crates/core/src/map/layout.rs`).
fn last_part(name: &str) -> &str {
    let rest = name.rsplit("::").next().unwrap_or(name);
    let last = rest.rsplit('.').next();
    last.filter(|last| !last.is_empty()).unwrap_or(name)
}
