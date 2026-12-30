//! The row above the map that says how a call gets to its Function (D-218). Claude says so, and
//! nobody else.

use std::sync::Arc;

use egui::accesskit::Role;
use egui::text::LayoutJob;
use egui::{
    Frame, Galley, Id, Key, Margin, Modifiers, Popup, PopupCloseBehavior, Rect, Response, Sense,
    Stroke, StrokeKind, Ui, Vec2, WidgetInfo, pos2, vec2,
};
use service::api::{FunctionId, NarratorName};

use super::{add_code, file_name};
use crate::look;
use crate::panels::draw::{self, SMALL};
use crate::panels::letters::{Letters, told};
use crate::panels::words::generated;

/// How high it is, with a route and without one.
pub const HEIGHT: f32 = 40.0;

/// What is free at both sides, and between two things in the row.
const SIDE: f32 = 14.0;
const GAP: f32 = 6.0;
/// What is free between the letters of a name and the edge of its button.
const INSIDE: f32 = 8.0;
const SIZE: f32 = 13.0;
/// How narrow the name of the writer can be made before it goes, and the button of the nearest name.
const LEAST_WRITER: f32 = 48.0;
const LEAST_NAME: f32 = 32.0;

const TITLE: &str = "Called by";
const BETWEEN: &str = "›";

/// What the row has to show.
#[derive(Debug, Clone, Copy)]
pub struct Called<'a> {
    /// The Functions, from where a call enters to the nearest one. Never none.
    pub route: &'a [FunctionId],
    /// Who says so, if they gave a name.
    pub by: Option<&'a NarratorName>,
    /// The one whose code is open.
    pub open: Option<&'a FunctionId>,
}

/// What was done in the row.
#[derive(Debug, Clone, Default, PartialEq, Eq)]
pub struct Done {
    /// The name that was pressed. The code of the one that is open is wanted no longer then.
    pub pressed: Option<FunctionId>,
    /// Whether Escape was pressed on the name whose code is open.
    pub is_escaped: bool,
    /// Whether the focus was on something that isn't there any more, or was to go there.
    pub has_lost_the_focus: bool,
}

/// The row, and whether the list of those that enter first is open.
pub struct Route {
    names: Letters,
    words: Letters,
    is_open: bool,
    /// What had the focus when the row was drawn last, with its id then.
    focus: Option<(Focused, Id)>,
    /// The name that gets the focus when the row is drawn next.
    due: Option<FunctionId>,
    /// The same as long as Escape is down that closed its code: egui takes the focus away at each
    /// press, also of a key that is held.
    held: Option<FunctionId>,
}

#[derive(Debug, Clone, PartialEq, Eq)]
enum Focused {
    /// This name, or the button of the list that stands for it while its code is open.
    Name(FunctionId),
    /// The button of the list by itself.
    Button,
    /// Something in the list.
    InList,
}

impl Default for Route {
    fn default() -> Self {
        Self {
            names: Letters::new(look::code(SIZE)),
            words: Letters::new(look::text(SIZE)),
            is_open: false,
            focus: None,
            due: None,
            held: None,
        }
    }
}

/// What stands where.
struct Laid {
    title: (Arc<Galley>, Rect),
    /// The button for those that enter first, and how many they are.
    more: Option<Rect>,
    behind: usize,
    /// The others.
    names: Vec<(Arc<Galley>, Rect)>,
    between: Arc<Galley>,
    generated: (Arc<Galley>, Rect),
}

impl Route {
    /// Gives the focus to this name when the row is drawn next, or to what stands for it.
    pub fn take_the_focus(&mut self, name: &FunctionId) {
        self.due = Some(name.clone());
        self.held = Some(name.clone());
    }

