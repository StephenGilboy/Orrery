//! The Packages of a Commit, from its manifests.
//!
//! A Commit is written as its manifests: a path and a text each. What is found is written as one
//! line for each Package but the root (its folder, its kind and its name), and one for each problem
//! (its place, its count and what it is).
#![cfg(test)]

use std::collections::BTreeMap;

use core_rules::model::{Package, PackageKind, RepoPath};
use index::packages::{FoundPackages, find_packages, is_manifest};
use proptest::prelude::*;

type Manifests = BTreeMap<RepoPath, Option<Vec<u8>>>;

fn path(text: &str) -> RepoPath {
    RepoPath::new(text).unwrap()
}

fn commit<T: AsRef<[u8]>>(files: &[(&str, T)]) -> Manifests {
    let files = files.iter();
    files
        .map(|(at, text)| (path(at), Some(text.as_ref().to_vec())))
        .collect()
}

fn find(manifests: &Manifests) -> FoundPackages {
    let found = find_packages(manifests).unwrap();
    let first = found.packages.iter().next().map(Package::kind);
    assert_eq!(first, Some(PackageKind::Root));
    found
}

fn packages(found: &FoundPackages) -> Vec<String> {
    let members = found.packages.iter().skip(1);
    members
        .map(|p| format!("{} {:?} {}", p.root(), p.kind(), p.name()))
        .collect()
}

fn problems(found: &FoundPackages) -> Vec<String> {
    let problems = found.problems.iter();
    problems
        .map(|p| format!("{} {}x {}", p.place, p.count, p.what))
        .collect()
}

/// Finds the Packages of the files, and compares them and the problems with these lines.
#[track_caller]
fn check<T: AsRef<[u8]>>(files: &[(&str, T)], expected: &[&str], problem: &[&str]) {
    let found = find(&commit(files));
    assert_eq!(packages(&found), expected);
    assert_eq!(problems(&found), problem);
}

fn a_crate(name: &str) -> String {
    format!("[package]\nname = \"{name}\"\n")
}

fn cargo_workspace(members: &str) -> String {
    format!("[workspace]\nmembers = [{members}]\n")
}

/// The crates `crates/a`, `crates/b` and `tool` below a workspace file with these members.
#[track_caller]
fn check_members(members: &str, expected: &[&str], problem: &[&str]) {
    let files = [
        ("Cargo.toml", cargo_workspace(members)),
        ("crates/a/Cargo.toml", a_crate("a")),
        ("crates/b/Cargo.toml", a_crate("b")),
        ("tool/Cargo.toml", a_crate("tool")),
    ];
    check(&files, expected, problem);
}

const BOTH: &[&str] = &["crates/a Crate a", "crates/b Crate b"];

mod cargo {
    use super::*;

    #[test]
    fn given_no_manifest_when_packages_are_found_then_there_is_the_root_and_no_problem() {
        check::<&str>(&[], &[], &[]);
    }

