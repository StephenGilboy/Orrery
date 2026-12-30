//! What stands below the map while a value is followed: the card and the buttons to go on (D-184,
//! D-190). Its height stays the same from stop to stop, so that the map keeps its size.

use std::fmt::Debug;
use std::hash::Hash;
use std::sync::Arc;

use egui::accesskit::{Live, Role};
use egui::text::{LayoutJob, TextFormat};
use egui::{
    Color32, Event, Galley, Key, Modifiers, Rect, Response, Sense, Ui, UiBuilder, Vec2, WidgetInfo,
    pos2, vec2,
};

use service::api::inside::SaidOfFunction;

use super::add_code;
use super::card::{Card, Piece};
use super::walk::{Main, Place, Walk};
use crate::look;
use crate::panels;
use crate::panels::draw::{self, Look, SMALL};
use crate::panels::letters::Letters;
use crate::panels::scroll::Scroll;
use crate::panels::words::grouped;

/// How high it is where there is room.
pub const HEIGHT: f32 = CARD + BUTTONS;
/// The least it needs: the card scrolls in what is left of it.
pub const LEAST: f32 = 80.0 + BUTTONS;
const CARD: f32 = 118.0;
const BUTTONS: f32 = 44.0;

/// What is free around all of it, between two buttons, and between two rows of the card.
const AROUND: Vec2 = vec2(14.0, 10.0);
const GAP: f32 = 8.0;
const ROWS: f32 = 3.0;
/// How large the letters are.
const SIZE: f32 = 13.0;

/// What was pressed.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
pub enum Pressed {
    /// The main button, whatever it says.
    Main,
    /// To the stop before this one.
    Back,
    /// To the floor around.
    BackOut,
    /// Into the step that the card is about.
    Into,
}

/// The card and the buttons, and how far the card is scrolled.
pub struct Below {
    names: Letters,
    /// Those of what Claude wrote.
    words: Letters,
    scroll: Scroll,
    /// The card that was drawn last, and where that was. A long Function takes a while to look
    /// through for one, so that isn't done in each frame.
    card: Card,
    at: Option<Place>,
    /// What was said of the Function then.
    said: Option<Arc<SaidOfFunction>>,
    /// Whether the main button gets the focus when it is drawn.
    takes_focus: bool,
}

impl Default for Below {
    fn default() -> Self {
        Self {
            names: Letters::new(look::code(SIZE)),
            words: Letters::new(look::text(SIZE)),
            scroll: Scroll::default(),
            card: Card::default(),
            at: None,
            said: None,
            takes_focus: false,
        }
    }
}

impl Below {
    /// Gives the focus to the main button when it is drawn next.
    pub fn take_the_focus(&mut self) {
        self.takes_focus = true;
    }

    /// Draws both in all the room that there is, with what is said of the Function now. A newer one
    /// is there without a move of the card (D-217).
    pub fn show(
        &mut self,
        ui: &mut Ui,
        walk: &Walk,
        said: Option<&Arc<SaidOfFunction>>,
    ) -> Option<Pressed> {
        let is_there = self.at.as_ref().is_some_and(|place| walk.is_at(place));
        let is_the_same = match (&self.said, said) {
            (Some(before), Some(now)) => Arc::ptr_eq(before, now),
            (before, now) => before.is_none() && now.is_none(),
        };
        if !is_there {
            self.at = Some(walk.place());
            self.scroll.back_to_top();
        }
        if !is_there || !is_the_same {
            self.said = said.cloned();
            self.card = Card::of(walk, said.map(|said| &**said));
        }
        let all = ui.max_rect();
        ui.set_clip_rect(all.intersect(ui.clip_rect()));
        ui.painter().rect_filled(all, 0, look::PANE);
        draw::set_up(ui);
        let line = all.max.y - BUTTONS;
        let row = all.with_min_y(line).shrink2(AROUND);
        let number = walk.number();
        let number = number.map(|(at, all)| format!("{} of {}", grouped(at), grouped(all)));
        let number = number.map(|it| draw::plain(&it, look::text(SIZE), look::SECONDARY_TEXT));
        let number = number.map(|job| ui.painter().layout_job(job));
        let buttons = buttons(ui, walk);
        let wide = buttons.iter().map(|button| button.width + GAP).sum::<f32>();
        let beside = number
            .as_ref()
            .filter(|it| it.size().x + wide <= row.width());
        let above = number.as_ref().filter(|_| beside.is_none());
        let into = self.card(ui, all.with_max_y(line), above.cloned());
        let mut pressed = into.as_ref().and_then(|(ui, button)| {
            let does = draw::is_pressed(ui, button).then_some(Pressed::Into);
            does.or(self.by_key(ui, button))
        });
        let is_from_there = match pressed {
            // Nothing happens, so the button is still there.
            Some(Pressed::Back) => walk.can_go_back(),
            pressed => pressed.is_some(),
        };
        ui.painter()
            .hline(all.x_range(), all.min.y, (1.0, look::SECONDARY_TEXT));
        ui.painter().hline(all.x_range(), line, (1.0, look::CODE));
        if let Some(number) = beside {
            let at = pos2(row.min.x, row.center().y - number.size().y / 2.0);
            ui.painter().galley(at, Arc::clone(number), look::TEXT);
        }
        let mut left = row.max.x - wide + GAP;
        for button in buttons {
            let place = Rect::from_min_size(pos2(left, row.min.y), vec2(button.width, SMALL));
            // The place keeps its focus whatever it says now.
            let mut ui = part_of(ui, place, button.presses);
            let response = draw::small_button(&mut ui, button.name, button.look);
            if button.presses == Pressed::Main
                && (std::mem::take(&mut self.takes_focus) || is_from_there)
            {
                // The button into the step can be gone after it.
                response.request_focus();
            }
            let does = button.look != Look::Dim && draw::is_pressed(&ui, &response);
            pressed = pressed.or(does.then_some(button.presses));
            pressed = pressed.or(self.by_key(&ui, &response));
            left += button.width + GAP;
        }
        pressed
    }