    /// Draws it in all the room there is, which is empty without a route.
    pub fn show(&mut self, ui: &mut Ui, called: Option<Called<'_>>) -> Done {
        let all = ui.max_rect();
        ui.set_clip_rect(all.intersect(ui.clip_rect()));
        ui.painter().rect_filled(all, 0, look::MAP);
        let is_down = ui.input(|input| input.key_down(Key::Escape));
        self.held.take_if(|_| !is_down);
        let focused = ui.memory(|memory| memory.focused());
        if focused.is_none() && self.due.is_none() {
            self.due = self.held.clone();
        }
        let had = self.focus.take();
        // Another thing can have it by now.
        let had = had.filter(|(_, id)| focused.is_none_or(|focused| focused == *id));
        let Some(called) = called else {
            self.is_open = false;
            self.held = None;
            return Done {
                has_lost_the_focus: self.due.take().is_some() || had.is_some(),
                ..Done::default()
            };
        };
        let laid = self.laid(ui, called, all);
        let (title, place) = laid.title;
        ui.painter().galley(place.min, title, look::ON_MAP);
        label(ui, "title", place, TITLE);
        let mut done = Done::default();
        let (behind, shown) = called.route.split_at(laid.behind);
        let button = laid.more.map(|place| {
            let (button, pressed) = self.more(ui, called, behind, place);
            done.pressed = pressed;
            button.id
        });
        self.is_open &= button.is_some();
        let mut standing = vec![];
        for (at, (name, (galley, place))) in shown.iter().zip(laid.names).enumerate() {
            if at > 0 || button.is_some() {
                let size = laid.between.size();
                let at = pos2(place.min.x - GAP - size.x, place.center().y - size.y / 2.0);
                ui.painter()
                    .galley(at, Arc::clone(&laid.between), look::KEYS);
            }
            let id = ui.scope_id().with(name_of(name));
            let its = Chip {
                galley,
                is_on: called.open == Some(name),
                told: whole(name),
            };
            let pressed = its.show(ui, id, place);
            done.pressed = done.pressed.or(pressed.then(|| name.clone()));
            standing.push((name, id));
        }
        let (galley, place) = laid.generated;
        ui.painter().galley(place.min, galley, look::KEYS);
        let by = called.by.map(NarratorName::as_str);
        label(ui, "generated", place, &told(&generated(by)));

        let of = |name: &FunctionId| {
            let its = standing.iter().find(|(it, _)| *it == name);
            its.map(|it| it.1)
                .or(button.filter(|_| behind.contains(name)))
        };
        let is_on_open =
            |on: &Focused| matches!(on, Focused::Name(name) if called.open == Some(name));
        // One that has closed the list is gone by now.
        done.is_escaped =
            draw::is_typed(ui, Key::Escape) && had.as_ref().is_some_and(|(on, _)| is_on_open(on));
        let goes_to = match (self.due.take(), &had) {
            (Some(name), _) => Some(of(&name)),
            (None, Some((Focused::Name(name), was))) => {
                Some(of(name)).filter(|now| *now != Some(*was))
            }
            // All names have room now, so the one that it stood for is the first.
            (None, Some((Focused::Button | Focused::InList, _))) if button.is_none() => {
                Some(standing.first().map(|it| it.1))
            }
            (None, _) => None,
        };
        match goes_to {
            Some(Some(id)) => ui.memory_mut(|memory| memory.request_focus(id)),
            Some(None) => done.has_lost_the_focus = true,
            None => {}
        }
        self.focus = ui.memory(|memory| memory.focused()).and_then(|id| {
            let on = if Some(id) == button {
                let open = called.open.filter(|open| behind.contains(open));
                open.map_or(Focused::Button, |open| Focused::Name(open.clone()))
            } else if let Some((name, _)) = standing.iter().find(|it| it.1 == id) {
                Focused::Name((*name).clone())
            } else if self.is_open {
                Focused::InList
            } else {
                return None;
            };
            Some((on, id))
        });
        done
    }

