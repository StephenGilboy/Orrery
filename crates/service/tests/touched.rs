//! What a Pull request touched, as the window gets it: the list, and the way between it, the diff
//! and the World.
#![cfg(test)]
#![cfg(feature = "fixtures")]

use std::collections::BTreeSet;
use std::fs;
use std::path::PathBuf;
use std::sync::Arc;
use std::sync::atomic::{AtomicU64, Ordering};

use git::fixtures::{Fixture, FixtureFile};
use git::repo::Repository;
use service::api::queries::{FileDiff, ReadError};
use service::api::{ChangedPart, Command, Extent, FunctionChange, RepoPath, Service, StepNumber};
use service::fixtures::PullRequestFixture;
use service::folder::DataFolder;
use service::touched::{BlockId, Kind, Presence, Touched, TouchedPackage};

/// A folder of the test's own, removed with it.
struct Folder(PathBuf);

impl Folder {
    fn new() -> Self {
        static NEXT: AtomicU64 = AtomicU64::new(0);
        loop {
            let name = format!("orrery-touched{}", NEXT.fetch_add(1, Ordering::Relaxed));
            let path = std::env::temp_dir().join(name);
            match fs::create_dir(&path) {
                // An earlier run that was stopped may have left this one.
                Err(error) if error.kind() == std::io::ErrorKind::AlreadyExists => {}
                made => {
                    made.unwrap();
                    return Self(path);
                }
            }
        }
    }

    /// Orrery with this Repository open.
    fn start(&self, repository: &Fixture) -> Service {
        let service = Service::new(DataFolder::at(&self.0).unwrap(), || ());
        service.open_repository(repository.folder()).unwrap();
        service
    }
}

impl Drop for Folder {
    fn drop(&mut self) {
        let _ = fs::remove_dir_all(&self.0);
    }
}

fn id(text: &str) -> BlockId {
    BlockId::parse(text).unwrap()
}

fn path(text: &str) -> RepoPath {
    RepoPath::new(text).unwrap()
}

/// The Packages that were touched, the root last.
fn packages(touched: &Touched) -> Vec<&TouchedPackage> {
    let folders = touched.folders.iter();
    let packages = folders.flat_map(|folder| &folder.touched);
    packages.chain([&touched.root]).collect()
}

/// A Repository whose head changes these Files alone, and an Orrery with it open.
fn opened(base: &[FixtureFile], head: &[FixtureFile]) -> (Fixture, Folder, Service) {
    let (mut repository, folder) = (Fixture::new().unwrap(), Folder::new());
    let base = repository.commit(&[], "base", base).unwrap();
    let head = repository.commit(&[&base], "head", head).unwrap();
    let service = folder.start(&repository);
    service.open_pull_request(&head).unwrap();
    (repository, folder, service)
}

/// One File that was renamed, with a Function that stayed, one that changed, one that went and
/// one that came.
fn renamed() -> (Fixture, Folder, Service) {
    let same = "// The same in both, so that a renamed File is seen as one.\n".repeat(9);
    let file = |path, functions: &str| FixtureFile::file(path, format!("{functions}{same}"));
    let old = "fn kept() {}\nfn other() {\n    one();\n}\nfn gone() {}\n";
    let new = "fn kept() {}\nfn other() {\n    two();\n}\nfn come() {}\n";
    let still = |path| FixtureFile::file(path, "fn moved() {}\n");
    opened(
        &[file("old.rs", old), still("from.rs")],
        &[file("new.rs", new), still("to.rs")],
    )
}

/// A File of code with its tests in it.
fn with_tests() -> (Fixture, Folder, Service) {
    let file = |week: u32, last: &str| {
        let text = format!(
            "fn fee() {{}}\n\n#[cfg(test)]\nmod tests {{\n    #[test]\n    fn a_week() {{\n        \
             assert_eq!(7, {week});\n    }}\n\n    #[test]\n    fn {last}() {{}}\n}}\n"
        );
        FixtureFile::file("fee.rs", text)
    };
    opened(&[file(7, "gone")], &[file(8, "come")])
}

