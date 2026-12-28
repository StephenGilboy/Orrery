use std::fmt;
use std::num::NonZeroU32;

use serde::{Deserialize, Serialize};

use super::WalkError;
use crate::map::BlockId;

/// Starts the text of a step's place. No id of a Block starts with it.
const STEP: &str = "step:";
/// Ends the path of a step in there.
const AFTER_PATH: char = ':';
const BETWEEN_NUMBERS: char = '.';

/// Something on the map that a [`View`](super::View) can name: the System, a group, a File, a
/// Function, or a step inside a Function. Whether it is there isn't known here.
///
/// It has one text, which is its JSON too. It is stored and never rebuilt (D-142).
#[derive(Debug, Clone, PartialEq, Eq, PartialOrd, Ord, Hash, Serialize, Deserialize)]
#[serde(try_from = "String", into = "String")]
pub struct MapPlace {
    thing: BlockId,
    inner: Option<InnerPath>,
}

impl MapPlace {
    /// The place of a whole thing. Refuses a Package, which the map shows as part of its group.
    pub fn of(thing: BlockId) -> Result<Self, WalkError> {
        if thing.is_package() {
            return Err(WalkError::NotAPlace);
        }
        Ok(Self { thing, inner: None })
    }

    /// The place of a step inside a Function. Refuses the id of anything else.
    pub fn step(function: BlockId, inner: InnerPath) -> Result<Self, WalkError> {
        if !function.is_function() {
            return Err(WalkError::NotAPlace);
        }
        Ok(Self {
            thing: function,
            inner: Some(inner),
        })
    }

    /// Reads the text of a place again. Refuses any other text.
    pub fn parse(text: &str) -> Result<Self, WalkError> {
        let thing = |text| BlockId::parse(text).map_err(|_| WalkError::NotAPlace);
        let Some(step) = text.strip_prefix(STEP) else {
            return Self::of(thing(text)?);
        };
        let (path, function) = step.split_once(AFTER_PATH).ok_or(WalkError::NotAPlace)?;
        Self::step(thing(function)?, InnerPath::parse(path)?)
    }

    /// The thing itself, or the Function that the step is in.
    pub fn thing(&self) -> &BlockId {
        &self.thing
    }

    /// Which step in the Function. None for a whole thing.
    pub fn inner(&self) -> Option<&InnerPath> {
        self.inner.as_ref()
    }
}

impl fmt::Display for MapPlace {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        if let Some(path) = &self.inner {
            write!(f, "{STEP}{path}{AFTER_PATH}")?;
        }
        self.thing.fmt(f)
    }
}

impl TryFrom<String> for MapPlace {
    type Error = WalkError;

    fn try_from(text: String) -> Result<Self, WalkError> {
        Self::parse(&text)
    }
}

impl From<MapPlace> for String {
    fn from(place: MapPlace) -> Self {
        place.to_string()
    }
}

/// The way to a step inside a Function, as one or more numbers from 1: the first counts the steps
/// of the Function's first level, and each other one the steps right inside the step before it, in
/// the list of the two Commits. Those of a diamond's condition come first, then those of its ways,
/// way by way (D-161).
#[derive(Debug, Clone, PartialEq, Eq, PartialOrd, Ord, Hash)]
pub struct InnerPath(Vec<NonZeroU32>);

impl InnerPath {
    /// Refuses a path without a number.
    pub fn new(numbers: Vec<NonZeroU32>) -> Result<Self, WalkError> {
        if numbers.is_empty() {
            return Err(WalkError::NotAPlace);
        }
        Ok(Self(numbers))
    }

    /// The way to the step with this number inside another, or on the first level.
    pub(crate) fn below(outer: Option<&Self>, number: NonZeroU32) -> Self {
        let outer = outer.map(Self::numbers).unwrap_or_default();
        Self([outer, &[number]].concat())
    }

    /// The numbers, from the outside in.
    pub fn numbers(&self) -> &[NonZeroU32] {
        &self.0
    }

    /// Takes each number only as it is written here, so that one step has one text.
    fn parse(text: &str) -> Result<Self, WalkError> {
        let numbers = text.split(BETWEEN_NUMBERS).map(|part| {
            let number = part.parse().ok();
            number.filter(|number: &NonZeroU32| number.to_string() == part)
        });
        let numbers: Option<Vec<_>> = numbers.collect();
        Self::new(numbers.ok_or(WalkError::NotAPlace)?)
    }
}

impl fmt::Display for InnerPath {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        for (place, number) in self.0.iter().enumerate() {
            if place > 0 {
                write!(f, "{BETWEEN_NUMBERS}")?;
            }
            number.fmt(f)?;
        }
        Ok(())
    }
}