    /// The button for those that enter first, and their list if it is open.
    fn more(
        &mut self,
        ui: &mut Ui,
        called: Called<'_>,
        behind: &[FunctionId],
        place: Rect,
    ) -> (Response, Option<FunctionId>) {
        let open = called.open.filter(|open| behind.contains(open));
        let name = more(behind.len());
        let its = Chip {
            galley: ui.painter().layout_job(of_more(behind.len())),
            is_on: open.is_some(),
            told: open.map_or(name.clone(), |open| format!("{name}, {}", whole(open))),
        };
        let button = ui.interact(place, ui.scope_id().with("more"), Sense::click());
        if its.draw(ui, &button) {
            self.is_open = !self.is_open;
        }
        let was_open = self.is_open;
        let (mut is_open, mut pressed) = (was_open, None);
        let width = ui.max_rect().width() - 2.0 * SIDE - 2.0 * GAP;
        let frame = Frame::new()
            .fill(look::MAP)
            .stroke(Stroke::new(1.0, look::KEYS))
            .corner_radius(draw::ROUND)
            .inner_margin(Margin::same(GAP as i8));
        Popup::from_response(&button)
            .open_bool(&mut is_open)
            .close_behavior(PopupCloseBehavior::CloseOnClickOutside)
            .frame(frame)
            .show(|ui| {
                draw::set_up(ui);
                ui.spacing_mut().item_spacing = Vec2::splat(GAP);
                for name in behind {
                    let galley = self.name(ui, name, width);
                    let (_, place) = ui.allocate_space(vec2(galley.size().x + 2.0 * INSIDE, SMALL));
                    let its = Chip {
                        galley,
                        is_on: open == Some(name),
                        told: whole(name),
                    };
                    let id = ui.scope_id().with(name_of(name));
                    if its.show(ui, id, place) {
                        pressed = Some(name.clone());
                    }
                }
            });
        self.is_open = is_open && pressed.is_none();
        let is_escaped =
            was_open && ui.input_mut(|input| input.consume_key(Modifiers::NONE, Key::Escape));
        if was_open && !self.is_open && (pressed.is_some() || is_escaped) {
            button.request_focus();
        }
        (button, pressed)
    }

    /// Where each stands. What has no room gives way in the order of D-218.
    fn laid(&mut self, ui: &Ui, called: Called<'_>, room: Rect) -> Laid {
        let painter = ui.painter();
        let title = painter.layout_job(draw::plain(TITLE, look::semibold(SIZE), look::ON_MAP));
        let between = painter.layout_job(draw::plain(BETWEEN, look::text(SIZE), look::KEYS));
        let step = 2.0 * GAP + between.size().x;
        let left = room.min.x + SIDE + title.size().x + GAP;
        // What the names and the last words have together.
        let wide = (room.max.x - SIDE - 2.0 * GAP - left).max(0.0);

        let route = called.route;
        let mut names: Vec<_> = route
            .iter()
            .map(|name| self.name(ui, name, f32::INFINITY))
            .collect();
        let width = |galley: &Arc<Galley>| galley.size().x + 2.0 * INSIDE;
        let of_more = |count: usize| ui.painter().layout_job(of_more(count));
        let taken = |names: &[Arc<Galley>], behind: usize| {
            let button = (behind > 0).then(|| width(&of_more(behind)));
            let shown = names.get(behind..).unwrap_or_default().iter().map(width);
            let all: Vec<_> = button.into_iter().chain(shown).collect();
            all.iter().sum::<f32>() + step * all.len().saturating_sub(1) as f32
        };

        let mut words = |text: &str, most: f32| {
            let job = self.words.drawn(ui, text, look::KEYS);
            ui.painter().layout_job(draw::fit(job, most, 1))
        };
        let by = called.by.map(NarratorName::as_str);
        let whole = words(&generated(by), f32::INFINITY);
        let without = words(&generated(None), f32::INFINITY);
        let own = words(&generated(Some("")), f32::INFINITY).size().x;
        let for_words = wide - taken(&names, 0);
        let is_cut = for_words >= own + LEAST_WRITER;
        let last = if whole.size().x <= for_words {
            whole
        } else if by.is_some() && is_cut {
            // Whole points, so that no part of one is too much.
            words(&generated(by), for_words.floor())
        } else {
            without
        };

        let for_names = wide - last.size().x;
        let nearest = route.len().saturating_sub(1);
        let fits = |behind: &usize| taken(&names, *behind) <= for_names;
        let behind = (0..nearest).find(fits).unwrap_or(nearest);
        let over = taken(&names, behind) - for_names;
        if let (Some(galley), Some(name)) = (names.last_mut(), route.last())
            && over > 0.0
        {
            let most = (width(galley) - over).max(LEAST_NAME) - 2.0 * INSIDE;
            *galley = self.name(ui, name, most);
        }

        let middle = room.center().y;
        let mut at = left;
        let mut put = |width: f32, height: f32, gap: f32| {
            let corner = pos2(at, middle - height / 2.0);
            at += width + gap;
            Rect::from_min_size(corner, vec2(width, height))
        };
        let button = (behind > 0).then(|| put(width(&of_more(behind)), SMALL, step));
        let shown = names.into_iter().skip(behind);
        let shown = shown.map(|galley| {
            let place = put(width(&galley), SMALL, step);
            (galley, place)
        });
        let names: Vec<_> = shown.collect();
        let its = |galley: Arc<Galley>, x: f32| {
            let corner = pos2(x, middle - galley.size().y / 2.0);
            let place = Rect::from_min_size(corner, galley.size());
            (galley, place)
        };
        let end = names.last().map_or(left, |(_, place)| place.max.x);
        Laid {
            title: its(title, room.min.x + SIDE),
            more: button,
            behind,
            names,
            between,
            generated: its(last, end + 2.0 * GAP),
        }
    }

