//! How types that have no JSON of their own are written on the socket.

use core_rules::change::lines::NoHunks;
use core_rules::inside::{Leaves, NotOpened};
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

#[derive(Serialize, Deserialize)]
#[serde(remote = "NotOpened", rename_all = "snake_case")]
pub(super) enum NotOpenedName {
    NoSuchFunction,
    NoBody,
    NotUnderstood,
    TooManySteps,
    TooDeep,
    TooMuchUsed,
}

#[derive(Serialize, Deserialize)]
#[serde(remote = "Leaves", rename_all = "snake_case")]
enum LeavesName {
    Call,
    Callback,
    Round,
    Loop,
    Switch,
    Block,
    Catch,
}

/// Where a step or a way leaves to, if it does.
pub(super) mod leaves {
    use core_rules::inside::Leaves;
    use serde::{Deserialize, Deserializer, Serialize, Serializer};

    use super::LeavesName;

    #[derive(Serialize, Deserialize)]
    struct Named(#[serde(with = "LeavesName")] Leaves);

    pub(crate) fn serialize<S: Serializer>(
        leaves: &Option<Leaves>,
        to: S,
    ) -> Result<S::Ok, S::Error> {
        leaves.map(Named).serialize(to)
    }

    pub(crate) fn deserialize<'de, D: Deserializer<'de>>(
        from: D,
    ) -> Result<Option<Leaves>, D::Error> {
        Ok(Option::<Named>::deserialize(from)?.map(|Named(leaves)| leaves))
    }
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

#[cfg(test)]
mod tests {
    use super::*;
    use crate::socket::StepsOrWhy;

    /// No Repository is known that leads to the first: the File has to change between two readings.
    #[test]
    fn each_reason_why_a_function_is_not_opened_has_its_word() {
        for (why, word) in [
            (NotOpened::NoSuchFunction, "no_such_function"),
            (NotOpened::NoBody, "no_body"),
            (NotOpened::NotUnderstood, "not_understood"),
            (NotOpened::TooManySteps, "too_many_steps"),
            (NotOpened::TooDeep, "too_deep"),
            (NotOpened::TooMuchUsed, "too_much_used"),
        ] {
            let written = serde_json::json!({"not_opened": word});
            let why = StepsOrWhy::NotOpened(why);
            assert_eq!(serde_json::to_value(&why).unwrap(), written);
        }
    }
}