mod answer {
    use super::*;

    #[test]
    fn it_is_what_the_core_makes_of_the_open_pull_request_with_its_id() {
        let (fixture, folder) = (PullRequestFixture::new().unwrap(), Folder::new());
        let service = folder.start(&fixture.repository);
        let state = service.open_pull_request(&fixture.head).unwrap();
        let answer = service.touched().unwrap();
        assert_eq!(&answer.pull_request, state.id());

        let repository = Repository::open(fixture.repository.folder()).unwrap();
        let diff = repository.diff(&fixture.base, &fixture.head).unwrap();
        let opened = &state.opened;
        let expected =
            core_rules::touched::touched(&opened.base, &opened.head, &diff, &opened.steps);
        assert_eq!(*answer.touched, expected.unwrap());
    }

    #[test]
    fn with_no_pull_request_open_there_is_none() {
        let (fixture, folder) = (PullRequestFixture::new().unwrap(), Folder::new());
        let other = PullRequestFixture::new().unwrap();
        let nothing = Service::new(DataFolder::at(&folder.0).unwrap(), || ());
        assert_eq!(nothing.touched(), Err(ReadError::NotOpen));
        let service = folder.start(&fixture.repository);
        assert_eq!(service.touched(), Err(ReadError::NotOpen));
        service.open_pull_request(&fixture.head).unwrap();
        assert!(service.touched().is_ok());
        service.open_repository(other.repository.folder()).unwrap();
        assert_eq!(service.touched(), Err(ReadError::NotOpen));
    }

    #[test]
    fn every_answer_shares_the_one_of_the_opening_whatever_is_asked_or_done_in_between() {
        let (fixture, folder) = (PullRequestFixture::new().unwrap(), Folder::new());
        let service = folder.start(&fixture.repository);
        let state = service.open_pull_request(&fixture.head).unwrap();
        let first = service.touched().unwrap();
        assert!(Arc::ptr_eq(&first.touched, &state.opened.touched));
        let second = StepNumber::new(2).unwrap();
        service
            .diff(second, &BTreeSet::new(), Extent::Context)
            .unwrap();
        service.world().unwrap();
        let moved = service
            .walk(state.id(), Command::MoveMarker(second))
            .unwrap();
        assert!(Arc::ptr_eq(&first.touched, &moved.opened.touched));
        let again = service.touched().unwrap();
        assert!(Arc::ptr_eq(&first.touched, &again.touched));

        // The first is still held, so another can't get its address.
        service.open_pull_request(&fixture.head).unwrap();
        let other = service.touched().unwrap();
        assert_eq!(other, first);
        assert!(!Arc::ptr_eq(&first.touched, &other.touched));
    }
}

/// From the list to the diff of a Step and to the World, and back.
mod ways {
    use super::*;

    /// The Function changes of a File in the diff, and the ids of its lines outside of them.
    fn changes(file: &FileDiff) -> (Vec<(&BlockId, &FunctionChange)>, Vec<&BlockId>) {
        let (mut functions, mut outside) = (vec![], vec![]);
        for change in &file.changes {
            match &change.part {
                ChangedPart::Function(function) => functions.push((&change.id, function)),
                ChangedPart::Outside { .. } => outside.push(&change.id),
            }
        }
        (functions, outside)
    }

