//! The pins on what the Pull request changed (D-138), and where they stand (D-147).

use std::collections::BTreeSet;

use egui::{Pos2, Rect, pos2, vec2};
use service::api::StepNumber;
use service::world::BlockId;

use super::camera::{Point, rounded};

/// The radius of a head, as a part of its thing's width, and the largest and the smallest. The
/// smallest is no more than this part of the width.
const RADIUS: f64 = 0.105;
const MOST: f64 = 12.0;
const LEAST: f64 = 5.0;
const LEAST_PART: f64 = 0.2;
/// That of a pin at a floor.
const AT_FLOOR: f64 = 9.0;
/// How far the middle of a head is above the foot, as a part of the height of its thing's top on
/// screen, and in radii for a pin at a floor.
const UP: f64 = 0.47;
const UP_AT_FLOOR: f64 = 2.15;
/// A smaller head has no number.
const NUMBER_FROM: f64 = 7.0;
/// How much wider a head is for each digit after the first, in radii.
const DIGIT: f64 = 0.7;

/// Whether you are in the Step of a pin.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub(super) enum Look {
    /// You are: the head is filled.
    Current,
    /// You aren't: it is a ring.
    Other,
    /// You are, and every change of the Step in the thing is left out: it is grey.
    LeftOut,
}

/// A pin on screen.
#[derive(Debug, Clone, PartialEq)]
pub(super) struct Pin {
    pub(super) foot: Pos2,
    pub(super) head: Rect,
    /// If there is room for it.
    pub(super) number: Option<StepNumber>,
    pub(super) look: Look,
}

/// What says how the pins look.
#[derive(Debug, Clone, Copy)]
pub(super) struct Pins<'a> {
    /// The Step you are in.
    pub(super) current: StepNumber,
    /// The things in which every change of that Step is left out.
    pub(super) left_out: &'a BTreeSet<BlockId>,
}

impl<'a> Pins<'a> {
    /// On the map of one Function nothing is left out: who opens it wants to see it (D-199).
    pub(super) fn new(
        current: StepNumber,
        left_out: &'a BTreeSet<BlockId>,
        only: Option<&BlockId>,
    ) -> Self {
        const NOTHING: &BTreeSet<BlockId> = &BTreeSet::new();
        let left_out = if only.is_some() { NOTHING } else { left_out };
        Self { current, left_out }
    }

    /// The pin on the top of a thing, `width` wide and `height` high on screen.
    pub(super) fn on_top(
        &self,
        id: &BlockId,
        steps: &[StepNumber],
        foot: Point,
        [width, height]: [f64; 2],
    ) -> Option<Pin> {
        self.pin(id, steps, foot, radius_on(width), UP * height)
    }

    /// The pin on a part of this Function, which has no Steps of its own and so no number.
    pub(super) fn on_part(
        &self,
        id: &BlockId,
        steps: &[StepNumber],
        foot: Point,
        [width, height]: [f64; 2],
    ) -> Option<Pin> {
        let radius = radius_on(width);
        let look = steps.first().map(|_| self.look(id, steps))?;
        Some(pin(foot, radius, UP * height, None, look))
    }

    /// The pin at the front left corner of a floor.
    pub(super) fn at_floor(&self, id: &BlockId, steps: &[StepNumber], foot: Point) -> Option<Pin> {
        self.pin(id, steps, foot, AT_FLOOR, UP_AT_FLOOR * AT_FLOOR)
    }

    /// Whether you are in one of the Steps of a thing.
    pub(super) fn look(&self, id: &BlockId, steps: &[StepNumber]) -> Look {
        match (steps.contains(&self.current), self.left_out.contains(id)) {
            (false, _) => Look::Other,
            (true, false) => Look::Current,
            (true, true) => Look::LeftOut,
        }
    }

    /// None if no Step changed the thing.
    fn pin(
        &self,
        id: &BlockId,
        steps: &[StepNumber],
        foot: Point,
        radius: f64,
        up: f64,
    ) -> Option<Pin> {
        let is_current = steps.contains(&self.current);
        let step = if is_current {
            self.current
        } else {
            *steps.iter().min()?
        };
        let look = self.look(id, steps);
        let number = (radius >= NUMBER_FROM).then_some(step);
        Some(pin(foot, radius, up, number, look))
    }
}

/// The radius of a head on a top that is so wide on screen.
fn radius_on(width: f64) -> f64 {
    (RADIUS * width).clamp(LEAST.min(LEAST_PART * width), MOST)
}

fn pin(foot: Point, radius: f64, up: f64, number: Option<StepNumber>, look: Look) -> Pin {
    let digits = number.map_or(1, |number| number.to_string().len());
    let half = radius * (1.0 + DIGIT * (digits - 1) as f64 / 2.0);
    let foot = rounded(foot);
    let size = vec2(half as f32, radius as f32) * 2.0;
    Pin {
        foot,
        head: Rect::from_center_size(pos2(foot.x, foot.y - up as f32), size),
        number,
        look,
    }
}
