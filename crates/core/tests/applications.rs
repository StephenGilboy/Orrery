//! Which Packages stand together on the first level of the zoom, and what each group is called.
#![cfg(test)]

use std::collections::BTreeSet;

use core_rules::model::{
    GroupId, GroupKind, Package, PackageGroup, PackageKind, PackageRoot, Packages, RepoPath,
    group_packages,
};
use proptest::prelude::*;

/// Folder and name of an npm Package.
type Row<'a> = (&'a str, &'a str);

/// A group as text: its id, its kind, the name it shows and the folders of its Packages. The
/// root's folder is an empty text.
#[derive(Debug, Clone, PartialEq, Eq)]
struct Group {
    id: String,
    kind: GroupKind,
    name: String,
    folders: Vec<String>,
}

fn group(id: &str, kind: GroupKind, name: &str, folders: &[&str]) -> Group {
    Group {
        id: id.to_owned(),
        kind,
        name: name.to_owned(),
        folders: folders.iter().map(|&folder| folder.to_owned()).collect(),
    }
}

fn application(id: &str, name: &str, folders: &[&str]) -> Group {
    group(
        &format!("named {id}"),
        GroupKind::Application,
        name,
        folders,
    )
}

fn library(id: &str, name: &str, folders: &[&str]) -> Group {
    group(&format!("named {id}"), GroupKind::Library, name, folders)
}

fn alone(folder: &str, name: &str) -> Group {
    group(
        &format!("alone {folder}"),
        GroupKind::Alone,
        name,
        &[folder],
    )
}

fn shared(folders: &[&str]) -> Group {
    group("shared", GroupKind::Shared, "Shared packages", folders)
}

fn root() -> Group {
    group("root", GroupKind::Root, "(root)", &[""])
}

fn package(folder: &str, name: &str, kind: PackageKind) -> Package {
    Package::new(RepoPath::new(folder).unwrap(), name, kind).unwrap()
}

