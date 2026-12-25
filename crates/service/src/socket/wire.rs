//! How types that have no JSON of their own are written on the socket.

use core_rules::change::lines::NoHunks;
use core_rules::model::{CommitId, PullRequestId};
use serde::{Deserialize, Serialize};

use crate::api::queries::Side;

/// The JSON that the id has in the state file takes unknown fields, and this one refuses them.
#[derive(Serialize, Deserialize)]
#[serde(remote = "PullRequestId", deny_unknown_fields)]
pub(super) struct Id {
    base: CommitId,
    head: CommitId,
}

#[derive(Serialize, Deserialize)]
#[serde(remote = "Side", rename_all = "snake_case")]
pub(super) enum SideName {
    Base,
    Head,
}

#[derive(Serialize, Deserialize)]
#[serde(remote = "NoHunks", rename_all = "snake_case")]
pub(super) enum NoHunksName {
    Binary,
    TooLarge,
    Link,
    Submodule,
    Renamed,
    Mode,
    Empty,
}

/// A Step goes by its number, and 0 is none.
pub(super) mod step_number {
    use core_rules::steps::StepNumber;
    use serde::de::{Error, Unexpected};
    use serde::{Deserialize, Deserializer, Serializer};

    pub(crate) fn serialize<S: Serializer>(step: &StepNumber, to: S) -> Result<S::Ok, S::Error> {
        to.serialize_u32(step.get())
    }

    pub(crate) fn deserialize<'de, D: Deserializer<'de>>(from: D) -> Result<StepNumber, D::Error> {
        let number = u32::deserialize(from)?;
        let zero = || D::Error::invalid_value(Unexpected::Unsigned(0), &"a number from 1 on");
        StepNumber::new(number).ok_or_else(zero)
    }
}