    #[test]
    fn the_members_of_a_workspace_are_crates_named_from_their_manifest() {
        check_members(r#""crates/*""#, BOTH, &[]);
        check_members(
            r#""tool", "crates/b""#,
            &["crates/b Crate b", "tool Crate tool"],
            &[],
        );
        // One that is named twice is one Package.
        check_members(r#""crates/a", "crates/*", "./crates/*""#, BOTH, &[]);
    }

    #[test]
    fn a_file_is_in_the_crate_whose_folder_holds_it() {
        let found = find(&commit(&[
            ("Cargo.toml", cargo_workspace(r#""crates/*""#)),
            ("crates/a/Cargo.toml", a_crate("a")),
            ("crates/a/tests/data/Cargo.toml", a_crate("data")),
        ]));
        for (file, package) in [
            ("README.md", "(root)"),
            ("Cargo.toml", "(root)"),
            ("crates/a/src/lib.rs", "a"),
            // No workspace lists it, so it is no Package.
            ("crates/a/tests/data/Cargo.toml", "a"),
        ] {
            assert_eq!(found.packages.of(&path(file)).name(), package, "{file}");
        }
    }

    #[test]
    fn a_workspace_with_no_members_adds_no_package() {
        for workspace in [
            "[workspace]",
            "[workspace]\nmembers = []",
            "[workspace.package]\nedition = \"2024\"",
            "workspace = {}",
            "[package]\nname = \"alone\"",
            "",
        ] {
            let files = [
                ("Cargo.toml", workspace.to_owned()),
                ("a/Cargo.toml", a_crate("a")),
                // A second workspace, not at the root.
                ("spike/Cargo.toml", format!("{workspace}\n")),
            ];
            check(&files, &[], &[]);
        }
    }

    #[test]
    fn a_workspace_file_makes_no_package_of_its_own_folder() {
        for own in [".", "./", "./."] {
            let text = cargo_workspace(&format!("\"{own}\", \"a\"")) + &a_crate("own");
            let files = [("sub/Cargo.toml", text), ("sub/a/Cargo.toml", a_crate("a"))];
            check(&files, &["sub/a Crate a"], &[]);
        }
    }

    #[test]
    fn a_workspace_file_s_folder_is_a_package_if_another_workspace_lists_it() {
        let inner = cargo_workspace(r#""b""#);
        let files = |inner: String| {
            [
                ("Cargo.toml", cargo_workspace(r#""a""#)),
                ("a/Cargo.toml", inner),
                ("a/b/Cargo.toml", a_crate("b")),
            ]
        };
        check(
            &files(inner.clone() + &a_crate("a")),
            &["a Crate a", "a/b Crate b"],
            &[],
        );
        check(
            &files(inner),
            &["a/b Crate b"],
            &["a/Cargo.toml 1x it gives its Package no name"],
        );
    }

    #[test]
    fn a_pattern_starts_from_the_folder_of_its_workspace_file() {
        let files = [
            ("sub/Cargo.toml", cargo_workspace(r#""crates/*""#)),
            ("crates/a/Cargo.toml", a_crate("not this one")),
            ("sub/crates/a/Cargo.toml", a_crate("this one")),
        ];
        check(&files, &["sub/crates/a Crate this one"], &[]);
    }

    #[test]
    fn dir_star_is_every_folder_directly_in_it() {
        let files = [
            ("Cargo.toml", cargo_workspace(r#""crates/*""#)),
            ("crates/Cargo.toml", a_crate("the folder itself")),
            ("crates/a/Cargo.toml", a_crate("a")),
            ("crates/a/b/Cargo.toml", a_crate("deeper")),
            ("crates/c/d/Cargo.toml", a_crate("deeper too")),
            ("cratesx/a/Cargo.toml", a_crate("a longer name")),
            ("x/crates/a/Cargo.toml", a_crate("elsewhere")),
        ];
        check(&files, &["crates/a Crate a"], &[]);
    }

    #[test]
    fn a_pattern_may_be_spelt_in_more_than_one_way() {
        for all in [
            "crates/*",
            "./crates/*",
            "crates/*/",
            "crates//*",
            "crates/./*",
        ] {
            check_members(&format!("\"{all}\""), BOTH, &[]);
        }
        for one in ["tool", "./tool", "tool/", ".//tool/."] {
            check_members(&format!("\"{one}\""), &["tool Crate tool"], &[]);
        }
        // Every folder beside the workspace file.
        for beside in ["*", "./*"] {
            check_members(&format!("\"{beside}\""), &["tool Crate tool"], &[]);
        }
    }

    #[test]
    fn any_other_pattern_is_a_problem_and_the_other_packages_are_found() {
        for other in [
            "crates/**",
            "**",
            "crates/a*",
            "crates/*/x",
            "*/a",
            "crates/?",
            "crates/[ab]",
            "crates/]",
            "crates/[",
            "crates/{a",
            "crates/b}",
            "crates/(a",
            "crates/b)",
            "!crates/a",
            "crates/a|b",
            r"crates\\a",
            "",
            "crates/\\u0000",
        ] {
            let seen = other.replace(r"\\", r"\").replace(r"\u0000", r"\0");
            let seen = seen.replace(r"crates\a", r"crates\\a");
            check_members(
                &format!("\"{other}\", \"crates/*\""),
                BOTH,
                &[&format!(
                    "Cargo.toml 1x a member pattern is neither a path nor dir/*, the first: \"{seen}\""
                )],
            );
        }
    }

    #[test]
    fn a_problem_that_comes_again_is_counted_and_names_the_first() {
        check_members(
            r#""z/**", "gone", "a?", "crates/*", "/x", "also-gone", "z/**", "gone", "tool", "crates/*""#,
            &["crates/a Crate a", "crates/b Crate b", "tool Crate tool"],
            &[
                "Cargo.toml 2x a listed member has no manifest, the first: \"gone\"",
                "Cargo.toml 1x a member pattern is absolute, the first: \"/x\"",
                "Cargo.toml 3x a member pattern is neither a path nor dir/*, the first: \"z/**\"",
            ],
        );
    }

    #[test]
    fn an_exclude_list_is_a_problem_and_what_it_names_is_still_a_package() {
        for (exclude, count) in [
            (r#"["crates/a"]"#, 1),
            (r#"["crates/a", "x"]"#, 2),
            (r#""crates/a""#, 1),
        ] {
            let members = format!("\"crates/*\"]\nexclude = {exclude}\ndefault-members = [");
            let problem = format!("Cargo.toml {count}x its exclude list is not looked at");
            check_members(&members, BOTH, &[&problem]);
        }
        check_members("\"crates/*\"]\nexclude = [", BOTH, &[]);
    }

    #[test]
    fn a_folder_without_a_manifest_is_a_problem_only_if_it_is_named() {
        let files = [
            (
                "Cargo.toml",
                cargo_workspace(r#""a/*", "empty/*", "gone/x""#),
            ),
            ("a/b/Cargo.toml", a_crate("b")),
            // Not a manifest of Cargo's, so the folder is passed over.
            ("a/web/package.json", "{\"name\": \"web\"}".to_owned()),
            ("a/c/cargo.toml", a_crate("c")),
        ];
        check(
            &files,
            &["a/b Crate b"],
            &["Cargo.toml 1x a listed member has no manifest, the first: \"gone/x\""],
        );
    }

    #[test]
    fn a_manifest_that_does_not_parse_is_a_problem_and_the_other_packages_are_found() {
        for broken in [
            &b"[package"[..],
            b"[package]\nname = \"a\"\nname = \"b\"",
            b"[package]\nname = \"a\"\nnonsense",
            b"[package]\nname = \"\xff\"",
            b"\0",
        ] {
            let workspace = cargo_workspace(r#""crates/*""#);
            let b = a_crate("b");
            let files = [
                ("Cargo.toml", workspace.as_bytes()),
                ("crates/a/Cargo.toml", broken),
                ("crates/b/Cargo.toml", b.as_bytes()),
                // It could have been a workspace file.
                ("elsewhere/Cargo.toml", broken),
            ];
            check(
                &files,
                &["crates/b Crate b"],
                &[
                    "crates/a/Cargo.toml 1x it does not parse",
                    "elsewhere/Cargo.toml 1x it does not parse",
                ],
            );
        }
    }

    #[test]
    fn a_manifest_that_was_not_read_is_a_problem() {
        let mut files = commit(&[
            ("Cargo.toml", cargo_workspace(r#""a", "b""#)),
            ("b/Cargo.toml", a_crate("b")),
        ]);
        files.insert(path("a/Cargo.toml"), None);
        let found = find(&files);
        assert_eq!(packages(&found), ["b Crate b"]);
        assert_eq!(problems(&found), ["a/Cargo.toml 1x it was not read"]);
    }

    #[test]
    fn a_member_without_a_name_is_a_problem_and_no_package() {
        for unnamed in [
            "",
            "[package]\n",
            "[package]\nname = \"\"",
            "[package]\nname = 5",
            "[package]\nname.workspace = true",
            "package = \"a\"",
            "name = \"a\"",
        ] {
            let files = [
                ("Cargo.toml", cargo_workspace(r#""*""#)),
                ("a/Cargo.toml", unnamed.to_owned()),
                ("b/Cargo.toml", a_crate("b")),
                // Nobody lists it, so it needs no name.
                ("x/y/Cargo.toml", unnamed.to_owned()),
            ];
            let problem = "a/Cargo.toml 1x it gives its Package no name";
            check(&files, &["b Crate b"], &[problem]);
        }
    }

    #[test]
    fn a_name_of_more_than_1000_bytes_is_a_problem() {
        let named = |name: &str| {
            find(&commit(&[
                ("Cargo.toml", cargo_workspace(r#""a""#)),
                ("a/Cargo.toml", a_crate(name)),
            ]))
        };
        let longest = "ä".repeat(500);
        let found = named(&longest);
        assert_eq!(packages(&found), [format!("a Crate {longest}")]);
        assert_eq!(problems(&found), [""; 0]);
        let found = named(&format!("{longest}b"));
        assert_eq!(packages(&found), [""; 0]);
        let problem = "a/Cargo.toml 1x the name of its Package is over 1000 bytes long";
        assert_eq!(problems(&found), [problem]);
    }

    #[test]
    fn members_that_are_no_list_and_entries_that_are_no_text_are_problems() {
        let a = ("a/Cargo.toml", a_crate("a"));
        for workspace in [
            "[workspace]\nmembers = \"a\"",
            "[workspace.members]\na = 1",
            "workspace = 1",
            "[[workspace]]\nmembers = [\"a\"]",
        ] {
            let files = [("Cargo.toml", workspace.to_owned()), a.clone()];
            check(&files, &[], &["Cargo.toml 1x its members are not a list"]);
        }
        let mixed = cargo_workspace(r#"5, "a", ["a"], { a = "a" }"#);
        check(
            &[("Cargo.toml", mixed), a],
            &["a Crate a"],
            &["Cargo.toml 3x a listed member is not a text"],
        );
    }

    #[test]
    fn a_byte_order_mark_does_not_matter() {
        let marked = |text: String| format!("\u{feff}{text}");
        let files = [
            ("Cargo.toml", marked(cargo_workspace(r#""a""#))),
            ("a/Cargo.toml", marked(a_crate("a"))),
        ];
        check(&files, &["a Crate a"], &[]);
    }

    #[test]
    fn problems_come_by_place() {
        let files = [
            ("a/Cargo.toml", cargo_workspace(r#""gone""#)),
            ("b/Cargo.toml", "[".to_owned()),
            // Its words come after those of the others.
            ("0/Cargo.toml", "[".to_owned()),
            ("Cargo.toml", cargo_workspace(r#""gone""#)),
        ];
        let found = find(&commit(&files));
        let places: Vec<_> = found.problems.iter().map(|p| p.place.as_str()).collect();
        assert_eq!(
            places,
            ["0/Cargo.toml", "Cargo.toml", "a/Cargo.toml", "b/Cargo.toml"]
        );
    }

    #[test]
    fn a_manifest_is_told_by_its_file_name() {
        for (at, expected) in [
            ("Cargo.toml", true),
            ("a/b/Cargo.toml", true),
            ("Cargo.toml/a", false),
            ("cargo.toml", false),
            ("a/xCargo.toml", false),
            ("Cargo.toml.orig", false),
            ("Cargo.lock", false),
        ] {
            assert_eq!(is_manifest(&path(at)), expected, "{at}");
        }
        // A file of another name is passed over, whatever it holds.
        check(&[("a/Cargo.toml.orig", "[")], &[], &[]);
    }
}

/// Paths of a few folders, whose names sort on either side of a slash.
fn folders() -> impl Strategy<Value = String> {
    let name = prop::sample::select(vec!["a", "a-b", "a0", "b"]);
    proptest::collection::vec(name, 1..4).prop_map(|names| names.join("/"))
}

proptest! {
    #![proptest_config(ProptestConfig::with_cases(2_000))]

    /// Compared with a rule that joins every pattern with its workspace and looks at every folder.
    #[test]
    fn given_any_folders_and_workspaces_then_the_members_are_the_folders_named(
        crates in proptest::collection::btree_set(folders(), 0..12),
        workspaces in proptest::collection::btree_map(
            prop_oneof![Just(String::new()), folders()],
            proptest::collection::vec((prop_oneof![Just(String::new()), folders()], any::<bool>()), 0..4),
            0..4,
        ),
    ) {
        let join = |one: &str, other: &str| {
            let parts = [one, other].into_iter().filter(|part| !part.is_empty());
            parts.collect::<Vec<_>>().join("/")
        };
        let mut files: BTreeMap<String, String> =
            crates.iter().map(|folder| (folder.clone(), a_crate("x"))).collect();
        let mut named = std::collections::BTreeSet::new();
        for (workspace, patterns) in &workspaces {
            let texts = patterns.iter().map(|(folder, each)| {
                let pattern = join(folder, if *each { "*" } else { "" });
                format!("\"./{pattern}\"")
            });
            let text = cargo_workspace(&texts.collect::<Vec<_>>().join(","));
            files.entry(workspace.clone()).or_default().push_str(&text);
        }
        for (workspace, patterns) in &workspaces {
            for (folder, each) in patterns {
                let wanted = join(workspace, folder);
                named.extend(files.keys().filter(|held| {
                    let parent = held.rsplit_once('/').map_or("", |(parent, _)| parent);
                    let of = if *each { parent } else { held.as_str() };
                    !held.is_empty() && of == wanted && *held != workspace
                }));
            }
        }
        // Those that hold a workspace and no crate have no name.
        named.retain(|folder| crates.contains(folder.as_str()));
        let manifests = files.iter().map(|(folder, text)| {
            (path(&join(folder, "Cargo.toml")), Some(text.clone().into_bytes()))
        });
        let found = find(&manifests.collect());
        let members: Vec<_> = found.packages.iter().skip(1).map(|p| p.root().to_string()).collect();
        prop_assert_eq!(members, named.into_iter().cloned().collect::<Vec<_>>());
    }
}

mod security {
    use super::*;

    /// Finds Packages as a caller on a usual thread would. A stack that overflows ends the test run.
    fn find_on_a_usual_thread(manifests: &Manifests) -> FoundPackages {
        std::thread::scope(|scope| {
            let usual = std::thread::Builder::new().stack_size(2 << 20);
            let finding = usual.spawn_scoped(scope, || find(manifests));
            finding.unwrap().join().unwrap()
        })
    }

    #[test]
    fn given_a_crate_whose_build_script_writes_a_file_when_packages_are_found_then_it_does_not_run()
    {
        let folder = std::path::Path::new(env!("CARGO_TARGET_TMPDIR")).join("a-build-script");
        let marker = folder.join("marker");
        std::fs::create_dir_all(folder.join("a/src")).unwrap();
        let script = format!("fn main() {{ std::fs::write({marker:?}, \"\").unwrap(); }}");
        let workspace = cargo_workspace(r#""a""#);
        let member = "[package]\nname = \"a\"\nversion = \"0.0.0\"\nbuild = \"build.rs\"\n";
        for (at, text) in [
            ("Cargo.toml", workspace.as_str()),
            ("a/Cargo.toml", member),
            ("a/build.rs", &script),
            ("a/src/lib.rs", ""),
        ] {
            std::fs::write(folder.join(at), text).unwrap();
        }
        let read = |at| (at, std::fs::read(folder.join(at)).unwrap());
        let found = find(&commit(&[read("Cargo.toml"), read("a/Cargo.toml")]));
        let ran = marker.exists();
        std::fs::remove_dir_all(&folder).unwrap();
        assert_eq!(packages(&found), ["a Crate a"]);
        assert!(!ran);
    }

    #[test]
    fn given_a_pattern_that_is_absolute_when_packages_are_found_then_it_matches_nothing() {
        for (pattern, seen) in [
            ("/crates/a", "/crates/a"),
            ("/crates/*", "/crates/*"),
            ("//crates/*", "//crates/*"),
            ("/", "/"),
            ("/../crates/a", "/../crates/a"),
            (r"\\crates", r"\\crates"),
            (r"C:\\crates", r"C:\\crates"),
            ("c:/crates/*", "c:/crates/*"),
        ] {
            check_members(
                &format!("\"{pattern}\", \"tool\""),
                &["tool Crate tool"],
                &[&format!(
                    "Cargo.toml 1x a member pattern is absolute, the first: \"{seen}\""
                )],
            );
        }
        // Only a letter in front of a colon is a drive.
        check_members(
            "\"1:\"",
            &[],
            &["Cargo.toml 1x a listed member has no manifest, the first: \"1:\""],
        );
    }

    #[test]
    fn given_a_pattern_that_climbs_out_when_packages_are_found_then_it_matches_nothing() {
        for pattern in [
            "..",
            "../*",
            "../a",
            "x/../../a",
            "x/../y",
            "./..",
            "y/..",
            "../sub/y",
        ] {
            let files = [
                ("a/Cargo.toml", a_crate("a")),
                (
                    "sub/Cargo.toml",
                    cargo_workspace(&format!("\"{pattern}\", \"y\"")),
                ),
                ("sub/y/Cargo.toml", a_crate("y")),
                ("sub/a/Cargo.toml", a_crate("inner")),
            ];
            let problem = format!(
                "sub/Cargo.toml 1x a member pattern climbs out with .., the first: \"{pattern}\""
            );
            check(&files, &["sub/y Crate y"], &[&problem]);
        }
        // Two dots are part of these names.
        check_members(
            r#""..a", "b..""#,
            &[],
            &["Cargo.toml 2x a listed member has no manifest, the first: \"..a\""],
        );
    }

    #[test]
    fn given_odd_names_and_patterns_when_packages_are_found_then_only_the_problem_escapes_them() {
        let files = [
            ("Cargo.toml", cargo_workspace(r#""a", "x\"\n\u202e*""#)),
            ("a/Cargo.toml", a_crate(r#"q\"\n\u202e'; --"#)),
        ];
        let found = find(&commit(&files));
        assert_eq!(packages(&found), ["a Crate q\"\n\u{202e}'; --"]);
        assert_eq!(
            problems(&found),
            [concat!(
                "Cargo.toml 1x a member pattern is neither a path nor dir/*, the first: ",
                r#""x\"\n\u{202e}*""#
            )]
        );
    }

    #[test]
    fn given_a_long_pattern_when_packages_are_found_then_the_problem_holds_100_characters_of_it() {
        let what = |length: usize| {
            let members = format!("\"{}\"", "ä".repeat(length));
            let found = find(&commit(&[("Cargo.toml", cargo_workspace(&members))]));
            problems(&found).join("\n")
        };
        let start = "Cargo.toml 1x a listed member has no manifest, the first: ";
        let hundred = "ä".repeat(100);
        assert_eq!(what(100), format!("{start}\"{hundred}\""));
        assert_eq!(what(101), format!("{start}\"{hundred}…\""));
        // A cut one is escaped too.
        let turned = cargo_workspace(&format!("\"\u{202e}{hundred}\""));
        let found = find(&commit(&[("Cargo.toml", turned)]));
        let cut = "ä".repeat(99);
        let problem = format!("{start}\"\\u{{202e}}{cut}…\"");
        assert_eq!(problems(&found), [problem]);
    }

    #[test]
    fn given_2_mb_of_bad_patterns_when_packages_are_found_then_there_is_one_problem_a_reason() {
        let bad = r#""/a","..","?",5,"gone","#.repeat(80_000);
        let files = commit(&[("Cargo.toml", cargo_workspace(&bad))]);
        let found = find_on_a_usual_thread(&files);
        assert_eq!(
            problems(&found),
            [
                "Cargo.toml 1x a listed member has no manifest, the first: \"gone\"",
                "Cargo.toml 80000x a listed member is not a text",
                "Cargo.toml 80000x a member pattern climbs out with .., the first: \"..\"",
                "Cargo.toml 80000x a member pattern is absolute, the first: \"/a\"",
                "Cargo.toml 80000x a member pattern is neither a path nor dir/*, the first: \"?\"",
            ]
        );
    }

    /// The most memory this process has taken, where the system tells it as Linux does.
    fn most_memory_in_kb() -> Option<u64> {
        let status = std::fs::read_to_string("/proc/self/status").ok()?;
        let most = status.lines().find_map(|l| l.strip_prefix("VmHWM:"))?;
        most.trim().trim_end_matches(" kB").parse().ok()
    }

    #[test]
    fn given_many_patterns_far_down_when_packages_are_found_then_the_path_is_not_kept_for_each() {
        let folder = "deep/".repeat(20_000);
        let gone: String = (0..40_000).map(|i| format!("\"gone{i}\",")).collect();
        let workspace = cargo_workspace(&format!("{gone} \"a\", \"b/*\", \"*/c\""));
        let files = commit(&[
            (format!("{folder}Cargo.toml").as_str(), workspace),
            (&format!("{folder}a/Cargo.toml"), a_crate("a")),
            (&format!("{folder}b/c/Cargo.toml"), a_crate("c")),
        ]);
        let found = find_on_a_usual_thread(&files);
        let names: Vec<_> = found.packages.iter().map(Package::name).collect();
        assert_eq!(names, ["(root)", "a", "c"]);
        let counts: Vec<_> = found.problems.iter().map(|p| p.count.get()).collect();
        assert_eq!(counts, [40_000, 1]);
        // The path for each of them would be 4 GB.
        assert!(most_memory_in_kb().is_none_or(|most| most < 2_000_000));
    }

    /// Keys of 79 parts in 78 inline tables: `toml` allows both, and the table is over 6,000 deep.
    fn deep_value() -> String {
        let key = ["a"; 79].join(".");
        format!("{}1{}", format!("{{{key}=").repeat(78), "}".repeat(78))
    }

    #[test]
    fn given_a_deep_table_beside_the_members_when_packages_are_found_then_they_are_found() {
        let deep = deep_value();
        let key = ["a"; 79].join(".");
        // Each part of the header is a list and a table.
        let lists: String = (1..80)
            .map(|parts| format!("[[{}]]\n", vec!["h"; parts].join(".")))
            .collect();
        for text in [
            format!("x = {deep}\n{}", cargo_workspace(r#""a""#)),
            format!("{}x = {deep}\n", cargo_workspace(r#""a""#)),
            format!("{}[{key}]\n{key} = {deep}\n", cargo_workspace(r#""a""#)),
            format!("{}{lists}{key} = {deep}\n", cargo_workspace(r#""a""#)),
        ] {
            let files = commit(&[("Cargo.toml", text), ("a/Cargo.toml", a_crate("a"))]);
            let found = find_on_a_usual_thread(&files);
            assert_eq!(packages(&found), ["a Crate a"]);
            assert_eq!(problems(&found), [""; 0]);
        }
    }

    #[test]
    fn given_a_deep_table_as_a_member_or_a_name_when_packages_are_found_then_it_is_a_problem() {
        let deep = deep_value();
        let files = commit(&[
            (
                "Cargo.toml",
                cargo_workspace(&format!("{deep}, \"a\", \"b\"")),
            ),
            ("a/Cargo.toml", a_crate("a")),
            ("b/Cargo.toml", format!("[package]\nname = {deep}\n")),
        ]);
        let found = find_on_a_usual_thread(&files);
        assert_eq!(packages(&found), ["a Crate a"]);
        assert_eq!(
            problems(&found),
            [
                "Cargo.toml 1x a listed member is not a text",
                "b/Cargo.toml 1x it gives its Package no name",
            ]
        );
    }

    #[test]
    fn given_a_deep_table_and_a_mistake_when_packages_are_found_then_the_file_does_not_parse() {
        let deep = deep_value();
        for text in [
            // The crate lets go of the second value by itself.
            format!("x = 1\nx = {deep}\n"),
            format!("x = {deep}\nnonsense\n"),
            "x = ".to_owned() + &"[".repeat(2_000_000),
            "x = ".to_owned() + &"{a = ".repeat(400_000),
            "a.".repeat(1_000_000),
        ] {
            let found = find_on_a_usual_thread(&commit(&[("Cargo.toml", text)]));
            assert_eq!(problems(&found), ["Cargo.toml 1x it does not parse"]);
        }
    }

    /// Pieces that manifests are made of, some of them broken.
    fn pieces() -> impl Strategy<Value = String> {
        let piece = prop::sample::select(vec![
            "[workspace]",
            "[package]",
            "members",
            "exclude",
            "name",
            "=",
            "[",
            "]",
            "{",
            "}",
            "\"a\"",
            "\"*\"",
            "\"b/*\"",
            "\"..\"",
            "\"/\"",
            ",",
            ".",
            "\n",
            "\n",
            " ",
            "5",
            "a",
            "'",
        ]);
        proptest::collection::vec(piece, 0..40).prop_map(|pieces| pieces.concat())
    }

    proptest! {
        #![proptest_config(ProptestConfig::with_cases(3_000))]

        #[test]
        fn given_any_bytes_when_packages_are_found_then_nothing_panics(
            texts in proptest::collection::vec(
                prop_oneof![
                    proptest::collection::vec(any::<u8>(), 0..60),
                    pieces().prop_map(String::into_bytes),
                    pieces().prop_map(|rest| [b"[workspace]\nmembers = [", rest.as_bytes()].concat()),
                ],
                3,
            )
        ) {
            let places = ["Cargo.toml", "a/Cargo.toml", "b/a/Cargo.toml"];
            let files: Vec<_> = places.into_iter().zip(texts).collect();
            // It checks that the root is there.
            find(&commit(&files));
        }
    }
}
