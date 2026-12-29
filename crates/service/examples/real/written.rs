//! What is written down of the four Pull requests of Polyphony, from git's own numbers and from
//! reading them, and not from a run of Orrery. The story PLAT-0003 has that of the first three.
//! That of #710 is from `git diff --numstat` with the Kinds of D-16.

use crate::opened::Name;

/// What a Pull request has to be opened as.
#[derive(Debug, Clone, Copy)]
pub struct Written {
    /// Its number on GitHub.
    pub number: u64,
    /// The Commit it was merged as.
    pub commit: &'static str,
    /// The lines that each of these names has to have, in any order. What isn't named here is not
    /// compared.
    pub lines: &'static [(Name, &'static [&'static str])],
}

/// The Files of the Commit of #565.
pub const FILES_AT_565: u64 = 3_566;

/// A usual one. All that the story has written down about its Steps, its Functions and its
/// Packages is about this one.
pub const PULL_REQUEST_565: Written = Written {
    number: 565,
    commit: "bafd1098ce6e13b98fc68b04d5afef0aec1f852b",
    lines: &[
        (Name::Files, &["code 1", "tests 5", "paper trail 4"]),
        (Name::Lines, &["+184 -35"]),
        (
            Name::LinesOfKinds,
            &["code +10 -14", "tests +76 -18", "paper trail +98 -3"],
        ),
        (Name::Steps, &["3"]),
        (Name::FunctionChanges, FUNCTIONS_OF_565),
        (Name::FunctionsOnMap, FUNCTIONS_OF_565),
        (Name::ChangedGroups, &["(root)", "Counterpoint"]),
        (
            Name::Packages,
            &[
                "the root 1",
                "crates: Crate 11",
                "edge/packages: Npm 11",
                "edge/workers: Npm 10",
            ],
        ),
    ],
};

const FUNCTIONS_OF_565: &[&str] = &[
    "crates/counterpoint/src/calls.rs//BoundMotifs::claims_for_call DocOnly",
    "crates/counterpoint/src/calls.rs//claims_for_routed Body",
    "crates/counterpoint-wasm/tests/entry_points.rs//entry_points::given_bound_motifs_when_routing_and_issuing_claims_then_counterpoints_call_rules_apply Body",
    "crates/counterpoint/tests/calls_behaviour.rs//acceptance::given_a_token_allowing_the_tool_when_claims_are_built_then_audience_scopes_and_times_are_the_routed_motifs Removed",
    "crates/counterpoint/tests/calls_behaviour.rs//acceptance::given_a_token_allowing_the_tool_when_claims_are_built_then_audience_and_times_are_the_routed_motifs_and_the_scope_is_the_tools Added",
    "crates/counterpoint/tests/calls_behaviour.rs//acceptance::given_a_tool_of_another_motif_when_claims_are_built_then_their_audience_follows_the_tool Removed",
    "crates/counterpoint/tests/calls_behaviour.rs//acceptance::given_a_tool_of_another_motif_when_claims_are_built_then_their_audience_and_scope_follow_the_tool Added",
    "crates/counterpoint/tests/calls_behaviour.rs//security::given_a_token_with_a_read_and_a_write_scope_when_claims_are_built_for_a_read_tool_then_a_write_tool_refuses_them Added",
];

/// One between the other two in size, with Files of many sorts.
pub const PULL_REQUEST_538: Written = Written {
    number: 538,
    commit: "58111b8b77bfd0e5b9cfc57ca75e982886740213",
    lines: &[
        (Name::Files, &["code 39", "tests 18", "paper trail 7"]),
        (Name::Lines, &["+1528 -341"]),
    ],
};

/// One of the largest.
pub const PULL_REQUEST_64: Written = Written {
    number: 64,
    commit: "ca4d0d5b94b7bea62305569bd2267091c6c36253",
    lines: &[
        (Name::Files, &["code 64", "tests 34", "paper trail 6"]),
        (Name::Lines, &["+9771 -273"]),
    ],
};

/// The one of the third walk, with the Function that Stephen was in.
pub const PULL_REQUEST_710: Written = Written {
    number: 710,
    commit: "4740416b5461b65b964ddede91108e0d795cdfd5",
    lines: &[
        (Name::Files, &["code 13", "tests 7", "paper trail 6"]),
        (Name::Lines, &["+834 -42"]),
    ],
};
