//! What a File is for, told from its path.
#![cfg(test)]

use core_rules::change::kinds::{KindRule, KindRules, Pattern};
use core_rules::model::{Kind, RepoPath};

/// The Files of Polyphony's #565, each with its Kind.
const OF_565: [(&str, Kind); 10] = [
    ("GLOSSARY.md", Kind::PaperTrail),
    (
        "crates/counterpoint-wasm/tests/entry_points.rs",
        Kind::Tests,
    ),
    ("crates/counterpoint/src/calls.rs", Kind::Code),
    ("crates/counterpoint/tests/calls_behaviour.rs", Kind::Tests),
    (
        "development/backlog/followups/FU-0878-claims-carry-only-the-tools-scope.md",
        Kind::PaperTrail,
    ),
    ("development/backlog/pr-notes/CTR-0011.md", Kind::PaperTrail),
    ("development/threat-model.md", Kind::PaperTrail),
    (
        "edge/packages/counterpoint/test/acceptance.test.ts",
        Kind::Tests,
    ),
    (
        "edge/packages/counterpoint/test/policy.test.ts",
        Kind::Tests,
    ),
    (
        "edge/packages/counterpoint/test/security.test.ts",
        Kind::Tests,
    ),
];

fn kind(rules: &KindRules, path: &str) -> Kind {
    rules.kind_of(&RepoPath::new(path).unwrap())
}

#[track_caller]
fn by_default(path: &str, expected: Kind) {
    assert_eq!(kind(&KindRules::default(), path), expected, "{path}");
}

fn segment(text: &str, kind: Kind) -> KindRule {
    let pattern = Pattern::Segment(text.to_owned());
    KindRule { pattern, kind }
}

fn name_end(text: &str, kind: Kind) -> KindRule {
    let pattern = Pattern::NameEnd(text.to_owned());
    KindRule { pattern, kind }
}

#[test]
fn the_ten_files_of_565_are_1_of_code_5_of_tests_and_4_of_paper_trail() {
    for (path, expected) in OF_565 {
        by_default(path, expected);
    }
    let rules = KindRules::default();
    let count = |wanted| {
        let kinds = OF_565.iter().map(|(path, _)| kind(&rules, path));
        kinds.filter(|kind| *kind == wanted).count()
    };
    assert_eq!(count(Kind::Code), 1);
    assert_eq!(count(Kind::Tests), 5);
    assert_eq!(count(Kind::PaperTrail), 4);
}

#[test]
fn a_script_is_code_and_a_readme_among_tests_is_tests() {
    by_default("development/scripts/check.sh", Kind::Code);
    by_default("crates/x/tests/README.md", Kind::Tests);
}

#[test]
fn each_default_rule_finds_its_files_at_the_root_and_in_a_folder() {
    for path in [
        "test/a.rs",
        "a/test/b/c.rs",
        "tests/a.rs",
        "a/tests/b/c.rs",
        "a.test.ts",
        "src/a.test.ts",
        "a.spec.ts",
        "src/a.spec.ts",
        "a_test.rs",
        "src/a_test.rs",
    ] {
        by_default(path, Kind::Tests);
    }
    by_default("a.md", Kind::PaperTrail);
    by_default("docs/a.md", Kind::PaperTrail);
}

#[test]
fn a_file_that_is_itself_named_test_is_tests() {
    by_default("bin/test", Kind::Tests);
}

#[test]
fn a_path_that_only_looks_like_a_test_or_a_document_is_code() {
    for path in [
        "contest/a.rs",
        "tested/a.rs",
        "testing/a.rs",
        "latest.ts",
        "latest.rs",
        "aspec.ts",
        "tests.rs",
        "a.test.tsx",
        "a.test.ts/b.rs",
        "a_test.rs/b.rs",
        "docs.md/a.rs",
        "a.md.rs",
        "cmd",
    ] {
        by_default(path, Kind::Code);
    }
}

#[test]
fn case_counts() {
    for path in [
        "Tests/a.rs",
        "TEST/a.rs",
        "a.TEST.ts",
        "a_Test.rs",
        "README.MD",
    ] {
        by_default(path, Kind::Code);
    }
}

#[test]
fn a_written_list_takes_the_place_of_the_default_one() {
    let rules = KindRules::new(vec![name_end(".sql", Kind::PaperTrail)]);
    assert_eq!(kind(&rules, "db/schema.sql"), Kind::PaperTrail);
    assert_eq!(kind(&rules, "db/tests/a.rs"), Kind::Code);
    assert_eq!(kind(&rules, "README.md"), Kind::Code);
}

#[test]
fn the_first_rule_that_matches_wins() {
    let sql = || name_end(".sql", Kind::PaperTrail);
    let tests = || segment("tests", Kind::Tests);
    let of = |rules, path| kind(&KindRules::new(rules), path);

    assert_eq!(of(vec![sql(), tests()], "tests/a.sql"), Kind::PaperTrail);
    assert_eq!(of(vec![tests(), sql()], "tests/a.sql"), Kind::Tests);
    // A rule that doesn't match lets the next one speak.
    assert_eq!(of(vec![sql(), tests()], "tests/a.rs"), Kind::Tests);
    // A rule may say code too, and then no later one is asked.
    let code = segment("vendor", Kind::Code);
    assert_eq!(of(vec![code, tests()], "vendor/tests/a.rs"), Kind::Code);
}

#[test]
fn with_no_rules_every_file_is_code() {
    let rules = KindRules::new(Vec::new());
    for (path, _) in OF_565 {
        assert_eq!(kind(&rules, path), Kind::Code, "{path}");
    }
}

#[test]
fn the_strata_layout_can_ask_the_rules() {
    let rules = KindRules::default();
    // The type of `kind_of` in `map::Change`.
    let kind_of: &dyn Fn(&RepoPath) -> Kind = &|path| rules.kind_of(path);
    assert_eq!(
        kind_of(&RepoPath::new("docs/a.md").unwrap()),
        Kind::PaperTrail
    );
}
