//! A value that is followed in the window: the inputs above the map, the card below it and the code
//! in the place of the diff (D-184, D-190).

use std::collections::BTreeSet;

use egui::{Rect, Ui, vec2};
use service::api::inside::{ComparedInside, InnerPath, OpenedFunction};
use service::api::queries::Side;
use service::world::{BlockId, Presence};

use crate::follow::Walk;
use crate::follow::below::{self, Below, Pressed};
use crate::follow::code::{At, Code, Shown};
use crate::follow::inputs::{Inputs, Pick};
use crate::look;
use crate::panels::draw::{self, Look};
use crate::panels::letters::told;
use crate::zoom::{Following, Move, Opened, Zoom};

/// How high the map is at least before the card gives way.
const MAP: f32 = 160.0;
/// The row with the button that begins.
pub(super) const BEGIN: f32 = 44.0;

/// What stands around the map of a Function, and the walk through it, if there is one.
#[derive(Default)]
pub(super) struct Around {
    inputs: Inputs,
    below: Below,
    code: Code,
    walking: Option<Walking>,
}

/// A walk through a Function.
struct Walking {
    of: Subject,
    walk: Walk,
    /// The floors that what is faint was worked out for last.
    seen: Option<Seen>,
}

/// The version, the floor of the walk and the one that the map shows.
type Seen = (Side, Option<InnerPath>, Option<Option<InnerPath>>);

/// A Function that something can be followed through.
#[derive(Clone)]
pub(super) struct Subject {
    function: BlockId,
    presence: Presence,
    opened: Opened,
}

impl Subject {
    /// The one that you are in on the map.
    fn on(map: &Zoom) -> Option<Self> {
        let (function, presence, opened) = map.opened()?;
        let of = Self {
            function,
            presence,
            opened: opened.clone(),
        };
        of.list().filter(|list| !list.steps.is_empty())?;
        Some(of)
    }

    fn list(&self) -> Option<&ComparedInside> {
        match &*self.opened.function {
            OpenedFunction::Whole(inside) | OpenedFunction::InPart { inside, .. } => {
                Some(&inside.list)
            }
            OpenedFunction::Refused(_) => None,
        }
    }
}

impl Around {
    pub(super) fn is_followed(&self) -> bool {
        self.walking.is_some()
    }

    /// The Function that they are about: the one that is followed, or else the one you are in.
    pub(super) fn subject(&self, map: &Zoom) -> Option<Subject> {
        let walking = self.walking.as_ref().map(|walking| walking.of.clone());
        walking.or_else(|| Subject::on(map))
    }

    fn picked(&self) -> Option<Pick> {
        let walking = self.walking.as_ref()?;
        Some(walking.walk.value().map_or(Pick::EveryStep, Pick::Value))
    }

    /// How high the inputs are at this width.
    pub(super) fn height(&mut self, ui: &Ui, of: &Subject, side: Side, width: f32) -> f32 {
        let picked = self.picked();
        of.list().map_or(0.0, |list| {
            self.inputs.height(ui, list, side, picked, width)
        })
    }

    /// How high the card and its buttons are in what is left with the map.
    pub(super) fn height_below(room: f32) -> f32 {
        (room - MAP).clamp(below::LEAST, below::HEIGHT)
    }

    /// Draws the inputs and does what was pressed.
    pub(super) fn show_inputs(&mut self, ui: &mut Ui, of: &Subject, map: &mut Zoom) {
        let picked = self.picked();
        let Some(list) = of.list() else {
            return;
        };
        match self.inputs.show(ui, list, map.side(), picked) {
            Some(pick) if Some(pick) == picked => self.ends(map),
            Some(pick) => self.begins(of.clone(), pick, map),
            None => {}
        }
    }

    /// Draws the button that begins with the first value that is plain.
    pub(super) fn show_begin(&mut self, ui: &mut Ui, of: &Subject, map: &mut Zoom) {
        let all = ui.max_rect();
        ui.painter().rect_filled(all, 0, look::PANE);
        let Some(list) = of.list() else {
            return;
        };
        let side = map.side();
        let first = list.first_value(side);
        let name = first.and_then(|first| {
            let input = list.takes.get(first.get() as usize - 1)?;
            let name = &input.sides().on(side)?.name;
            Some(format!("Follow {}", told(&name.shown())))
        });
        let name = name.unwrap_or_else(|| "Go through every step".to_owned());
        let inner = all.shrink2(vec2(14.0, 10.0));
        let width = draw::small_width(ui, &name).min(inner.width());
        let place = Rect::from_min_max(egui::pos2(inner.max.x - width, inner.min.y), inner.max);
        let mut place = ui.new_child(egui::UiBuilder::new().max_rect(place));
        let button = draw::small_button(&mut place, &name, Look::Main);
        if draw::is_pressed(ui, &button) {
            self.below.take_the_focus();
            let pick = first.map_or(Pick::EveryStep, Pick::Value);
            self.begins(of.clone(), pick, map);
        }
    }