    /// What a key does while this button has the focus: one of the walk, or one that scrolls the
    /// card. That has nothing that takes the focus, and can be longer than its place.
    fn by_key(&mut self, ui: &Ui, button: &Response) -> Option<Pressed> {
        for key in panels::keys(ui, &[button.id]) {
            self.scroll.press(key);
        }
        button.has_focus().then(|| walked(ui)).flatten()
    }

    /// Draws the card, and gives the button into the step, if there is one. It stands below what
    /// scrolls, so that it is always seen. The number stands at the top if it has no room beside the
    /// other buttons.
    fn card(
        &mut self,
        ui: &mut Ui,
        room: Rect,
        number: Option<Arc<Galley>>,
    ) -> Option<(Ui, Response)> {
        let mut inner = room.shrink2(vec2(AROUND.x, 0.0));
        inner.max.y -= ROWS;
        let into = self.card.into.as_ref().map(|into| {
            let place = inner.with_min_y(inner.max.y - SMALL);
            inner.max.y = place.min.y - ROWS;
            (place, way_in(ui, &mut self.names, into, place.width()))
        });
        let Self {
            names,
            words: claudes,
            scroll,
            card,
            ..
        } = self;
        let mut text = part_of(ui, inner, "card");
        let output = scroll.area(&mut text, "card").show(&mut text, |ui| {
            ui.add_space(AROUND.y);
            if let Some(number) = number {
                // The words of the card have it for a reader.
                let (at, _) = ui.allocate_exact_size(number.size(), Sense::hover());
                ui.painter().galley(at.min, number, look::TEXT);
            }
            words(ui, &mut [names, claudes], card);
        });
        scroll.drawn(&output);
        into.map(|(place, name)| {
            let mut ui = part_of(ui, place, Pressed::Into);
            let button = draw::small_button(&mut ui, &name, Look::Other);
            (ui, button)
        })
    }
}

/// `N` and `P` do the same while one of the buttons has the focus. A key that is held counts once.
fn walked(ui: &Ui) -> Option<Pressed> {
    ui.input(|input| {
        input.events.iter().find_map(|event| match event {
            Event::Key {
                key,
                pressed: true,
                repeat: false,
                modifiers: Modifiers::NONE,
                ..
            } => match key {
                Key::N => Some(Pressed::Main),
                Key::P => Some(Pressed::Back),
                _ => None,
            },
            _ => None,
        })
    })
}

/// One of the buttons to go on.
struct Button {
    presses: Pressed,
    name: &'static str,
    look: Look,
    width: f32,
}

/// Those that there are here, from left to right.
fn buttons(ui: &Ui, walk: &Walk) -> Vec<Button> {
    let (main, does) = walk.main();
    let name = match main {
        Main::Next => "Next",
        Main::FromTheStart => "From the start",
        Main::BackOut => BACK_OUT,
    };
    let out = (walk.floor().is_some() && main != Main::BackOut).then_some(BACK_OUT);
    let dim = |does, look| if does { look } else { Look::Dim };
    let out = out.map(|out| (Pressed::BackOut, out, Look::Other));
    let back = (Pressed::Back, "Back", dim(walk.can_go_back(), Look::Other));
    let main = (Pressed::Main, name, dim(does, Look::Main));
    let all = [back].into_iter().chain(out).chain([main]);
    all.map(|(presses, name, look)| Button {
        presses,
        name,
        look,
        width: draw::small_width(ui, name),
    })
    .collect()
}

