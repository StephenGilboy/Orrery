//! What the service would answer for the Pull request that most tests are about.

#[path = "made.rs"]
pub mod made;

use service::api::DiffGaps;
use service::open::Origins;

pub use made::{Made, Making, path};

impl Made {
    /// The same with so many lines removed and added in one place.
    pub fn counted(path: &str, removed: usize, added: usize) -> Self {
        let rows = [("-", removed), ("+", added)];
        let rows = rows.map(|(sign, count)| vec![format!("{sign}line"); count]);
        let rows = rows.concat();
        let rows: Vec<_> = rows.iter().map(String::as_str).collect();
        Self::new(path, removed + 20, &[(11, &rows)])
    }
}

pub const CALLS: &str = "crates/counterpoint/src/calls.rs";
/// The same in the tree.
pub const CALLS_TOLD: &str = "file crates/counterpoint/src/calls.rs";

/// Polyphony's pull request #565: its ten Files with their real paths and numbers of lines. The
/// lines of `calls.rs` are those of `development/design/one-change-at-a-time.png` and its like;
/// the other Files have made up ones.
pub fn pull_request_565() -> Making {
    let calls = Made::new(
        CALLS,
        530,
        &[
            (
                160,
                &[
                    " }",
                    " ",
                    " /// The claims Counterpoint signs for one call of a Tool.",
                    " ///",
                    "-/// They carry every Scope of the token that belongs to the",
                    "-/// routed Motif, so that the Motif can check the call by",
                    "-/// itself.",
                    "-///",
                    "-/// The check and the claims come from one place, see D-112. All",
                    "-/// Scopes of the Motif go along, the required one among them.",
                    "+/// They carry the one Scope that the called Tool requires,",
                    "+/// and no other Scope of the token (D-409). So claims that",
                    "+/// were captured from a read can't be used for a write.",
                    "+///",
                    "+/// The check and the claims come from one place, see D-409, which",
                    "+/// replaces D-112.",
                    "+///",
                    " pub fn claims_for_call(",
                    "     ctx: &CallContext,",
                    "     tool: &str,",
                ],
            ),
            (
                182,
                &[
                    " ) -> Result<ScopeClaims, CounterpointError> {",
                    "     let spec = ctx.motifs.route(tool)?;",
                    "     // The check and the claims come from one place.",
                    "     claims_for_routed(ctx, spec, now)",
                    " }",
                    " ",
                ],
            ),
            (
                210,
                &[
                    " ",
                    " /// The Scope check and claims for a Tool [`BoundMotifs::route`] returned.",
                    "-/// Crate-private, so no caller can pass a spec routing didn't return.",
                    "+/// The claims carry the Tool's required Scope alone (D-409). Crate-private,",
                    "+/// so no caller can pass a spec routing didn't return.",
                    " fn claims_for_routed(",
                    "     ctx: &CallContext,",
                    "     spec: &ToolSpec,",
                    "     now: UnixSeconds,",
                    " ) -> Result<ScopeClaims, CounterpointError> {",
                    "     let required = spec.required_scope();",
                    "     if !ctx.token_scopes.contains(required) {",
                    "         return Err(missing_scope(spec));",
                    "     }",
                    "     let audience = spec.name().motif();",
                    "-    let scopes: ScopeSet = ctx",
                    "-        .token_scopes",
                    "-        .iter()",
                    "-        .filter(|scope| scope.motif() == audience)",
                    "-        .cloned()",
                    "-        .collect();",
                    "     let expires_at = now",
                    "         .get()",
                    "         .checked_add(CLAIM_LIFETIME_SECS)",
                    "         .ok_or(CounterpointError::Clock)?;",
                    "     ScopeClaims::new(ClaimsFields {",
                    "         audience: audience.clone(),",
                    "         subject: ctx.subject.clone(),",
                    "         grant: ctx.grant.clone(),",
                    "-        scopes,",
                    "+        scopes: std::iter::once(required.clone()).collect(),",
                    "         issued_at: now,",
                    "         expires_at,",
                    "         request: ctx.request.clone(),",
                    "     })",
                    " }",
                ],
            ),
        ],
    )
    .function(
        "claims_for_call",
        "/// The claims Counterpoint signs for one call of a Tool.",
    )
    .function(
        "claims_for_routed",
        "/// The Scope check and claims for a Tool [`BoundMotifs::route`] returned.",
    );
    let others = [
        ("GLOSSARY.md", 1, 1),
        (
            "development/backlog/followups/FU-0878-claims-carry-only-the-tools-scope.md",
            0,
            11,
        ),
        ("development/backlog/pr-notes/CTR-0011.md", 0, 84),
        ("development/threat-model.md", 2, 2),
        ("crates/counterpoint/tests/calls_behaviour.rs", 13, 56),
        ("crates/counterpoint-wasm/tests/entry_points.rs", 2, 3),
        ("edge/packages/counterpoint/test/acceptance.test.ts", 1, 5),
        ("edge/packages/counterpoint/test/policy.test.ts", 1, 4),
        ("edge/packages/counterpoint/test/security.test.ts", 1, 8),
    ];
    let others = others.map(|(path, removed, added)| Made::counted(path, removed, added));
    let packages = [
        ("crates/counterpoint", "counterpoint"),
        ("crates/counterpoint-wasm", "counterpoint-wasm"),
        ("edge/packages/counterpoint", "@polyphony/counterpoint"),
    ];
    Making {
        title: "Signed claims are for one call (#565)".to_owned(),
        packages: packages
            .map(|(folder, name)| (folder.to_owned(), name.to_owned()))
            .into(),
        files: [vec![calls], others.into()].concat(),
        problems: 0,
        gaps: DiffGaps::default(),
        head: 'b',
        origins: Origins::default(),
    }
}

/// What an arrow says, but for the arrow of a File without how many lines were added and removed.
pub fn without_lines(told: &str) -> String {
    let Some((name, lines)) = told
        .rsplit_once(", +")
        .filter(|_| told.starts_with("file "))
    else {
        return told.to_owned();
    };
    let selected = lines.find(", ").map_or("", |at| &lines[at..]);
    format!("{name}{selected}")
}
