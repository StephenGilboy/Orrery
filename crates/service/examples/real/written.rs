//! What is written down of the four Pull requests of Polyphony, from git's own numbers and from
//! reading them, and not from a run of Orrery. The story PLAT-0003 has that of the first three.
//! That of #710 is from `git diff --numstat` with the Kinds of D-16, and the steps are from the
//! code by the rules of D-119, D-121 and D-183.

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
    /// What some of its Functions have inside them.
    pub insides: &'static [WrittenInside],
}

/// What a Function has to have inside it.
#[derive(Debug, Clone, Copy)]
pub struct WrittenInside {
    /// The path of its File.
    pub path: &'static str,
    /// Its name.
    pub name: &'static str,
    /// How much of it is written.
    pub shown: Shown,
    /// The rows, in their order.
    pub rows: &'static [&'static str],
}

impl WrittenInside {
    /// Its path and its name.
    pub fn id(&self) -> String {
        format!("{}//{}", self.path, self.name)
    }
}

/// How much of a Function is written down.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Shown {
    /// All there is.
    All,
    /// The steps on its own floor, without what is in them.
    Floor,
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
    insides: &[
        WrittenInside {
            path: "crates/counterpoint/src/calls.rs",
            name: "claims_for_routed",
            shown: Shown::All,
            rows: CLAIMS_FOR_ROUTED,
        },
        WrittenInside {
            path: "crates/counterpoint/src/calls.rs",
            name: "BoundMotifs::claims_for_call",
            shown: Shown::All,
            rows: &[
                "same: takes self: &self",
                "same: takes ctx: &CallContext",
                "same: takes tool: &ToolName",
                "same: takes now: UnixSeconds",
                "same: cube route, bound to (_, spec), or ends the call [route]",
                "same: cube claims_for_routed [claims_for_routed]",
                "same: gives Result<ScopeClaims, CounterpointError>",
            ],
        },
    ],
};

/// The table in D-119, with what #565 did to it.
const CLAIMS_FOR_ROUTED: &[&str] = &[
    "same: takes ctx: &CallContext",
    "same: takes spec: &ToolSpec",
    "same: takes now: UnixSeconds",
    "same: diamond !ctx.token_scopes.allows(required) [allows]",
    "same:   way yes, ends the call",
    "same:     cube missing_scope [missing_scope]",
    "same:   way no",
    "gone: funnel filter, bound to scopes [iter, filter, cloned, collect]",
    "gone:   cube scope.motif() == audience [motif]",
    "same: cube checked_add · and_then, bound to expires_at, or ends the call [get, checked_add, ok_or, and_then]",
    "new: cube std::iter::once [std::iter::once, collect]",
    "changed: cube ScopeClaims::new [ScopeClaims::new]",
    "same: gives Result<ScopeClaims, CounterpointError>",
    "same: left out required_scope",
    "same: left out Err",
    "same: left out name",
    "same: left out motif",
    "same: left out clone",
    "same: left out clone",
    "same: left out clone",
    "same: left out clone",
    "new: left out clone",
    "same: left out clone",
];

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
    insides: &[],
};

/// One of the largest.
pub const PULL_REQUEST_64: Written = Written {
    number: 64,
    commit: "ca4d0d5b94b7bea62305569bd2267091c6c36253",
    lines: &[
        (Name::Files, &["code 64", "tests 34", "paper trail 6"]),
        (Name::Lines, &["+9771 -273"]),
    ],
    insides: &[],
};

/// The one of the third walk, with the Function that Stephen was in.
pub const PULL_REQUEST_710: Written = Written {
    number: 710,
    commit: "4740416b5461b65b964ddede91108e0d795cdfd5",
    lines: &[
        (Name::Files, &["code 13", "tests 7", "paper trail 6"]),
        (Name::Lines, &["+834 -42"]),
    ],
    insides: &[
        WrittenInside {
            path: "edge/workers/motif-fugue/src/shell/page-tools.ts",
            name: "publishing",
            shown: Shown::Floor,
            rows: &[
                "same: cube ready, bound to r [ready]",
                "same: diamond \"result\" in r",
                "same: cube indexOf [indexOf]",
                "same: cube bytesFor, bound to text [bytesFor]",
                "same: diamond typeof text !== \"string\"",
                "same: cube indexOf [indexOf]",
                "same: cube publishPageIndex, bound to next [publishPageIndex]",
                "same: diamond !next.ok",
                "same: diamond next.value.status.unchanged",
                "new: cube nextPageIndexQuestion [nextPageIndexQuestion]",
                "new: cube generationOf [generationOf]",
                "new: cube gate, bound to stop [gate]",
                "new: diamond stop !== undefined",
                "same: cube signAndSwap, bound to done [signAndSwap]",
                "same: diamond typeof done !== \"number\"",
                "same: cube recordListed [recordListed]",
                "same: cube dropDraftIf [dropDraftIf]",
                "same: cube pagePublishedAnswer [pagePublishedAnswer]",
            ],
        },
        WrittenInside {
            path: "edge/workers/motif-fugue/src/shell/page-tools.ts",
            name: "publishPage",
            shown: Shown::Floor,
            rows: &[
                "gone: cube ready, bound to r [ready]",
                "gone: diamond \"result\" in r",
                "gone: cube indexOf [indexOf]",
                "gone: cube bytesFor, bound to text [bytesFor]",
                "gone: diamond typeof text !== \"string\"",
                "gone: cube indexOf [indexOf]",
                "gone: cube publishPageIndex, bound to next [publishPageIndex]",
                "gone: diamond !next.ok",
                "gone: diamond next.value.status.unchanged",
                "gone: cube signAndSwap, bound to done [signAndSwap]",
                "gone: diamond typeof done !== \"number\"",
                "gone: cube recordListed [recordListed]",
                "gone: cube dropDraftIf [dropDraftIf]",
                "gone: cube pagePublishedAnswer [pagePublishedAnswer]",
                "new: cube asking [asking]",
            ],
        },
    ],
};