const BACK_OUT: &str = "Back out";

/// Writes the title and the rows. For a reader all of it is one text, said when you get there.
/// The letters are those of names and of Claude's words.
fn words(ui: &mut Ui, letters: &mut [&mut Letters; 2], card: &Card) {
    let mut jobs = vec![];
    if let [kind, name, became @ ..] = &card.title[..] {
        let mut job = LayoutJob::default();
        add(ui, letters, &mut job, kind, look::SECONDARY_TEXT);
        add(ui, letters, &mut job, name, look::TEXT);
        for became in became {
            add(ui, letters, &mut job, became, look::MAIN_BUTTON);
        }
        // Not in the colour of a change, since it says nothing of one.
        if let Some(end) = &card.end {
            add(ui, letters, &mut job, end, look::SECONDARY_TEXT);
        }
        jobs.push(job);
    }
    for row in &card.rows {
        let mut job = LayoutJob::default();
        if !row.label.is_empty() {
            let label = format!("{} ", row.label);
            let format = TextFormat::simple(look::semibold(SIZE), look::SECONDARY_TEXT);
            job.append(&label, 0.0, format);
        }
        for piece in &row.pieces {
            add(ui, letters, &mut job, piece, look::TEXT);
        }
        jobs.push(job);
    }
    let width = ui.available_width();
    let galleys: Vec<_> = jobs
        .into_iter()
        .map(|mut job| {
            job.wrap.max_width = width;
            ui.painter().layout_job(job)
        })
        .collect();
    let rows = galleys.iter().map(|galley| galley.size().y + ROWS);
    let high = (rows.sum::<f32>() - ROWS).max(0.0);
    let (room, response) = ui.allocate_exact_size(vec2(width, high), Sense::hover());
    let mut at = room.min;
    for galley in galleys {
        let next = at + vec2(0.0, galley.size().y + ROWS);
        ui.painter().galley(at, galley, look::TEXT);
        at = next;
    }
    response.widget_info(|| WidgetInfo::labeled(Role::Label, true, card.told()));
    ui.ctx().accesskit_node_builder(response.id, |node| {
        node.set_live(Live::Polite);
    });
}

/// Adds a piece in its own font.
fn add(
    ui: &Ui,
    [names, claudes]: &mut [&mut Letters; 2],
    job: &mut LayoutJob,
    piece: &Piece,
    color: Color32,
) {
    let mut on_its_ground = |words, color| {
        let format = TextFormat {
            background: look::CODE,
            ..claudes.format(color)
        };
        claudes.add(ui, job, words, 0.0, &format);
    };
    match piece {
        Piece::Claude(words) => on_its_ground(words, color),
        Piece::Generated(words) => on_its_ground(words, look::SECONDARY_TEXT),
        Piece::Text(words) => {
            job.append(words, 0.0, TextFormat::simple(look::text(SIZE), color));
        }
        Piece::Code(name) => add_code(ui, names, job, name, color),
    }
}

/// The name of the button into the step. The end of a long name is cut, so that it fits.
fn way_in(ui: &Ui, names: &mut Letters, into: &[Piece], room: f32) -> String {
    let words = into.iter().map(|piece| match piece {
        Piece::Code(name) => names.drawn(ui, name, look::TEXT).text,
        Piece::Text(words) => words.clone().into_owned(),
        Piece::Claude(words) | Piece::Generated(words) => words.clone(),
    });
    let whole: String = words.collect();
    if draw::small_width(ui, &whole) <= room {
        return whole;
    }
    let ends: Vec<_> = whole.char_indices().map(|(at, _)| at).collect();
    let cut = |end: usize| format!("{}…", &whole[..end]);
    let fit = ends.partition_point(|end| draw::small_width(ui, &cut(*end)) <= room);
    cut(ends[fit.saturating_sub(1)])
}

/// A place with an id of its own, so that what has the focus in it keeps that.
fn part_of(ui: &mut Ui, place: Rect, name: impl Hash + Debug) -> Ui {
    let id = ui.unique_id().with(name);
    ui.new_child(UiBuilder::new().scope_id(id).max_rect(place))
}
