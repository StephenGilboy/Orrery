//! Pull request #565 of Polyphony, `ca7b004` to `bafd109`, typed in: names, lines and the diff.

/// The Packages in the order of their folders, which is the order of their slots, and their lines.
pub const PACKAGES: [(&str, u32); 33] = [
    ("(root)", 1094),
    ("antiphon-core", 10083),
    ("antiphon-wasm", 4113),
    ("arpeggio-core", 5961),
    ("arpeggio-wasm", 1480),
    ("counterpoint", 29957),
    ("counterpoint-wasm", 4091),
    ("fugue-core", 22260),
    ("fugue-wasm", 7288),
    ("repertoire-core", 12686),
    ("repertoire-wasm", 7830),
    ("subject-id", 480),
    ("@polyphony/a11y-testkit", 7614),
    ("@polyphony/antiphon", 3021),
    ("@polyphony/backup", 2409),
    ("@polyphony/counterpoint", 6642),
    ("@polyphony/fugue", 7978),
    ("@polyphony/logging", 387),
    ("@polyphony/repertoire", 3113),
    ("@polyphony/site-shell", 36),
    ("@polyphony/testkit", 1501),
    ("@polyphony/tonic", 4695),
    ("@polyphony/wasm-runtime", 390),
    ("@polyphony/backup-worker", 648),
    ("@polyphony/cadence", 10522),
    ("@polyphony/fermata", 20981),
    ("@polyphony/mail-capture", 1473),
    ("@polyphony/motif-antiphon", 2439),
    ("@polyphony/motif-echo", 1556),
    ("@polyphony/motif-fugue", 8565),
    ("@polyphony/motif-repertoire", 5886),
    ("@polyphony/motif-tonic", 3645),
    ("@polyphony/overture", 16289),
];

/// The slots of the Packages that hold a File of the diff.
pub const CHANGED: [usize; 4] = [0, 5, 6, 15];

#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub enum Kind {
    Code,
    Tests,
    PaperTrail,
}

/// The Files by their Package's slot, then by path, with their Kind and lines.
pub const FILES: [(&str, Kind, u32); 10] = [
    ("GLOSSARY.md", Kind::PaperTrail, 385),
    (
        "development/backlog/followups/FU-0878-claims-carry-only-the-tools-scope.md",
        Kind::PaperTrail,
        11,
    ),
    (
        "development/backlog/pr-notes/CTR-0011.md",
        Kind::PaperTrail,
        95,
    ),
    ("development/threat-model.md", Kind::PaperTrail, 95),
    ("crates/counterpoint/src/calls.rs", Kind::Code, 526),
    (
        "crates/counterpoint/tests/calls_behaviour.rs",
        Kind::Tests,
        1195,
    ),
    (
        "crates/counterpoint-wasm/tests/entry_points.rs",
        Kind::Tests,
        852,
    ),
    (
        "edge/packages/counterpoint/test/acceptance.test.ts",
        Kind::Tests,
        157,
    ),
    (
        "edge/packages/counterpoint/test/policy.test.ts",
        Kind::Tests,
        235,
    ),
    (
        "edge/packages/counterpoint/test/security.test.ts",
        Kind::Tests,
        453,
    ),
];

/// The Functions by their File, then by first line: name, what happened, whether it is a test, lines.
/// A renamed one is one removed and one added. A removed one has its lines from the base.
pub const FUNCTIONS: [(&str, &str, bool, u32); 8] = [
    ("claims_for_call", "doc only", false, 67),
    ("claims_for_routed", "body changed", false, 29),
    (
        "given_a_token_allowing_the_tool_when_claims_are_built_then_audience_scopes_and_times_are_the_routed_motifs",
        "removed",
        true,
        15,
    ),
    (
        "given_a_token_allowing_the_tool_when_claims_are_built_then_audience_and_times_are_the_routed_motifs_and_the_scope_is_the_tools",
        "added",
        true,
        15,
    ),
    (
        "given_a_tool_of_another_motif_when_claims_are_built_then_their_audience_follows_the_tool",
        "removed",
        true,
        8,
    ),
    (
        "given_a_tool_of_another_motif_when_claims_are_built_then_their_audience_and_scope_follow_the_tool",
        "added",
        true,
        14,
    ),
    (
        "given_a_token_with_a_read_and_a_write_scope_when_claims_are_built_for_a_read_tool_then_a_write_tool_refuses_them",
        "added",
        true,
        35,
    ),
    (
        "given_bound_motifs_when_routing_and_issuing_claims_then_counterpoints_call_rules_apply",
        "body changed",
        true,
        64,
    ),
];

/// The Steps: title, what it holds, Files, lines, and the File its selection starts on.
pub const STEPS: [(&str, &str, &str, &str, usize); 3] = [
    ("What changed", "Code", "1 file", "+10 −14", 4),
    ("The proof", "Tests", "5 files", "+76 −18", 5),
    ("The paper trail", "Paper trail", "4 files", "+98 −3", 0),
];

#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub enum Line {
    File,
    Gap,
    Added,
    Removed,
    Context,
}

pub struct DiffLine {
    pub kind: Line,
    pub text: &'static str,
}

/// Two hundred lines of the diff, with the path of each File and the gaps between Hunks.
pub fn diff() -> Vec<DiffLine> {
    let line = |raw: &'static str| {
        let (kind, cut) = match raw.as_bytes().first() {
            Some(b'F') => (Line::File, 5),
            Some(b'@') => (Line::Gap, 0),
            Some(b'+') => (Line::Added, 1),
            Some(b'-') => (Line::Removed, 1),
            _ => (Line::Context, 1),
        };
        DiffLine {
            kind,
            text: raw.get(cut..).unwrap_or_default(),
        }
    };
    include_str!("pr-565.diff").lines().map(line).collect()
}