    /// Goes from every File and Function to the other two and back. Says how many Files there
    /// were, how many Functions with a row, and how many that lead to that of their File.
    fn agree(service: &Service) -> (usize, usize, usize) {
        let state = service.pull_request().unwrap();
        let (answer, world) = (service.touched().unwrap(), service.world().unwrap());
        let mut seen = (0, 0, 0);
        for step in state.opened.steps.as_slice() {
            let number = step.number();
            let diff = service.diff(number, &BTreeSet::new(), Extent::Context);
            for file in diff.unwrap().files {
                let found = answer.file(&file.path).unwrap();
                assert_eq!(
                    (found.step.step, found.step.kind),
                    (number, step.key().kind())
                );
                assert_eq!(found.file.id, BlockId::file(&file.path));
                assert_eq!(
                    (&found.file.path, &found.file.status),
                    (&file.path, &file.status)
                );
                let added = file.changes.iter().map(|change| change.added()).sum();
                let removed = file.changes.iter().map(|change| change.removed()).sum();
                assert_eq!(
                    (found.file.lines.added, found.file.lines.removed),
                    (added, removed)
                );
                assert!(found.step.files.contains(found.file));
                assert!(found.package.steps.contains(found.step));
                assert!(packages(&answer.touched).contains(&found.package));

                let (functions, outside) = changes(&file);
                let rows = found.file.functions.iter();
                let rows: Vec<_> = rows.map(|row| (&row.id, &row.change)).collect();
                if step.key().kind() == Kind::Code {
                    assert_eq!(rows, functions);
                } else {
                    assert_eq!(rows, []);
                }
                for (id, change) in functions {
                    let there = answer.function(id);
                    let there = there.map(|(file, row)| (file, &row.id, &row.change));
                    if step.key().kind() == Kind::Code {
                        assert_eq!(there, Some((found, id, change)));
                        seen.1 += 1;
                    } else {
                        assert_eq!(there, None);
                        seen.2 += 1;
                    }
                    let drawn = world.function(id).unwrap();
                    assert_eq!(drawn.function.thing.id, *id);
                    assert_eq!(drawn.function.thing.steps, [number]);
                    assert_eq!(drawn.file.path, file.path);
                }
                for id in outside {
                    assert_eq!((id, answer.function(id)), (&found.file.id, None));
                }
                seen.0 += 1;
            }
        }
        let files = packages(&answer.touched).into_iter();
        let files = files.flat_map(|package| &package.steps);
        assert_eq!(files.map(|step| step.files.len()).sum::<usize>(), seen.0);

        // From the map: what changed there has its row, or its File has.
        let files = world.world.groups.iter().flat_map(|group| &group.files);
        for file in files {
            for function in &file.functions {
                let row = answer.function(&function.thing.id);
                let has_row = !function.thing.steps.is_empty() && file.kind == Kind::Code;
                assert_eq!(row.is_some(), has_row, "{}", function.thing.id);
                if !function.thing.steps.is_empty() {
                    assert!(answer.file(&file.path).is_some());
                }
            }
        }
        seen
    }

    #[test]
    fn in_a_pull_request_like_565_each_leads_to_the_others() {
        let (fixture, folder) = (PullRequestFixture::new().unwrap(), Folder::new());
        let service = folder.start(&fixture.repository);
        service.open_pull_request(&fixture.head).unwrap();
        assert_eq!(agree(&service), (10, 2, 6));
    }

    /// One that was removed has the new path, and a File without a changed line is there too.
    #[test]
    fn in_a_renamed_file_each_goes_by_the_new_path() {
        let (_repository, _folder, service) = renamed();
        assert_eq!(agree(&service), (2, 3, 0));
        let answer = service.touched().unwrap();
        for (name, is_there) in [
            ("other", true),
            ("gone", true),
            ("come", true),
            ("kept", false),
        ] {
            let new = id(&format!("function:new.rs//{name}"));
            assert_eq!(answer.function(&new).is_some(), is_there, "{name}");
            let old = id(&format!("function:old.rs//{name}"));
            assert_eq!(answer.function(&old), None);
        }
        assert_eq!(answer.file(&path("old.rs")), None);
        assert!(answer.file(&path("to.rs")).is_some());
    }