    /// The letters of a name, no wider than this with what is free beside them.
    fn name(&mut self, ui: &Ui, name: &FunctionId, width: f32) -> Arc<Galley> {
        let mut job = LayoutJob::default();
        add_code(
            ui,
            &mut self.names,
            &mut job,
            name.name.as_str(),
            look::ON_MAP,
        );
        ui.painter().layout_job(draw::fit(job, width, 1))
    }
}

/// One of the buttons in the row.
struct Chip {
    galley: Arc<Galley>,
    /// Whether the code is open that it stands for.
    is_on: bool,
    /// What a reader hears, and what stands under the pointer.
    told: String,
}

impl Chip {
    /// Draws it here, and gives whether it was pressed.
    fn show(&self, ui: &Ui, id: Id, place: Rect) -> bool {
        let button = ui.interact(place, id, Sense::click());
        let is_pressed = self.draw(ui, &button);
        button.on_hover_text(&self.told);
        is_pressed
    }

    fn draw(&self, ui: &Ui, button: &Response) -> bool {
        let place = button.rect;
        let (fill, edge) = if self.is_on {
            (look::SHEET_EDGE, look::SELECTED)
        } else {
            (look::SHEET, look::SHEET_EDGE)
        };
        let painter = ui.painter();
        painter.rect(
            place,
            draw::ROUND,
            fill,
            Stroke::new(1.0, edge),
            StrokeKind::Inside,
        );
        let at = place.left_center() + vec2(INSIDE, -self.galley.size().y / 2.0);
        painter.galley(at, Arc::clone(&self.galley), look::ON_MAP);
        button.widget_info(|| {
            WidgetInfo::selected(Role::Button, true, self.is_on, self.told.as_str())
        });
        if button.clicked() {
            button.request_focus();
        }
        if button.has_focus() {
            // That of the panes can't be seen on the dark.
            let line = Stroke::new(2.0, look::SELECTED);
            painter.rect_stroke(place.expand(1.0), draw::ROUND, line, StrokeKind::Outside);
        }
        draw::is_pressed(ui, button)
    }
}

/// What tells one from another also in egui's memory.
fn name_of(name: &FunctionId) -> (&'static str, &str, &str) {
    ("name", name.path.as_str(), name.name.as_str())
}

/// Its whole name and where it is.
fn whole(name: &FunctionId) -> String {
    let (name, file) = (name.name.as_str(), file_name(&name.path));
    format!("{} in {}", told(name), told(file))
}

fn more(count: usize) -> String {
    format!("{count} more")
}

fn of_more(count: usize) -> LayoutJob {
    draw::plain(&more(count), look::text(SIZE), look::ON_MAP)
}

fn label(ui: &Ui, name: &str, place: Rect, words: &str) {
    let label = ui.interact(place, ui.scope_id().with(name), Sense::hover());
    label.widget_info(|| WidgetInfo::labeled(Role::Label, true, words));
}
