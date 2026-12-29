//! What the map has of a value that is followed (D-184, D-190). Where you are on its way is known by
//! [`crate::follow`], and the map only shows it.

use std::collections::BTreeSet;

use service::api::inside::InnerPath;
use service::api::queries::Side;
use service::world::{BlockId, Presence};

use super::camera::Pane;
use super::here::Way;
use super::parts::Spot;
use super::things::On;
use super::{Opened, Zoom, hand};

/// A value that is followed, as the map shows it.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Following {
    /// Through which Function.
    pub function: BlockId,
    /// The steps that have nothing to do with it, on the floors that you see.
    pub faint: BTreeSet<InnerPath>,
}

/// What you did on the map while a value is followed, for its walk.
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum Move {
    /// Went to the floor in this step, or to the Function's own.
    Floor(Option<InnerPath>),
    /// Clicked on a step.
    Step(InnerPath),
    /// Pressed Return at one, or clicked on it again.
    Into(InnerPath),
    /// Pressed the key for the next stop.
    Next,
    /// And the one for the stop before.
    Back,
}

impl Zoom {
    /// From now on this is followed, or nothing. It moves nothing.
    pub fn follow(&mut self, following: Option<Following>) {
        self.following = following;
    }

    /// The Function that you are in or are going to, which Commits have it, and its steps, if they
    /// are known.
    pub fn opened(&self) -> Option<(BlockId, Presence, &Opened)> {
        let function = self.going_or_here()?.thing;
        let opened = self.insides.get(&function)?.opened.as_ref()?;
        let presence = self.function(&function)?.thing.presence;
        Some((function, presence, opened))
    }

    /// The Commit that is shown.
    pub fn side(&self) -> Side {
        self.side
    }

    /// The floor of this Function that you see. None if you see another thing's.
    pub fn floor_in(&self, function: &BlockId) -> Option<Option<InnerPath>> {
        let on = self.going_or_here()?;
        (on.thing == *function).then_some(on.step)
    }

    /// Selects this step of a Function, or nothing.
    pub fn select_step(&mut self, function: &BlockId, step: Option<&InnerPath>) {
        self.selected = step.and_then(|step| {
            let inside = self.insides.get(function)?;
            let around = step.numbers().split_last()?.1.to_vec();
            let around = InnerPath::new(around).ok();
            let floor = inside.floor(self.side, around.as_ref())?;
            let number = floor.number_of(step)?;
            (floor.step_at(number).as_ref() == Some(step))
                .then(|| Spot::Part(floor.on.clone(), number))
        });
    }

    /// Goes to the floor in this step of a Function, or to its own, and there to what is selected,
    /// if that isn't in the pane.
    pub fn go_to_floor(&mut self, function: &BlockId, step: Option<&InnerPath>) {
        let on = On {
            thing: function.clone(),
            step: step.cloned(),
        };
        if self.going_or_here().as_ref() == Some(&on) {
            self.shows_selected = true;
        } else {
            self.sets_off(&on);
        }
    }

    /// Brings the selected part into the pane, if it is due.
    pub(super) fn shows_what_is_selected(&mut self, pane: Option<&Pane>) {
        if self.moving.is_some() || !std::mem::take(&mut self.shows_selected) {
            return;
        }
        let camera = pane.and_then(|pane| {
            let Some(Spot::Part(on, number)) = &self.selected else {
                return None;
            };
            let way = Way::to(self.seen(), &self.camera, pane)?;
            let here = way.here(pane);
            let floor = here.floor().filter(|floor| floor.on == *on)?;
            let place = floor.parts.get(*number)?.place;
            Some(hand::showing(
                self.seen(),
                &self.camera,
                pane,
                here.lie,
                place,
            ))
        });
        if let Some(camera) = camera {
            self.camera = camera;
        }
    }

    /// Whether a value is followed through this Function.
    pub(super) fn is_followed(&self, function: &BlockId) -> bool {
        let following = self.following.as_ref();
        following.is_some_and(|it| it.function == *function)
    }

    /// What a press on this part does while a value is followed. None if that is the same as
    /// always.
    pub(super) fn follows(&self, on: &On, number: usize) -> Option<Move> {
        if !self.is_followed(&on.thing) {
            return None;
        }
        let inside = self.insides.get(&on.thing)?;
        let step = inside.floor(self.side, on.step.as_ref())?.step_at(number)?;
        // What you see of a step that you are in is its floor.
        let here = self.going_or_here().filter(|here| here.thing == on.thing);
        let here = here.and_then(|here| here.step);
        if here.is_some_and(|here| here.numbers().starts_with(step.numbers())) {
            return Some(Move::Floor(Some(step)));
        }
        let is_again = self.selected == Some(Spot::Part(on.clone(), number));
        Some(if is_again {
            Move::Into(step)
        } else {
            Move::Step(step)
        })
    }
}
