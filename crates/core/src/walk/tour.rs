use serde::{Deserialize, Serialize};

use super::{NarratorName, View, WalkError};

/// Views in the order in which you go through them. A Pull request has at most one Tour, the
/// newest. It was always generated, and says so.
///
/// It is about the Pull request and not about a Step, and whether its places are there isn't
/// known here (D-142).
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[serde(try_from = "RawTour", into = "RawTour")]
pub struct Tour {
    views: Vec<View>,
    by: Option<NarratorName>,
}

impl Tour {
    /// The most Views it can have.
    pub const MOST_VIEWS: usize = 20;

    /// Keeps the order. `by` is what the writer calls itself; see [`NarratorName::new`].
    ///
    /// Refuses one without a View, and one of too many.
    pub fn new(views: Vec<View>, by: &str) -> Result<Self, WalkError> {
        Self::written_by(views, NarratorName::new(by))
    }

    fn written_by(views: Vec<View>, by: Option<NarratorName>) -> Result<Self, WalkError> {
        if views.is_empty() {
            return Err(WalkError::NoViews);
        }
        if views.len() > Self::MOST_VIEWS {
            return Err(WalkError::TooManyViews { views: views.len() });
        }
        Ok(Self { views, by })
    }

    /// The Views, in order. There is always one.
    pub fn views(&self) -> &[View] {
        &self.views
    }

    /// Who wrote it. None if they gave no name that can be seen.
    pub fn by(&self) -> Option<&NarratorName> {
        self.by.as_ref()
    }

    /// The flag to show beside each of its Views. There is no Tour without it.
    pub const fn is_generated(&self) -> bool {
        true
    }
}

/// The JSON of a Tour.
#[derive(Serialize, Deserialize)]
struct RawTour {
    views: Vec<View>,
    // Named, so that serde refuses a name that is missing and doesn't read it as none.
    #[serde(deserialize_with = "Option::deserialize")]
    by: Option<NarratorName>,
    generated: bool,
}

impl TryFrom<RawTour> for Tour {
    type Error = WalkError;

    fn try_from(raw: RawTour) -> Result<Self, WalkError> {
        if !raw.generated {
            return Err(WalkError::NotGenerated);
        }
        Self::written_by(raw.views, raw.by)
    }
}

impl From<Tour> for RawTour {
    fn from(tour: Tour) -> Self {
        Self {
            generated: tour.is_generated(),
            views: tour.views,
            by: tour.by,
        }
    }
}
