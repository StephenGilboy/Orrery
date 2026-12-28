//! Which Functions the id of one means in the two Commits (D-164).

use super::any_pull_request::any_pull_request;
use super::*;
use core_rules::inside::Sides;
use core_rules::world::{Presence, function_in_commits};
use proptest::prelude::*;

const NO_PACKAGE: [(&str, &str); 0] = [];

/// A Commit with these Files, and in them these Functions.
fn commit(digit: char, files: &[&str], functions: &[(&str, &str)]) -> Snapshot {
    let files: Vec<_> = files.iter().map(|at| (*at, 10_000)).collect();
    let functions: Vec<_> = functions.iter().map(|(at, name)| (*at, *name, false));
    let functions: Vec<_> = functions.collect();
    having(&snapshot(digit, &NO_PACKAGE, &files), &functions)
}

fn id(at: &str, name: &str) -> BlockId {
    BlockId::function(&path(at), &QualifiedName::new(name).unwrap())
}

/// Where each Commit has the Function with this id: its path in the base, and in the head.
fn paths(of: &PullRequest, id: &BlockId) -> [Option<String>; 2] {
    let found = function_in_commits(id, &of.base, &of.head, &of.steps);
    let Some(found) = found else {
        return [None, None];
    };
    let path = |function: Option<&&Function>| Some(function?.id.path.to_string());
    [path(found.base()), path(found.head())]
}

fn at(base: &str, head: &str) -> [Option<String>; 2] {
    [base, head].map(|path| (!path.is_empty()).then(|| path.to_owned()))
}

#[test]
fn in_a_file_that_changed_it_is_where_a_snapshot_has_it() {
    let base = [("a.rs", "stays"), ("a.rs", "goes")];
    let head = [("a.rs", "stays"), ("a.rs", "comes")];
    let of = PullRequest::new(
        commit('b', &["a.rs"], &base),
        commit('e', &["a.rs"], &head),
        &[("a.rs", FileStatus::Modified)],
    );
    assert_eq!(paths(&of, &id("a.rs", "stays")), at("a.rs", "a.rs"));
    assert_eq!(paths(&of, &id("a.rs", "goes")), at("a.rs", ""));
    assert_eq!(paths(&of, &id("a.rs", "comes")), at("", "a.rs"));
}

#[test]
fn it_is_given_as_each_commit_has_it() {
    let base = [("a.rs", "f"), ("a.rs", "g")];
    let head = [("a.rs", "new"), ("a.rs", "f"), ("a.rs", "g")];
    let of = PullRequest::new(
        commit('b', &["a.rs"], &base),
        commit('e', &["a.rs"], &head),
        &[("a.rs", FileStatus::Modified)],
    );
    let found = function_in_commits(&id("a.rs", "g"), &of.base, &of.head, &of.steps);
    let line = |function: &Function| function.lines.first().get();
    assert_eq!(
        found.map(|found| found.map(line)),
        Some(Sides::Both { base: 2, head: 3 })
    );
}

#[test]
fn in_a_file_that_came_or_went_it_is_on_that_side_alone() {
    let of = PullRequest::new(
        commit('b', &["old.rs"], &[("old.rs", "f")]),
        commit('e', &["new.rs"], &[("new.rs", "f")]),
        &[
            ("old.rs", FileStatus::Deleted),
            ("new.rs", FileStatus::Added),
        ],
    );
    assert_eq!(paths(&of, &id("old.rs", "f")), at("old.rs", ""));
    assert_eq!(paths(&of, &id("new.rs", "f")), at("", "new.rs"));
}

#[test]
fn in_a_renamed_file_it_goes_by_the_new_path_and_the_old_one_is_unknown() {
    let of = PullRequest::new(
        commit('b', &["old.rs"], &[("old.rs", "f"), ("old.rs", "goes")]),
        commit('e', &["new.rs"], &[("new.rs", "f"), ("new.rs", "comes")]),
        &[("new.rs", renamed("old.rs"))],
    );
    assert_eq!(paths(&of, &id("new.rs", "f")), at("old.rs", "new.rs"));
    assert_eq!(paths(&of, &id("new.rs", "goes")), at("old.rs", ""));
    assert_eq!(paths(&of, &id("new.rs", "comes")), at("", "new.rs"));
    for name in ["f", "goes", "comes"] {
        assert_eq!(paths(&of, &id("old.rs", name)), at("", ""), "{name}");
    }
}

