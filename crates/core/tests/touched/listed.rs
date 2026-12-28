//! What stands in the list, under which names and in which order.

use super::*;
use core_rules::map::BlockId;

/// The Packages of Polyphony at #710, by folder. Those in `edge` have a scope in their manifest.
const CRATES: [&str; 11] = [
    "antiphon-core",
    "antiphon-wasm",
    "arpeggio-core",
    "arpeggio-wasm",
    "counterpoint",
    "counterpoint-wasm",
    "fugue-core",
    "fugue-wasm",
    "repertoire-core",
    "repertoire-wasm",
    "subject-id",
];
const LIBRARIES: [&str; 3] = ["antiphon", "fugue", "tonic"];
const WORKERS: [&str; 3] = ["cadence", "motif-fugue", "overture"];

#[test]
fn a_pull_request_like_710_lists_every_package_under_its_folder_and_the_root_last() {
    let row = |folder: &str, scope: &str, name: &&str| {
        (format!("{folder}/{name}"), format!("{scope}{name}"))
    };
    let crates = CRATES.iter().map(|name| row("crates", "", name));
    let libraries = LIBRARIES.iter();
    let libraries = libraries.map(|name| row("edge/packages", "@polyphony/", name));
    let workers = WORKERS.iter();
    let workers = workers.map(|name| row("edge/workers", "@polyphony/", name));
    let packages: Vec<_> = crates.chain(libraries).chain(workers).collect();
    let mut packages: Vec<_> = packages.iter().map(|(at, name)| (&**at, &**name)).collect();
    // They come in any order.
    packages.reverse();

    let tools = "edge/workers/motif-fugue/src/shell/page-tools.ts";
    let files = [
        changed("edge/workers/motif-fugue/README.md"),
        added("edge/workers/motif-fugue/test/publishing.test.ts", 30),
        changed("crates/fugue-core/tests/question.rs").with(&[("asks", 3, 9)], &[("asks", 3, 10)]),
        changed_at(tools, &[ONE_TO_TWO, (Some((20, 20)), Some((21, 23)))]).with(
            &[("ready", 1, 9), ("publishPage", 11, 40)],
            &[("ready", 1, 10), ("publishPage", 12, 43)],
        ),
        changed("edge/workers/motif-fugue/src/asking.ts"),
        changed("crates/fugue-wasm/src/lib.rs"),
        changed("GLOSSARY.md"),
        added("crates/fugue-core/src/question.rs", 12).with(&[], &[("next", 2, 8)]),
        changed("scripts/threat-proofs.py"),
    ];
    assert_eq!(
        PullRequest::of(&packages, &files).told(),
        [
            "crates/",
            "  fugue-core +14 -1",
            "    step 2, Code, +12 -0",
            "      src/question.rs new +12 -0",
            "        next Added +7 -0",
            "    step 5, Tests, +2 -1",
            "      tests/question.rs changed +2 -1",
            "  fugue-wasm +2 -1",
            "    step 3, Code, +2 -1",
            "      src/lib.rs changed +2 -1",
            "  not touched: antiphon-core, antiphon-wasm, arpeggio-core, arpeggio-wasm, \
             counterpoint, counterpoint-wasm, repertoire-core, repertoire-wasm, subject-id",
            "edge/packages/",
            "  not touched: antiphon [@polyphony/antiphon], fugue [@polyphony/fugue], \
             tonic [@polyphony/tonic]",
            "edge/workers/",
            "  motif-fugue [@polyphony/motif-fugue] +39 -4",
            "    step 4, Code, +7 -3",
            "      src/asking.ts changed +2 -1",
            "      src/shell/page-tools.ts changed +5 -2",
            "        ready Body +2 -1",
            "        publishPage Body +3 -1",
            "    step 5, Tests, +30 -0",
            "      test/publishing.test.ts new +30 -0",
            "    step 6, PaperTrail, +2 -1",
            "      README.md changed +2 -1",
            "  not touched: cadence [@polyphony/cadence], overture [@polyphony/overture]",
            "  (root) +4 -2",
            "    step 1, Code, +2 -1",
            "      scripts/threat-proofs.py changed +2 -1",
            "    step 6, PaperTrail, +2 -1",
            "      GLOSSARY.md changed +2 -1",
        ]
    );
}

#[test]
fn a_repository_without_a_workspace_is_the_root_alone_and_nothing_else_is_named() {
    let pull = PullRequest::of(&[], &[changed("src/a.rs")]);
    assert_eq!(
        pull.told(),
        [
            "  (root) +2 -1",
            "    step 1, Code, +2 -1",
            "      src/a.rs changed +2 -1",
        ]
    );
    let list = pull.touched().unwrap();
    assert_eq!(list.folders, []);
    assert_eq!(list.root.name.manifest, None);
}

#[test]
fn a_single_package_beside_the_root_that_was_not_touched_is_named() {
    let pull = PullRequest::of(&[("web", "site")], &[changed("a.md")]);
    let told = pull.told();
    assert_eq!(told[..2], ["/", "  not touched: web [site]"]);
    assert_eq!(told[2], "  (root) +2 -1");
}