    /// A deleted File has its row and those of its Functions, also in a Package that went, and so has
    /// a File in a Package that came.
    #[test]
    fn what_was_deleted_and_a_package_that_came_or_went_have_their_rows() {
        let manifest = |name: &str| {
            // Lines of its own, or git would take the one that came for the one that went.
            let own = format!("# About {name}.\n").repeat(9);
            let text = format!("[package]\nname = \"{name}\"\n{own}");
            FixtureFile::file(&format!("crates/{name}/Cargo.toml"), text)
        };
        let code = |path: &str, name: &str| {
            FixtureFile::file(path, format!("fn {name}() {{\n    {name}();\n}}\n"))
        };
        let workspace = "[workspace]\nmembers = [\"crates/*\"]\n";
        let root = || FixtureFile::file("Cargo.toml", workspace);
        let stays = || {
            [
                root(),
                manifest("stays"),
                code("crates/stays/src/lib.rs", "kept"),
            ]
        };
        let [mut base, mut head] = [Vec::from(stays()), Vec::from(stays())];
        base.push(code("crates/stays/src/gone.rs", "gone"));
        base.extend([manifest("went"), code("crates/went/src/lib.rs", "left")]);
        head.extend([manifest("came"), code("crates/came/src/lib.rs", "new")]);
        let (_repository, _folder, service) = opened(&base, &head);
        // The two manifests have no Functions.
        assert_eq!(agree(&service), (5, 3, 0));

        let answer = service.touched().unwrap();
        for (file, name, package) in [
            (
                "crates/stays/src/gone.rs",
                "gone",
                ("stays", Presence::InBoth),
            ),
            (
                "crates/went/src/lib.rs",
                "left",
                ("went", Presence::OnlyBase),
            ),
            (
                "crates/came/src/lib.rs",
                "new",
                ("came", Presence::OnlyHead),
            ),
        ] {
            let function = id(&format!("function:{file}//{name}"));
            let (found, _) = answer.function(&function).unwrap();
            assert_eq!(found.file.path, path(file));
            let name = &found.package.name.folder;
            assert_eq!((name.as_str(), found.package.presence), package, "{file}");
        }
    }

    /// The Kind of the File decides, not whether the Function is a test.
    #[test]
    fn a_test_in_a_file_of_code_has_a_row_like_any_other_function() {
        let (_repository, _folder, service) = with_tests();
        assert_eq!(agree(&service), (1, 3, 0));
        let answer = service.touched().unwrap();
        for name in ["a_week", "gone", "come"] {
            let test = id(&format!("function:fee.rs//tests::{name}"));
            let (file, row) = answer.function(&test).unwrap();
            assert_eq!(file.file.path, path("fee.rs"));
            assert!(row.change.is_test());
        }
    }

    #[test]
    fn what_did_not_change_or_is_no_function_is_not_found() {
        let (fixture, folder) = (PullRequestFixture::new().unwrap(), Folder::new());
        let service = folder.start(&fixture.repository);
        service.open_pull_request(&fixture.head).unwrap();
        let answer = service.touched().unwrap();
        for none in [
            "crates/lending/src/lib.rs",
            "crates/lending",
            "src/loans.rs",
            "gone.rs",
        ] {
            assert_eq!(answer.file(&path(none)), None, "{none}");
        }
        for none in [
            "function:crates/lending/src/loans.rs//Loans::days",
            "function:crates/lending-wasm/src/lib.rs//fee",
            "function:crates/lending/src/loans.rs//tax",
            "file:crates/lending/src/loans.rs",
            "package:crates/lending",
            "system:",
        ] {
            assert_eq!(answer.function(&id(none)), None, "{none}");
        }
    }
}

/// What the window can do that knows no other crate than the service.
mod names {
    use service::api::queries::{FoundFile, TouchedAnswer};
    use service::api::{
        FileStatus, FunctionChange, LineCount, PackageRoot, PullRequestId, RepoPath, StepNumber,
    };
    use service::fixtures::PullRequestFixture;
    use service::touched::{
        BlockId, ChangedLines, Folder, FunctionEdit, Kind, PackageName, Presence, StepFiles,
        Touched, TouchedFile, TouchedFunction, TouchedPackage,
    };

    fn sum(lines: &ChangedLines) -> String {
        let ChangedLines { added, removed } = lines;
        let count = |lines: &LineCount| lines.get();
        format!("+{} -{}", count(added), count(removed))
    }