#[test]
fn the_old_path_of_a_renamed_file_means_the_file_that_came_to_it() {
    let base = commit('b', &["a.rs", "c.rs"], &[("a.rs", "f"), ("c.rs", "f")]);
    let head = commit('e', &["a.rs", "b.rs"], &[("a.rs", "f"), ("b.rs", "f")]);
    let changes = [("a.rs", renamed("c.rs")), ("b.rs", renamed("a.rs"))];
    let of = PullRequest::new(base.clone(), head.clone(), &changes);
    assert_eq!(paths(&of, &id("a.rs", "f")), at("c.rs", "a.rs"));
    assert_eq!(paths(&of, &id("b.rs", "f")), at("a.rs", "b.rs"));
    assert_eq!(paths(&of, &id("c.rs", "f")), at("", ""));

    let changes = [
        ("a.rs", FileStatus::Added),
        ("b.rs", renamed("a.rs")),
        ("c.rs", FileStatus::Deleted),
    ];
    let of = PullRequest::new(base, head, &changes);
    assert_eq!(paths(&of, &id("a.rs", "f")), at("", "a.rs"));
}

/// The bytes are the same, so whatever one of the two could read is in both (D-140).
#[test]
fn in_a_file_that_did_not_change_it_is_in_both_though_one_could_not_be_read() {
    let all = ["whole.rs", "base.rs", "head.rs"];
    let of = read_me(
        commit('b', &all, &[("whole.rs", "f"), ("base.rs", "f")]),
        commit('e', &all, &[("whole.rs", "f"), ("head.rs", "f")]),
    );
    for file in all {
        assert_eq!(paths(&of, &id(file, "f")), at(file, file));
        assert_eq!(paths(&of, &id(file, "g")), at("", ""));
    }
}

#[test]
fn a_file_that_one_commit_lacks_is_on_the_other_side_alone_though_the_diff_does_not_have_it() {
    let of = read_me(
        commit('b', &["base.rs"], &[("base.rs", "f")]),
        commit('e', &["head.rs"], &[("head.rs", "f")]),
    );
    assert_eq!(paths(&of, &id("base.rs", "f")), at("base.rs", ""));
    assert_eq!(paths(&of, &id("head.rs", "f")), at("", "head.rs"));
}

#[test]
fn any_other_id_leads_nowhere() {
    let all = commit('b', &["lib/a.rs"], &[("lib/a.rs", "f")]);
    let of = read_me(
        all.clone(),
        commit('e', &["lib/a.rs"], &[("lib/a.rs", "f")]),
    );
    for other in [
        id("lib/a.rs", "F"),
        id("lib/a", "f"),
        id("a.rs", "f"),
        id("lib/b.rs", "f"),
        id(README, "f"),
        BlockId::file(&path("lib/a.rs")),
        package_id("lib"),
        named("f"),
        BlockId::system(),
    ] {
        assert_eq!(paths(&of, &other), at("", ""), "{other}");
    }
}

proptest! {
    #![proptest_config(ProptestConfig { failure_persistence: None, ..Default::default() })]

    #[test]
    fn every_function_of_the_world_is_found_on_the_sides_that_have_it(of in any_pull_request()) {
        let world = of.world().unwrap();
        for file in world.groups.iter().flat_map(|group| &group.files) {
            let changes = of.diff.files();
            let change = changes.iter().find(|change| *change.path() == file.path);
            let old = change.and_then(FileChange::old_path).unwrap_or(&file.path);
            for function in &file.functions {
                let expected = match function.thing.presence {
                    Presence::InBoth => at(old.as_str(), file.path.as_str()),
                    Presence::OnlyBase => at(old.as_str(), ""),
                    Presence::OnlyHead => at("", file.path.as_str()),
                };
                prop_assert_eq!(paths(&of, &function.thing.id), expected);
            }
        }
    }

    #[test]
    fn every_function_of_a_snapshot_is_found_by_the_path_of_its_file(of in any_pull_request()) {
        let new_path = |old: &RepoPath| {
            let mut changes = of.diff.files().iter();
            let renamed = changes.find(|change| change.old_path() == Some(old));
            renamed.map_or(old, FileChange::path).clone()
        };
        for function in of.head.functions() {
            let FunctionId { path, name } = &function.id;
            let [_, head] = paths(&of, &BlockId::function(path, name));
            prop_assert_eq!(head, Some(path.to_string()));
        }
        for function in of.base.functions() {
            let FunctionId { path, name } = &function.id;
            let new = new_path(path);
            let [base, _] = paths(&of, &BlockId::function(&new, name));
            prop_assert_eq!(base, Some(path.to_string()));
            if new != *path {
                prop_assert_eq!(paths(&of, &BlockId::function(path, name)), at("", ""));
            }
        }
    }
}