#[test]
fn the_root_is_there_without_files_if_nothing_in_it_changed() {
    let pull = PullRequest::of(&[("a", "a")], &[changed("a/x.rs")]);
    assert_eq!(pull.told().last().unwrap(), "  (root) +0 -0");
    assert_eq!(pull.touched().unwrap().root.steps, []);
}

#[test]
fn folders_go_by_their_text_with_none_first_and_a_package_in_another_is_under_that_ones_folder() {
    let packages = [
        ("z", "z"),
        ("a/c", "c"),
        ("a-b/x", "x"),
        ("a/b/inner", "inner"),
        ("a/b", "b"),
        ("a/b-2", "b-2"),
    ];
    let files = [changed("a/b/inner/x.rs"), changed("a/b/x.rs")];
    assert_eq!(
        PullRequest::of(&packages, &files).told(),
        [
            "/",
            "  not touched: z",
            "a/",
            "  b +2 -1",
            "    step 1, Code, +2 -1",
            "      x.rs changed +2 -1",
            "  not touched: b-2, c",
            "a-b/",
            "  not touched: x",
            "a/b/",
            "  inner +2 -1",
            "    step 2, Code, +2 -1",
            "      x.rs changed +2 -1",
            "  (root) +0 -0",
        ]
    );
}

#[test]
fn the_touched_packages_of_a_folder_go_by_their_text() {
    let packages = [("a/c", "1"), ("a/b", "3"), ("a/b-2", "2")];
    let files = [
        changed("a/c/x.md"),
        changed("a/b/x.rs"),
        changed("a/b-2/x.rs"),
    ];
    let list = PullRequest::of(&packages, &files).touched().unwrap();
    let names: Vec<_> = list.folders[0]
        .touched
        .iter()
        .map(|p| name(&p.name))
        .collect();
    assert_eq!(names, ["b [3]", "b-2 [2]", "c [1]"]);
}

#[test]
fn the_name_of_the_manifest_is_the_one_of_the_head() {
    let files = [changed("a/x.rs")];
    let list = PullRequest::new(&[("a", "old")], &[("a", "new")], &files);
    assert_eq!(list.told()[1], "  a [new] +2 -1");
    // As the folder has it, it isn't another one.
    let list = PullRequest::new(&[("a", "old")], &[("a", "a")], &files);
    assert_eq!(list.told()[1], "  a +2 -1");
    // Any difference makes it another one.
    let list = PullRequest::of(&[("a", "A")], &files);
    assert_eq!(list.told()[1], "  a [A] +2 -1");
}

#[test]
fn the_path_within_a_package_starts_after_its_folder_also_if_that_name_comes_again() {
    let file = changed("web/src/web/x.rs");
    let told = PullRequest::of(&[("web", "web")], &[file]).told();
    assert_eq!(told[3], "      src/web/x.rs changed +2 -1");
}

#[test]
fn functions_stand_in_the_order_of_the_diff_and_those_without_a_line_last() {
    // Five lines are new at the top, so `gone` had line 10 of the base and stands below `stays`,
    // which has line 12 of the head. `old` has another name and the same text.
    let hunks = [
        (None, Some((1, 5))),
        (Some((7, 7)), Some((12, 12))),
        (Some((10, 10)), None),
    ];
    let file = changed_at("a.rs", &hunks).with(
        &[("old", 1, 2), ("stays", 7, 7), ("gone", 10, 10)],
        &[("new", 6, 7), ("stays", 12, 12)],
    );
    let pull = PullRequest::of(&[], &[file]);
    assert_eq!(
        pull.told()[2..],
        [
            "      a.rs changed +6 -2",
            "        stays Body +1 -1",
            "        gone Removed +0 -1",
            "        old Removed +0 -0",
            "        new Added +0 -0",
        ]
    );
}

#[test]
fn a_file_and_a_function_have_the_ids_of_the_diff_also_one_removed_from_a_renamed_file() {
    let hunks = [(Some((3, 3)), None), (Some((7, 7)), Some((6, 6)))];
    let file = moved("a/was.rs", "a/is.rs", &hunks)
        .with(&[("gone", 3, 3), ("stays", 7, 7)], &[("stays", 6, 6)]);
    let list = PullRequest::of(&[("a", "a")], &[file]).touched().unwrap();
    let file = &list.folders[0].touched[0].steps[0].files[0];
    assert_eq!(file.path, path("a/is.rs"));
    assert_eq!(file.id, BlockId::file(&path("a/is.rs")));
    let ids: Vec<_> = file.functions.iter().map(|one| one.id.clone()).collect();
    let id = |name| BlockId::function(&path("a/is.rs"), &QualifiedName::new(name).unwrap());
    assert_eq!(ids, [id("gone"), id("stays")]);
    // Its own id is of the base, as ever.
    assert_eq!(file.functions[0].change.id().path, path("a/was.rs"));
}