fn npm(rows: &[Row<'_>]) -> Packages {
    let members = rows
        .iter()
        .map(|(folder, name)| package(folder, name, PackageKind::Npm));
    Packages::new(members.collect()).unwrap()
}

fn id_text(id: &GroupId) -> String {
    match id {
        GroupId::Named(name) => format!("named {name}"),
        GroupId::Alone(folder) => format!("alone {folder}"),
        GroupId::Shared => "shared".to_owned(),
        GroupId::Root => "root".to_owned(),
    }
}

fn as_text(groups: &[PackageGroup]) -> Vec<Group> {
    let folders = |group: &PackageGroup| {
        let roots = group.packages().iter().map(|p| p.root().to_string());
        roots.collect()
    };
    let text = |group: &PackageGroup| Group {
        id: id_text(group.id()),
        kind: group.kind(),
        name: group.name().to_owned(),
        folders: folders(group),
    };
    groups.iter().map(text).collect()
}

fn groups(base: &[Row<'_>], head: &[Row<'_>]) -> Vec<Group> {
    as_text(&group_packages(&npm(base), &npm(head)))
}

/// The groups of a Pull request that leaves the Packages as they are.
fn groups_of(rows: &[Row<'_>]) -> Vec<Group> {
    groups(rows, rows)
}

mod polyphony {
    use super::*;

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

    const NPM: [Row<'_>; 23] = [
        ("edge/packages/a11y-testkit", "@polyphony/a11y-testkit"),
        ("edge/packages/access-gate", "@polyphony/access-gate"),
        ("edge/packages/antiphon", "@polyphony/antiphon"),
        ("edge/packages/backup", "@polyphony/backup"),
        ("edge/packages/counterpoint", "@polyphony/counterpoint"),
        ("edge/packages/fugue", "@polyphony/fugue"),
        ("edge/packages/logging", "@polyphony/logging"),
        ("edge/packages/motif", "@polyphony/motif"),
        ("edge/packages/repertoire", "@polyphony/repertoire"),
        ("edge/packages/site-shell", "@polyphony/site-shell"),
        ("edge/packages/testkit", "@polyphony/testkit"),
        ("edge/packages/tonic", "@polyphony/tonic"),
        ("edge/packages/wasm-runtime", "@polyphony/wasm-runtime"),
        ("edge/workers/backup", "@polyphony/backup-worker"),
        ("edge/workers/cadence", "@polyphony/cadence"),
        ("edge/workers/fermata", "@polyphony/fermata"),
        ("edge/workers/mail-capture", "@polyphony/mail-capture"),
        ("edge/workers/motif-antiphon", "@polyphony/motif-antiphon"),
        ("edge/workers/motif-echo", "@polyphony/motif-echo"),
        ("edge/workers/motif-fugue", "@polyphony/motif-fugue"),
        (
            "edge/workers/motif-repertoire",
            "@polyphony/motif-repertoire",
        ),
        ("edge/workers/motif-tonic", "@polyphony/motif-tonic"),
        ("edge/workers/overture", "@polyphony/overture"),
    ];

    #[test]
    fn the_34_packages_of_polyphony_stand_in_its_fourteen_cubes() {
        let crates = CRATES.iter().map(|name| {
            let folder = format!("crates/{name}");
            package(&folder, name, PackageKind::Crate)
        });
        let npm = NPM
            .iter()
            .map(|(folder, name)| package(folder, name, PackageKind::Npm));
        let members: Vec<Package> = crates.chain(npm).collect();
        assert_eq!(members.len(), 34);
        let packages = Packages::new(members).unwrap();

        let expected = vec![
            application(
                "antiphon",
                "Antiphon",
                &[
                    "crates/antiphon-core",
                    "crates/antiphon-wasm",
                    "edge/packages/antiphon",
                    "edge/workers/motif-antiphon",
                ],
            ),
            library(
                "arpeggio",
                "Arpeggio",
                &["crates/arpeggio-core", "crates/arpeggio-wasm"],
            ),
            application(
                "backup",
                "Backup",
                &["edge/packages/backup", "edge/workers/backup"],
            ),
            application("cadence", "Cadence", &["edge/workers/cadence"]),
            library(
                "counterpoint",
                "Counterpoint",
                &[
                    "crates/counterpoint",
                    "crates/counterpoint-wasm",
                    "edge/packages/counterpoint",
                ],
            ),
            application("echo", "Echo", &["edge/workers/motif-echo"]),
            application("fermata", "Fermata", &["edge/workers/fermata"]),
            application(
                "fugue",
                "Fugue",
                &[
                    "crates/fugue-core",
                    "crates/fugue-wasm",
                    "edge/packages/fugue",
                    "edge/workers/motif-fugue",
                ],
            ),
            application(
                "mail-capture",
                "Mail capture",
                &["edge/workers/mail-capture"],
            ),
            application("overture", "Overture", &["edge/workers/overture"]),
            application(
                "repertoire",
                "Repertoire",
                &[
                    "crates/repertoire-core",
                    "crates/repertoire-wasm",
                    "edge/packages/repertoire",
                    "edge/workers/motif-repertoire",
                ],
            ),
            application(
                "tonic",
                "Tonic",
                &["edge/packages/tonic", "edge/workers/motif-tonic"],
            ),
            shared(&[
                "crates/subject-id",
                "edge/packages/a11y-testkit",
                "edge/packages/access-gate",
                "edge/packages/logging",
                "edge/packages/motif",
                "edge/packages/site-shell",
                "edge/packages/testkit",
                "edge/packages/wasm-runtime",
            ]),
            root(),
        ];
        assert_eq!(as_text(&group_packages(&packages, &packages)), expected);
    }
}

mod names {
    use super::*;

    /// The id and the shown name of the Application whose one Worker has this name.
    fn worker(name: &str, kind: PackageKind) -> (String, String) {
        let packages = Packages::new(vec![package("workers/w", name, kind)]).unwrap();
        let found = as_text(&group_packages(&packages, &packages));
        let [application, last] = found.as_slice() else {
            panic!("{name}: {found:?}");
        };
        assert_eq!(application.kind, GroupKind::Application, "{name}");
        assert_eq!(last, &root(), "{name}");
        (application.id.clone(), application.name.clone())
    }

    #[test]
    fn a_scope_motif_and_one_ending_are_left_out_only_if_something_is_left() {
        for (name, short) in [
            ("motif", "motif"),
            ("core", "core"),
            ("-core", "-core"),
            ("-wasm", "-wasm"),
            ("-worker", "-worker"),
            ("motif-", "motif-"),
            ("@scope/", "@scope/"),
            ("@scope/x-wasm", "x"),
            ("x-core", "x"),
            ("x-worker", "x"),
            ("x-core-wasm", "x-core"),
            ("x-wasm-core", "x-wasm"),
            ("x-core-worker", "x-core"),
            ("x-worker-core", "x-worker"),
            ("x-core-core", "x-core"),
            ("motif-x", "x"),
            ("motif-core", "core"),
            ("motif--core", "-core"),
            ("motif-motif-x", "motif-x"),
            ("@scope/motif-x-core", "x"),
            ("@scope/motif", "motif"),
            ("@scope/motif-", "motif-"),
            ("@scope/-core", "-core"),
            ("@a/b/c", "b/c"),
            ("@x", "@x"),
            ("a@b/c", "a@b/c"),
            ("a/x", "a/x"),
            ("motif-@a/x", "@a/x"),
            ("xcore", "xcore"),
            ("motifx", "motifx"),
            ("x-motif-y", "x-motif-y"),
            ("x-core-y", "x-core-y"),
            ("X-Core", "X-Core"),
            ("Motif-x", "Motif-x"),
            ("Fugue", "Fugue"),
            ("fugue", "fugue"),
            (" ", " "),
            ("é-core", "é"),
            ("motif-日本", "日本"),
            ("日", "日"),
        ] {
            let (id, _) = worker(name, PackageKind::Npm);
            assert_eq!(id, format!("named {short}"), "{name}");
        }
    }

    #[test]
    fn a_crate_has_no_scope() {
        assert_eq!(worker("@a/x-core", PackageKind::Crate).0, "named @a/x");
    }

    #[test]
    fn a_short_name_is_shown_with_spaces_and_a_capital_at_the_start() {
        for (name, shown) in [
            ("mail-capture", "Mail capture"),
            ("a-b-c", "A b c"),
            ("fugue", "Fugue"),
            ("Fugue", "Fugue"),
            ("x_y", "X_y"),
            ("mailCapture", "MailCapture"),
            ("-core", " core"),
            ("7z", "7z"),
            ("éa", "Éa"),
            ("ßa", "SSa"),
            ("日本", "日本"),
        ] {
            assert_eq!(worker(name, PackageKind::Npm).1, shown, "{name}");
        }
    }

    #[test]
    fn upper_and_lower_case_make_two_applications() {
        assert_eq!(
            groups_of(&[("workers/a", "fugue"), ("workers/b", "Fugue")]),
            [
                application("Fugue", "Fugue", &["workers/b"]),
                application("fugue", "Fugue", &["workers/a"]),
                root(),
            ]
        );
    }
}

mod kinds {
    use super::*;

    /// The kind of the group of this Package, beside an Application that is always there.
    fn kind_of(folder: &str, name: &str) -> GroupKind {
        let found = groups_of(&[(folder, name), ("workers/always", "always")]);
        let holds = |group: &&Group| group.folders.iter().any(|f| f == folder);
        found.iter().find(holds).unwrap().kind
    }

    #[test]
    fn a_library_has_a_package_with_core_or_wasm_left_out() {
        for (name, kind) in [
            ("x-core", GroupKind::Library),
            ("x-wasm", GroupKind::Library),
            ("x-core-wasm", GroupKind::Library),
            ("@s/motif-x-core", GroupKind::Library),
            ("x-worker", GroupKind::Shared),
            ("motif-x", GroupKind::Shared),
            ("x", GroupKind::Shared),
            ("-core", GroupKind::Shared),
            ("-wasm", GroupKind::Shared),
            ("motif--core", GroupKind::Shared),
            ("x-core-worker", GroupKind::Shared),
            ("x-wasm-worker", GroupKind::Shared),
        ] {
            assert_eq!(kind_of("a", name), kind, "{name}");
        }
    }

    #[test]
    fn a_folder_called_workers_counts_only_directly_above_the_packages_own() {
        for (folder, kind) in [
            ("workers/x", GroupKind::Application),
            ("edge/workers/x", GroupKind::Application),
            ("workers/a/workers/x", GroupKind::Application),
            ("workers/a/x", GroupKind::Shared),
            ("edge/my-workers/x", GroupKind::Shared),
            ("edge/workers-old/x", GroupKind::Shared),
            ("edge/Workers/x", GroupKind::Shared),
            ("edge/worker/x", GroupKind::Shared),
            ("workers", GroupKind::Shared),
            ("edge/workers", GroupKind::Shared),
        ] {
            assert_eq!(kind_of(folder, "x"), kind, "{folder}");
        }
    }

    #[test]
    fn one_worker_makes_an_application_of_a_group_with_a_core() {
        for folder in ["a", "z"] {
            assert_eq!(
                groups_of(&[(folder, "x-core"), ("workers/x", "x")])[0].kind,
                GroupKind::Application
            );
        }
    }
}

mod few {
    use super::*;

    #[test]
    fn without_an_application_or_a_library_each_package_is_a_group_of_its_own() {
        // `x`, `@s/x` and `motif-x` have one short name, and still stand apart.
        assert_eq!(
            groups_of(&[
                ("d", "-core"),
                ("c", "x"),
                ("b", "@s/x"),
                ("a", "motif-x"),
                ("a-worker", "y-worker"),
            ]),
            [
                alone("a", "motif-x"),
                alone("a-worker", "y-worker"),
                alone("b", "@s/x"),
                alone("c", "x"),
                alone("d", "-core"),
                root(),
            ]
        );
    }

    #[test]
    fn with_no_package_but_the_root_there_is_the_root_alone() {
        assert_eq!(groups_of(&[]), [root()]);
    }

    #[test]
    fn if_no_package_is_left_there_are_no_shared_packages() {
        assert_eq!(
            groups_of(&[("c", "x-core")]),
            [library("x", "X", &["c"]), root()]
        );
    }
}

mod two_commits {
    use super::*;

    #[test]
    fn a_package_in_one_folder_of_both_goes_by_its_name_in_the_head() {
        assert_eq!(
            groups(
                &[("a", "x-core"), ("workers/y", "y")],
                &[("a", "y-core"), ("workers/y", "y")],
            ),
            [application("y", "Y", &["a", "workers/y"]), root()]
        );
    }

    #[test]
    fn a_core_that_the_head_renamed_makes_no_library() {
        assert_eq!(
            groups(&[("a", "x-core")], &[("a", "x")]),
            [alone("a", "x"), root()]
        );
    }

    #[test]
    fn a_package_in_both_has_the_kind_of_the_head() {
        let of = |kind| Packages::new(vec![package("a", "x", kind)]).unwrap();
        let found = group_packages(&of(PackageKind::Crate), &of(PackageKind::Npm));
        assert_eq!(
            found[0].packages(),
            [package("a", "x", PackageKind::Npm)].as_slice()
        );
    }

    #[test]
    fn a_package_that_only_the_base_has_is_in_a_group_too() {
        assert_eq!(
            groups(
                &[("a", "x-core"), ("b", "x"), ("c", "z")],
                &[("a", "x-core")]
            ),
            [library("x", "X", &["a", "b"]), shared(&["c"]), root()]
        );
    }

    #[test]
    fn a_worker_that_only_the_base_has_still_makes_an_application() {
        assert_eq!(
            groups(&[("workers/x", "x"), ("a", "x")], &[("a", "x")]),
            [application("x", "X", &["a", "workers/x"]), root()]
        );
    }

    #[test]
    fn a_package_that_moved_stands_in_one_group_from_both_folders() {
        assert_eq!(
            groups(&[("old", "x-core")], &[("new", "x-core")]),
            [library("x", "X", &["new", "old"]), root()]
        );
    }

    #[test]
    fn a_library_that_gets_a_worker_in_the_head_is_one_application() {
        assert_eq!(
            groups(
                &[("a", "x-core"), ("b", "x-wasm")],
                &[("a", "x-core"), ("b", "x-wasm"), ("workers/x", "motif-x")],
            ),
            [application("x", "X", &["a", "b", "workers/x"]), root()]
        );
    }
}

mod ids {
    use super::*;

    const CORE: Row<'_> = ("a", "x-core");
    const WASM: Row<'_> = ("b", "x-wasm");
    const PLAIN: Row<'_> = ("c", "x");
    const WORKER: Row<'_> = ("workers/x", "motif-x");

    #[test]
    fn a_group_keeps_its_id_while_it_is_an_application_or_a_library() {
        let same = group_packages(&npm(&[CORE]), &npm(&[CORE]))[0].id().clone();
        for rows in [
            vec![CORE, WASM],
            vec![WASM],
            vec![WASM, PLAIN],
            vec![CORE, WASM, PLAIN, WORKER],
            vec![PLAIN, WORKER],
            vec![WORKER],
        ] {
            assert_eq!(
                group_packages(&npm(&rows), &npm(&rows))[0].id(),
                &same,
                "{rows:?}"
            );
        }
    }

    #[test]
    fn what_has_no_worker_core_or_wasm_left_is_shared_or_alone() {
        let other = ("d", "y-core");
        assert_eq!(
            groups_of(&[PLAIN, other]),
            [library("y", "Y", &["d"]), shared(&["c"]), root()]
        );
        assert_eq!(groups_of(&[PLAIN]), [alone("c", "x"), root()]);
    }

    #[test]
    fn no_name_of_a_package_makes_one_group_look_like_another() {
        let names = ["shared", "Shared packages", "(root)", "root"];
        let rows: Vec<Row<'_>> = ["a", "b", "c", "d"].into_iter().zip(names).collect();
        assert_eq!(
            groups_of(&rows),
            [
                alone("a", "shared"),
                alone("b", "Shared packages"),
                alone("c", "(root)"),
                alone("d", "root"),
                root(),
            ]
        );

        let workers: Vec<Row<'_>> = ["workers/a", "workers/b", "workers/c", "workers/d"]
            .into_iter()
            .zip(names)
            .chain([("e", "rest")])
            .collect();
        assert_eq!(
            groups_of(&workers),
            [
                application("(root)", "(root)", &["workers/c"]),
                application("Shared packages", "Shared packages", &["workers/b"]),
                application("root", "Root", &["workers/d"]),
                application("shared", "Shared", &["workers/a"]),
                shared(&["e"]),
                root(),
            ]
        );
    }

    #[test]
    fn a_package_alone_and_an_application_called_like_its_folder_have_two_ids() {
        let alone = group_packages(&npm(&[("x", "x")]), &npm(&[]));
        let named = group_packages(&npm(&[("workers/x", "x")]), &npm(&[]));
        assert_ne!(alone[0].id(), named[0].id());
    }
}

mod generated {
    use super::*;

    /// A few folders and name parts, so that Packages often share a folder or a short name.
    fn rows() -> impl Strategy<Value = Vec<(String, String, bool)>> {
        let folder = prop::sample::select(vec![
            "a",
            "a-b",
            "a/b",
            "b",
            "c/d",
            "workers",
            "workers/x",
            "e/workers/x",
            "e/workers/y",
            "workers/x/y",
        ]);
        let start = prop::sample::select(vec!["", "@s/", "motif-", "@s/motif-", "@t/"]);
        let stem = prop::sample::select(vec!["x", "X", "y", "shared", "x-y"]);
        let end = prop::sample::select(vec!["", "", "", "-core", "-wasm", "-worker"]);
        // Most sets have few endings, so that groups of one Package alone come up as well.
        let row = (folder, start, stem, end, any::<bool>()).prop_map(
            |(folder, start, stem, end, is_crate)| {
                (folder.to_owned(), format!("{start}{stem}{end}"), is_crate)
            },
        );
        prop::collection::vec(row, 0..8).prop_map(|mut rows| {
            let mut seen = BTreeSet::new();
            rows.retain(|(folder, _, _)| seen.insert(folder.clone()));
            rows
        })
    }

    fn members(rows: &[(String, String, bool)]) -> Vec<Package> {
        let kind = |is_crate| match is_crate {
            true => PackageKind::Crate,
            false => PackageKind::Npm,
        };
        rows.iter()
            .map(|(folder, name, is_crate)| package(folder, name, kind(*is_crate)))
            .collect()
    }

    /// The short name, worked out a second way: by splitting the name into its parts. It holds
    /// for the names above, not for every name.
    fn short(package: &Package) -> (String, bool) {
        let name = package.name();
        let scoped = package.kind() == PackageKind::Npm && name.starts_with('@');
        let name = if scoped { &name[3..] } else { name };
        let mut parts: Vec<&str> = name.split('-').collect();
        if parts[0] == "motif" {
            parts.remove(0);
        }
        let ending = *parts.last().unwrap();
        if ["core", "wasm", "worker"].contains(&ending) {
            parts.pop();
        }
        (parts.join("-"), ending == "core" || ending == "wasm")
    }

    fn is_worker(package: &Package) -> bool {
        ["workers/x", "e/workers/x", "e/workers/y"].contains(&package.root().to_string().as_str())
    }

    /// What D-124 says about one Package, looked at beside all the others.
    fn slow_id(package: &Package, all: &[Package]) -> String {
        if package.root() == &PackageRoot::Repository {
            return "root".to_owned();
        }
        let is_named = |one: &Package| {
            let friends = all.iter().filter(|other| {
                other.root() != &PackageRoot::Repository && short(other).0 == short(one).0
            });
            friends.into_iter().any(|f| is_worker(f) || short(f).1)
        };
        let folders = || all.iter().filter(|p| p.root() != &PackageRoot::Repository);
        if is_named(package) {
            format!("named {}", short(package).0)
        } else if folders().any(is_named) {
            "shared".to_owned()
        } else {
            format!("alone {}", package.root())
        }
    }

    proptest! {
        #[test]
        fn every_package_of_either_commit_is_in_the_one_group_the_rule_gives_it(
            base in rows(),
            head in rows(),
        ) {
            let base = Packages::new(members(&base)).unwrap();
            let head = Packages::new(members(&head)).unwrap();
            let of_the_head: BTreeSet<_> = head.iter().map(|p| p.root().clone()).collect();
            let only_base = base.iter().filter(|p| !of_the_head.contains(p.root()));
            let mut all: Vec<Package> = head.iter().chain(only_base).cloned().collect();
            all.sort_by_key(|package| package.root().clone());

            let found = group_packages(&base, &head);
            let mut pairs = vec![];
            for group in &found {
                prop_assert!(!group.packages().is_empty());
                let roots = group.packages().iter().map(Package::root);
                prop_assert!(roots.is_sorted());
                for package in group.packages() {
                    pairs.push((package.clone(), id_text(group.id())));
                }
                let has_worker = group.packages().iter().any(is_worker);
                let kind = match group.id() {
                    GroupId::Named(_) if has_worker => GroupKind::Application,
                    GroupId::Named(_) => GroupKind::Library,
                    GroupId::Alone(_) => GroupKind::Alone,
                    GroupId::Shared => GroupKind::Shared,
                    GroupId::Root => GroupKind::Root,
                };
                prop_assert_eq!(group.kind(), kind);
            }
            pairs.sort_by_key(|(package, _)| package.root().clone());
            let expected: Vec<_> = all
                .iter()
                .map(|package| (package.clone(), slow_id(package, &all)))
                .collect();
            prop_assert_eq!(pairs, expected);

            // Named or alone, then shared, then the root, and within the first by their text.
            let place = |group: &PackageGroup| match group.id() {
                GroupId::Named(name) => (0, name.as_str().to_owned()),
                GroupId::Alone(folder) => (0, folder.to_string()),
                GroupId::Shared => (1, String::new()),
                GroupId::Root => (2, String::new()),
            };
            let places: Vec<_> = found.iter().map(place).collect();
            prop_assert!(places.windows(2).all(|pair| pair[0] < pair[1]), "{:?}", places);
        }

        #[test]
        fn the_order_the_packages_came_in_changes_nothing(
            (rows, shuffled) in rows().prop_flat_map(|rows| {
                (Just(rows.clone()), Just(rows).prop_shuffle())
            }),
        ) {
            let one = Packages::new(members(&rows)).unwrap();
            let other = Packages::new(members(&shuffled)).unwrap();
            prop_assert_eq!(group_packages(&one, &one), group_packages(&other, &other));
        }
    }
}
