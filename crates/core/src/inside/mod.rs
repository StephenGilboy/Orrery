//! What a Function does, step by step (D-119, D-125).
//!
//! An Indexer takes a Function apart and hands in an [`InsideParts`]. [`Inside::new`] refuses one
//! that can't be right, so whoever compares, places or draws an [`Inside`] can rely on it.

mod call;
mod called;
mod check;
mod compare;
mod error;
mod follow;
mod named;
mod number;
mod opener;
mod order;
mod place;
mod plain;
mod step;
mod text;

use crate::model::LineRange;

pub use call::{Call, Column, Place};
pub use called::Called;
pub use compare::{
    CanEnd, Change, Compared, ComparedInside, ComparedStep, ComparedWay, Giver, Sides,
    StepInCommit, Use, Written, compare,
};
pub use error::InsideError;
pub use follow::Followed;
pub(crate) use named::each_step;
pub use named::places_of;
pub use number::{InnerNumber, InputNumber, ListedInput, ListedStep, Source};
pub use opener::{NotOpened, Opener};
pub use place::{
    Band, BandKind, End, Line, PlacedInside, PlacedStep, Sheet, StepFloor, place_inside,
};
pub use step::{Each, InnerStep, Leaves, Symbol, Way};
pub use text::CodeText;

/// One parameter of a Function: what goes in.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Input {
    /// Its name, or its pattern as written. Two can have one name, such as `_`.
    pub name: CodeText,
    /// Its Type as written, if it is written.
    pub written_type: Option<CodeText>,
}

/// The inside of a Function before it is checked.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct InsideParts {
    /// What goes in, in the order of the code.
    pub takes: Vec<Input>,
    /// The Type of what comes out as written, if it is written.
    pub gives: Option<CodeText>,
    /// The steps of its first level, in the order in which they run.
    pub steps: Vec<InnerStep>,
    /// The calls that belong to no step, in any order.
    pub left_out: Vec<Call>,
    /// The own text of the whole body, without gaps. It may be empty.
    pub text: CodeText,
}

/// The inside of a Function: what goes in, its steps, and what comes out.
///
/// Its steps are numbered from 1 through all levels, each uses only what stands above it, and
/// ways are on diamonds alone. No call is in two places, everything lies in the Function, and
/// there are not too many steps, nor any too deep, nor do they use too much.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Inside(InsideParts);

impl Inside {
    /// How many steps there can be on all levels together (D-120).
    pub const MOST_STEPS: usize = 2_000;

    /// How many levels there can be. The steps of the Function itself are on the first, and those
    /// inside a step or in one of its ways are one deeper (D-120).
    pub const DEEPEST: usize = 32;

    /// How many lines of what is used there can be for all steps together (D-173).
    pub const MOST_USES: usize = 100_000;

    /// Goes through the steps in the order of their numbers and refuses the first thing that is
    /// wrong, then looks at the calls that were left out, and at what goes in and out.
    ///
    /// `function` is the lines from the Function's signature to its end. A refusal is a mistake
    /// of whoever took the Function apart (D-125), but for the three limits.
    pub fn new(function: LineRange, mut parts: InsideParts) -> Result<Self, InsideError> {
        parts.left_out.sort_by_key(|call| call.place);
        if let Err(error) = check::check(function, &parts) {
            order::take_apart(parts.steps);
            return Err(error);
        }
        Ok(Self(parts))
    }

    /// What goes in, in the order of the code.
    pub fn takes(&self) -> &[Input] {
        &self.0.takes
    }

    /// The Type of what comes out as written, if it is written.
    pub fn gives(&self) -> Option<&CodeText> {
        self.0.gives.as_ref()
    }

    /// The steps of its first level.
    pub fn steps(&self) -> &[InnerStep] {
        &self.0.steps
    }

    /// The calls that belong to no step, in the order of their places.
    pub fn left_out(&self) -> &[Call] {
        &self.0.left_out
    }

    /// The own text of the whole body, without gaps.
    pub fn text(&self) -> &CodeText {
        &self.0.text
    }

    /// All steps of all levels in the order of their numbers: a step, then those inside it, then
    /// those of its ways, way by way.
    pub fn in_order(&self) -> impl Iterator<Item = &InnerStep> {
        order::in_order(&self.0.steps).map(|(_, step)| step)
    }
}