    fn begins(&mut self, of: Subject, pick: Pick, map: &mut Zoom) {
        let walk = Walk::new(&of.opened.function, of.presence, pick.value(), map.side());
        self.walking = walk.map(|walk| Walking {
            of,
            walk,
            seen: None,
        });
        self.leads(map, true);
    }

    pub(super) fn ends(&mut self, map: &mut Zoom) {
        if self.walking.take().is_some() {
            map.follow(None);
        }
    }

    /// Shows on the map where the walk is, and goes there if you moved it.
    fn leads(&mut self, map: &mut Zoom, is_moved: bool) {
        let Some(walking) = &mut self.walking else {
            return;
        };
        let function = &walking.of.function;
        map.select_step(function, walking.walk.step());
        if is_moved {
            map.go_to_floor(function, walking.walk.floor());
        }
        self.sees(map);
    }

    /// Works out what is faint on the floors that are seen now.
    pub(super) fn sees(&mut self, map: &mut Zoom) {
        let Some(Walking { of, walk, seen }) = &mut self.walking else {
            return;
        };
        let on_map = map.floor_in(&of.function);
        let now = (map.side(), walk.floor().cloned(), on_map.clone());
        if seen.as_ref() == Some(&now) {
            return;
        }
        let mut floors: BTreeSet<Option<InnerPath>> = BTreeSet::new();
        for floor in [now.1.clone(), on_map.flatten()] {
            let numbers = floor.as_ref().map_or(&[][..], InnerPath::numbers);
            floors
                .extend((0..=numbers.len()).map(|to| InnerPath::new(numbers[..to].to_vec()).ok()));
        }
        *seen = Some(now);
        let mut faint = BTreeSet::new();
        for floor in &floors {
            faint.extend(walk.beside_on(floor.as_ref()));
        }
        map.follow(Some(Following {
            function: of.function.clone(),
            faint,
        }));
    }

    /// Does what was done on the map, after which `gone_into` is what you went to.
    pub(super) fn moved(&mut self, moves: Vec<Move>, gone_into: Option<&BlockId>, map: &mut Zoom) {
        let Some(walking) = &mut self.walking else {
            return;
        };
        if gone_into.is_some_and(|to| *to != walking.of.function) {
            return self.ends(map);
        }
        let walk = &mut walking.walk;
        if walk.side() != map.side() {
            let before = walk.floor().cloned();
            walk.shows(map.side());
            let is_elsewhere = walk.floor() != before.as_ref();
            self.leads(map, is_elsewhere);
        }
        for its in moves {
            let Some(Walking { walk, .. }) = &mut self.walking else {
                return;
            };
            match its {
                Move::Floor(floor) => walk.goes_to(floor),
                Move::Step(step) if walk.step() == Some(&step) => {}
                Move::Step(step) => walk.is_clicked(&step),
                Move::Into(step) => walk.goes_into(&step),
                Move::Next => walk.goes_on(),
                Move::Back => walk.goes_back(),
            }
            self.leads(map, true);
        }
        self.sees(map);
    }

    /// Draws the card and the buttons, and does what was pressed.
    pub(super) fn show_below(&mut self, ui: &mut Ui, map: &mut Zoom) {
        let Some(Walking { walk, .. }) = &mut self.walking else {
            return;
        };
        match self.below.show(ui, walk) {
            Some(Pressed::Main) => walk.goes_on(),
            Some(Pressed::Back) => walk.goes_back(),
            Some(Pressed::BackOut) => walk.goes_out(),
            Some(Pressed::Into) => {
                if let Some(step) = walk.step().cloned() {
                    walk.goes_into(&step);
                }
            }
            None => return,
        }
        self.leads(map, true);
        ui.ctx().request_repaint();
    }

    /// Draws the code of the Function.
    pub(super) fn show_code(&mut self, ui: &mut Ui) {
        let Some(Walking { of, walk, .. }) = &self.walking else {
            return;
        };
        let side = walk.side();
        let [base, head] = &of.opened.sources;
        let (source, is_there) = match side {
            Side::Base => (base, of.presence != Presence::OnlyHead),
            Side::Head => (head, of.presence != Presence::OnlyBase),
        };
        let shown = match source {
            Some(source) => Shown::Code(source),
            None if is_there => Shown::Unreadable,
            None => Shown::NotIn(side),
        };
        let names = walk.names();
        let at = walk.step().zip(walk.lines());
        let at = at.map(|(step, lines)| At {
            step,
            lines,
            names: &names,
        });
        self.code.show(ui, shown, at);
    }
}