    fn name(package: &PackageName) -> String {
        let PackageName {
            root,
            folder,
            manifest,
        } = package;
        let root = match root {
            PackageRoot::Repository => "",
            PackageRoot::Folder(at) => at.as_str(),
        };
        let manifest = manifest.as_deref().unwrap_or("the same");
        format!("{root}: {folder}, {manifest}")
    }

    fn package(answer: &TouchedAnswer, one: &TouchedPackage, told: &mut Vec<String>) {
        let TouchedPackage {
            name: called,
            presence,
            lines,
            steps,
            moved_out,
        } = one;
        let _: &Vec<RepoPath> = moved_out;
        assert_eq!((presence, moved_out.len()), (&Presence::InBoth, 0));
        told.push(format!("  {} {}", name(called), sum(lines)));
        for step in steps {
            let StepFiles {
                step: number,
                kind,
                lines,
                files,
            } = step;
            let _: (&StepNumber, &Kind) = (number, kind);
            told.push(format!("    {} {kind:?} {}", number.get(), sum(lines)));
            for file in files {
                let TouchedFile {
                    id,
                    path,
                    in_package,
                    status,
                    lines,
                    functions,
                } = file;
                let _: (&BlockId, &FileStatus) = (id, status);
                told.push(format!("      {in_package} {status:?} {}", sum(lines)));
                let found = FoundFile {
                    package: one,
                    step,
                    file,
                };
                assert_eq!(answer.file(path), Some(found));
                for function in functions {
                    let TouchedFunction { id, change } = function;
                    let _: &FunctionChange = change;
                    let edit: FunctionEdit = change.edit();
                    let name = change.id().name.as_str();
                    let (added, removed) = (change.added(), change.removed());
                    let lines = sum(&ChangedLines { added, removed });
                    told.push(format!("        {name} {edit:?} {lines}"));
                    assert_eq!(answer.function(id), Some((found, function)));
                }
            }
        }
    }

    #[test]
    fn the_whole_list_can_be_told_with_the_types_of_the_service() {
        let (fixture, folder) = (PullRequestFixture::new().unwrap(), super::Folder::new());
        let service = folder.start(&fixture.repository);
        service.open_pull_request(&fixture.head).unwrap();
        let answer = service.touched().unwrap();
        let TouchedAnswer {
            pull_request,
            touched,
        } = &answer;
        let _: &PullRequestId = pull_request;
        let Touched { folders, root } = &**touched;
        let mut told = vec![];
        for one in folders {
            let Folder {
                path,
                touched,
                others,
            } = one;
            told.push(path.as_ref().map_or("/", RepoPath::as_str).to_owned());
            for one in touched {
                package(&answer, one, &mut told);
            }
            told.extend(others.iter().map(|other| format!("  not: {}", name(other))));
        }
        package(&answer, root, &mut told);
        let expected = [
            "crates",
            "  crates/lending: lending, the same +11 -8",
            "    1 Code +3 -6",
            "      src/loans.rs Modified +3 -6",
            "        Loans::may_borrow DocOnly +2 -1",
            "        fee Body +1 -5",
            "    2 Tests +8 -2",
            "      tests/loans_behaviour.rs Modified +8 -2",
            "  crates/lending-wasm: lending-wasm, the same +2 -1",
            "    2 Tests +2 -1",
            "      tests/entry_points.rs Modified +2 -1",
            "  not: crates/catalog: catalog, the same",
            "web/packages",
            "  web/packages/lending: lending, @library/lending +7 -3",
            "    2 Tests +7 -3",
            "      test/acceptance.test.ts Modified +2 -2",
            "      test/policy.test.ts Modified +1 -1",
            "      test/security.test.ts Modified +4 -0",
            "  : (root), the same +9 -3",
            "    3 PaperTrail +9 -3",
            "      GLOSSARY.md Modified +1 -1",
            "      docs/follow-ups/late-fee.md Modified +1 -1",
            "      docs/notes/started-weeks.md Added +5 -0",
            "      docs/risks.md Modified +2 -1",
        ];
        assert_eq!(told, expected);
    }
}
