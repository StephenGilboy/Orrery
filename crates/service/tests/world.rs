//! The whole System as the window gets it: what is in it, where its groups stand, and the way to a
//! Function.
#![cfg(test)]
#![cfg(feature = "fixtures")]

use std::collections::BTreeSet;
use std::fs;
use std::path::{Path, PathBuf};
use std::sync::Arc;
use std::sync::atomic::{AtomicU64, Ordering};

use core_rules::change::kinds::KindRules;
use core_rules::map::{BlockId, SlotTable};
use core_rules::world::{Opened, place_world};
use git::fixtures::{Fixture, FixtureFile};
use git::repo::Repository;
use service::api::queries::{ReadError, WorldAnswer};
use service::api::{Command, CommitId, Extent, PullRequestState, Service, StepNumber};
use service::fixtures::{PullRequestFixture, files_of_head};
use service::folder::DataFolder;
use service::open::OpenWarning;
use service::world::{Changed, GroupKind, Presence, World};
use store::state::{State, StateError};

/// A folder of the test's own, removed with it.
struct Folder(PathBuf);

impl Folder {
    fn new() -> Self {
        static NEXT: AtomicU64 = AtomicU64::new(0);
        loop {
            let name = format!("orrery-w{}", NEXT.fetch_add(1, Ordering::Relaxed));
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

    /// Orrery as it starts with what this folder keeps, and with this Repository open.
    fn start(&self, repository: &Fixture) -> Service {
        let service = Service::new(DataFolder::at(&self.0).unwrap(), || ());
        service.open_repository(repository.folder()).unwrap();
        service
    }

    /// The folder for the files that are kept of this Repository.
    fn of(&self, repository: &Fixture) -> PathBuf {
        let checkout = repository.folder().canonicalize().unwrap();
        let data = DataFolder::at(&self.0).unwrap();
        data.of_repository(&checkout).unwrap()
    }

    /// The slots that are stored: the parent, the child and the number.
    fn slots(&self, repository: &Fixture) -> Vec<(String, String, u32)> {
        let slots = state(&self.of(repository)).slots().unwrap();
        let told = slots.entries().map(|entry| {
            let parent = entry.parent.map_or_else(String::new, |id| id.to_string());
            (parent, entry.child.to_string(), entry.slot.get())
        });
        told.collect()
    }
}

impl Drop for Folder {
    fn drop(&mut self) {
        let _ = fs::remove_dir_all(&self.0);
    }
}

fn state(folder: &Path) -> State {
    State::open(folder, Path::new("the checkout"))
        .unwrap()
        .state
}

/// The World of this Pull request, opened by an Orrery that has never seen the Repository.
fn world_of(repository: &Fixture, head: &CommitId) -> WorldAnswer {
    let folder = Folder::new();
    let service = folder.start(repository);
    service.open_pull_request(head).unwrap();
    service.world().unwrap()
}

fn id(text: &str) -> BlockId {
    BlockId::parse(text).unwrap()
}

/// The group's id, and its left and back edge on the System's floor.
fn places(world: &World) -> Vec<(String, f64, f64)> {
    let groups = world.groups.iter().map(|group| &group.thing);
    let told = groups.map(|thing| (thing.id.to_string(), thing.place.x, thing.place.y));
    told.collect()
}

/// The three groups of the fixture, in the slots 0 to 2 as they get them the first time.
fn usual_places() -> Vec<(String, f64, f64)> {
    vec![
        ("group:named:lending".to_owned(), 2.5, 6.0),
        ("group:shared".to_owned(), 22.5, 6.0),
        ("group:root".to_owned(), 42.5, 6.0),
    ]
}

/// A Library of its own, whose group comes before all others by its name.
fn with_archive() -> Vec<FixtureFile> {
    let manifest = "[package]\nname = \"archive-core\"\n";
    let manifest = FixtureFile::file("crates/archive/Cargo.toml", manifest);
    [files_of_head(), vec![manifest]].concat()
}

mod answer {
    use super::*;

    #[test]
    fn it_is_what_the_core_makes_of_the_two_snapshots_with_the_id_of_the_pull_request() {
        let (fixture, folder) = (PullRequestFixture::new().unwrap(), Folder::new());
        let service = folder.start(&fixture.repository);
        let state = service.open_pull_request(&fixture.head).unwrap();
        let answer = service.world().unwrap();
        assert_eq!(&answer.pull_request, state.id());

        let repository = Repository::open(fixture.repository.folder()).unwrap();
        let opened = Opened {
            base: &state.opened.base,
            head: &state.opened.head,
            diff: &repository.diff(&fixture.base, &fixture.head).unwrap(),
            steps: &state.opened.steps,
            rules: &KindRules::default(),
        };
        let (expected, _) = place_world(&opened, &SlotTable::default()).unwrap();
        assert_eq!(*answer.world, expected);
    }

    #[test]
    fn it_has_the_groups_with_what_changed_in_each_and_the_steps_that_hold_it() {
        let fixture = PullRequestFixture::new().unwrap();
        let world = world_of(&fixture.repository, &fixture.head).world;
        assert_eq!(places(&world), usual_places());
        let steps = |steps: &[StepNumber]| steps.iter().map(|it| it.get()).collect::<Vec<_>>();
        assert_eq!(
            (world.changed, steps(&world.steps)),
            (Changed::Code, vec![1, 2, 3])
        );
        let groups = world.groups.iter().map(|group| {
            let left_out = (group.left_out.tests, group.left_out.without_functions);
            let told = (group.name.as_str(), group.kind, group.thing.changed);
            (
                told,
                steps(&group.thing.steps),
                group.areas.len(),
                group.files.len(),
                left_out,
            )
        });
        let lending = ("Lending", GroupKind::Library, Changed::Code);
        let shared = ("Shared packages", GroupKind::Shared, Changed::Nothing);
        let root = ("(root)", GroupKind::Root, Changed::NotCode);
        let expected = [
            (lending, vec![1, 2], 3, 8, (0, 4)),
            (shared, vec![], 0, 1, (0, 1)),
            (root, vec![3], 0, 4, (0, 3)),
        ];
        assert_eq!(groups.collect::<Vec<_>>(), expected);
    }

    #[test]
    fn a_file_has_its_functions_and_the_way_to_one_goes_by_its_block_id() {
        let fixture = PullRequestFixture::new().unwrap();
        let answer = world_of(&fixture.repository, &fixture.head);
        let of = |path: &str| {
            let files = answer.world.groups.iter().flat_map(|group| &group.files);
            let mut files = files.filter(|file| file.path.as_str() == path);
            let file = files.next().unwrap();
            assert!(files.next().is_none());
            let functions = file.functions.iter().map(|function| {
                let thing = &function.thing;
                (function.name.as_str(), thing.presence, thing.changed)
            });
            (functions.collect::<Vec<_>>(), file.tests_left_out)
        };
        let (both, base, head) = (Presence::InBoth, Presence::OnlyBase, Presence::OnlyHead);
        let loans = vec![
            ("Loans::days", both, Changed::Nothing),
            ("Loans::may_borrow", both, Changed::NotCode),
            ("fee", both, Changed::Code),
        ];
        assert_eq!(of("crates/lending/src/loans.rs"), (loans, 0));
        let behaviour = vec![
            (
                "a_book_that_is_a_day_late_costs_nothing",
                base,
                Changed::NotCode,
            ),
            (
                "a_book_that_is_a_week_late_has_a_fee",
                base,
                Changed::NotCode,
            ),
            (
                "a_book_that_is_on_time_costs_nothing",
                head,
                Changed::NotCode,
            ),
            (
                "a_book_that_is_late_costs_by_the_week",
                head,
                Changed::NotCode,
            ),
            (
                "a_week_that_has_started_counts_in_full",
                head,
                Changed::NotCode,
            ),
        ];
        assert_eq!(
            of("crates/lending/tests/loans_behaviour.rs"),
            (behaviour, 1)
        );

        // There is a `fee` in three Files.
        for (path, group) in [
            ("crates/lending/src/loans.rs", "group:named:lending"),
            ("crates/lending-wasm/src/lib.rs", "group:named:lending"),
            ("web/packages/lending/src/index.ts", "group:named:lending"),
        ] {
            let fee = id(&format!("function:{path}//fee"));
            let found = answer.function(&fee).unwrap();
            assert_eq!(found.function.thing.id, fee);
            assert_eq!(found.function.name.as_str(), "fee");
            assert_eq!(found.file.path.as_str(), path);
            assert!(found.file.functions.contains(found.function));
            assert_eq!(found.group.thing.id, id(group));
            assert!(found.group.files.contains(found.file));
        }
        let count = id("function:crates/catalog/src/lib.rs//count");
        assert_eq!(
            answer.function(&count).unwrap().group.thing.id,
            id("group:shared")
        );
        for none in [
            // A test that didn't change isn't drawn.
            "function:crates/lending/tests/loans_behaviour.rs//a_new_reader_may_borrow",
            "function:crates/lending/src/loans.rs//tax",
            "function:crates/lending/src/lib.rs//fee",
            "file:crates/lending/src/loans.rs",
            "group:shared",
            "system:",
        ] {
            assert_eq!(answer.function(&id(none)), None, "{none}");
        }
    }

    #[test]
    fn with_no_pull_request_open_there_is_none() {
        let (fixture, folder) = (PullRequestFixture::new().unwrap(), Folder::new());
        let other = PullRequestFixture::new().unwrap();
        let nothing = Service::new(DataFolder::at(&folder.0).unwrap(), || ());
        assert_eq!(nothing.world(), Err(ReadError::NotOpen));
        let service = folder.start(&fixture.repository);
        assert_eq!(service.world(), Err(ReadError::NotOpen));
        service.open_pull_request(&fixture.head).unwrap();
        assert!(service.world().is_ok());
        service.open_repository(other.repository.folder()).unwrap();
        assert_eq!(service.world(), Err(ReadError::NotOpen));
    }
}

/// The Functions of the World and those that the Steps say something happened to.
mod steps {
    use super::*;

    /// Everything that the Steps have is found, and what changed in the World is in the Steps.
    fn agree(state: &PullRequestState, answer: &WorldAnswer) -> usize {
        let files = state.opened.steps.as_slice().iter();
        let files = files.flat_map(|step| step.files());
        let ids: Vec<_> = files
            .flat_map(|file| {
                let path = file.change().path();
                let changes = file.functions().changes().iter();
                changes.map(move |change| {
                    let function = BlockId::function(path, &change.id().name);
                    (function, BlockId::file(path))
                })
            })
            .collect();
        for (function, file) in &ids {
            let found = answer.function(function).unwrap();
            assert_eq!(found.function.thing.id, *function);
            assert_eq!(found.file.thing.id, *file);
            assert_ne!(found.function.thing.changed, Changed::Nothing);
        }
        let files = answer.world.groups.iter().flat_map(|group| &group.files);
        let things = files.flat_map(|file| file.functions.iter().map(|function| &function.thing));
        let changed = things.filter(|thing| !thing.steps.is_empty());
        let changed: BTreeSet<_> = changed.map(|thing| &thing.id).collect();
        assert_eq!(changed, ids.iter().map(|(function, _)| function).collect());
        ids.len()
    }

    #[test]
    fn a_function_has_one_id_in_both() {
        let (fixture, folder) = (PullRequestFixture::new().unwrap(), Folder::new());
        let service = folder.start(&fixture.repository);
        let state = service.open_pull_request(&fixture.head).unwrap();
        assert_eq!(agree(&state, &service.world().unwrap()), 8);
    }

    /// One that was removed has the new path there too, though the base has it at the old one.
    #[test]
    fn in_a_renamed_file_each_has_its_new_path() {
        let same = "// The same in both, so that a renamed File is seen as one.\n".repeat(9);
        let text = |functions: &str| format!("{functions}{same}");
        let old = text("fn kept() {}\nfn other() {\n    one();\n}\nfn gone() {}\n");
        let new = text("fn kept() {}\nfn other() {\n    two();\n}\nfn come() {}\n");
        let mut repository = Fixture::new().unwrap();
        let base = [FixtureFile::file("old.rs", old)];
        let base = repository.commit(&[], "base", &base).unwrap();
        let head = [FixtureFile::file("new.rs", new)];
        let head = repository.commit(&[&base], "head", &head).unwrap();
        let folder = Folder::new();
        let service = folder.start(&repository);
        let state = service.open_pull_request(&head).unwrap();
        let answer = service.world().unwrap();
        assert_eq!(agree(&state, &answer), 3);

        let presence = |text: &str| {
            let found = answer.function(&id(text));
            found.map(|found| found.function.thing.presence)
        };
        for (name, expected) in [
            ("kept", Presence::InBoth),
            ("other", Presence::InBoth),
            ("gone", Presence::OnlyBase),
            ("come", Presence::OnlyHead),
        ] {
            assert_eq!(
                presence(&format!("function:new.rs//{name}")),
                Some(expected)
            );
            assert_eq!(presence(&format!("function:old.rs//{name}")), None);
        }
    }
}

mod made_once {
    use super::*;

    #[test]
    fn every_answer_shares_the_one_of_the_opening_whatever_is_asked_or_done_in_between() {
        let (mut fixture, folder) = (PullRequestFixture::new().unwrap(), Folder::new());
        let later = fixture.repository.commit(&[&fixture.head], "later", &[]);
        let later = later.unwrap();
        let service = folder.start(&fixture.repository);
        let state = service.open_pull_request(&fixture.head).unwrap();
        let first = service.world().unwrap();
        assert!(Arc::ptr_eq(&first.world, &state.opened.world));
        let second = StepNumber::new(2).unwrap();
        service
            .diff(second, &BTreeSet::new(), Extent::Context)
            .unwrap();
        let moved = service
            .walk(state.id(), Command::MoveMarker(second))
            .unwrap();
        assert!(Arc::ptr_eq(&first.world, &moved.opened.world));
        assert!(Arc::ptr_eq(&first.world, &service.world().unwrap().world));

        service.open_pull_request(&later).unwrap();
        let other = service.world().unwrap();
        assert_eq!(other.pull_request.head, later);
        assert_ne!(other.world, first.world);
    }
}

mod slots {
    use super::*;

    #[test]
    fn groups_have_slots_of_their_own_beside_the_packages() {
        let (fixture, folder) = (PullRequestFixture::new().unwrap(), Folder::new());
        let service = folder.start(&fixture.repository);
        service.open_pull_request(&fixture.head).unwrap();
        let expected = [
            ("", "package:", 0),
            ("", "package:crates/catalog", 1),
            ("", "package:crates/lending", 2),
            ("", "package:crates/lending-wasm", 3),
            ("", "package:web/packages/lending", 4),
            ("system:", "group:named:lending", 0),
            ("system:", "group:shared", 1),
            ("system:", "group:root", 2),
        ];
        let expected =
            expected.map(|(parent, child, slot)| (parent.to_owned(), child.to_owned(), slot));
        assert_eq!(folder.slots(&fixture.repository), expected);
    }

    #[test]
    fn after_a_restart_and_in_another_pull_request_a_group_stands_where_it_stood() {
        let (mut fixture, folder) = (PullRequestFixture::new().unwrap(), Folder::new());
        let later = fixture
            .repository
            .commit(&[&fixture.head], "later", &with_archive());
        let later = later.unwrap();
        let places = |service: &Service, head: &CommitId| {
            service.open_pull_request(head).unwrap();
            super::places(&service.world().unwrap().world)
        };
        let service = folder.start(&fixture.repository);
        assert_eq!(places(&service, &fixture.head), usual_places());

        let service = folder.start(&fixture.repository);
        let archive = |x| vec![("group:named:archive".to_owned(), x, 6.0)];
        let with_archive = [archive(62.5), usual_places()].concat();
        assert_eq!(places(&service, &later), with_archive);
        // Also once the new group isn't there.
        let service = folder.start(&fixture.repository);
        assert_eq!(places(&service, &fixture.head), usual_places());
        assert_eq!(places(&service, &later), with_archive);

        // An Orrery that hasn't seen the first would put it at the front.
        let anew = super::places(&world_of(&fixture.repository, &later).world);
        assert_eq!(anew[..1], archive(2.5));
        assert_eq!(anew[1].1, 22.5);
    }

    /// Those of slice 1a, which knew no groups.
    #[test]
    fn given_the_slots_of_packages_alone_then_they_stay_and_the_groups_get_theirs() {
        let (fixture, folder) = (PullRequestFixture::new().unwrap(), Folder::new());
        let repository = &fixture.repository;
        let before = [
            "package:web/packages/lending",
            "package:crates/catalog",
            "package:gone",
        ];
        {
            let mut state = state(&folder.of(repository));
            for package in before {
                let slots = state.slots().unwrap().with(None, [id(package)]);
                state.keep_slots(&slots).unwrap();
            }
        }
        let service = folder.start(repository);
        let state = service.open_pull_request(&fixture.head).unwrap();
        assert_eq!(state.opened.warnings, []);
        assert_eq!(places(&service.world().unwrap().world), usual_places());
        let slots = folder.slots(repository);
        assert_eq!(slots.len(), 9);
        for (slot, package) in (0..).zip(before) {
            assert!(slots.contains(&(String::new(), package.to_owned(), slot)));
        }
    }

    #[test]
    fn if_they_cant_be_kept_the_world_is_there_all_the_same_with_the_one_warning() {
        let (fixture, folder) = (PullRequestFixture::new().unwrap(), Folder::new());
        let service = folder.start(&fixture.repository);
        // A folder can't be opened as a file.
        fs::create_dir(folder.of(&fixture.repository).join("state.sqlite")).unwrap();
        let state = service.open_pull_request(&fixture.head).unwrap();
        let [OpenWarning::StateUnusable(error)] = state.opened.warnings.as_slice() else {
            unreachable!("{:?}", state.opened.warnings);
        };
        assert!(matches!(error, StateError::Unavailable { .. }), "{error}");
        let usual = world_of(&fixture.repository, &fixture.head);
        assert_eq!(service.world().unwrap(), usual);
    }
}

/// What the window can do that knows no other crate than the service.
mod names {
    use service::api::queries::{FoundFunction, WorldAnswer};
    use service::api::{PackageRoot, PullRequestId, QualifiedName, RepoPath, StepNumber};
    use service::fixtures::PullRequestFixture;
    use service::world::{
        Area, BlockId, Changed, FLOOR_DEPTH, FLOOR_WIDTH, File, Floor, Function, Group, GroupKind,
        Kind, LeftOut, Place, Presence, Rectangle, Thing, World,
    };

    fn thing(one: &Thing) -> f64 {
        let Thing {
            id,
            place,
            presence,
            changed,
            steps,
        } = one;
        let _: (&BlockId, &Place, &Presence) = (id, place, presence);
        let _: (&Changed, &Vec<StepNumber>) = (changed, steps);
        let floor: Floor = place.floor();
        floor.scale
    }

    #[test]
    fn each_type_in_the_world_has_one_in_the_service() {
        let fixture = PullRequestFixture::new().unwrap();
        let answer = super::world_of(&fixture.repository, &fixture.head);
        let WorldAnswer {
            pull_request,
            world,
        } = &answer;
        let _: &PullRequestId = pull_request;
        let World {
            changed,
            steps,
            groups,
        } = &**world;
        let _: (&Changed, &Vec<StepNumber>) = (changed, steps);
        let mut seen = (0, 0, 0, 0);
        for group in groups {
            let Group {
                thing: of_group,
                kind,
                name,
                left_out,
                areas,
                files,
            } = group;
            let _: (&GroupKind, &String, &LeftOut) = (kind, name, left_out);
            assert!(thing(of_group) < 1.0);
            seen.0 += 1;
            for Area {
                package,
                name,
                rectangle,
            } in areas
            {
                let _: (&PackageRoot, &String) = (package, name);
                let Rectangle { width, depth, .. } = rectangle;
                assert!(*width < FLOOR_WIDTH && *depth < FLOOR_DEPTH);
                seen.1 += 1;
            }
            for file in files {
                let File {
                    thing: of_file,
                    path,
                    kind,
                    tests_left_out,
                    functions,
                } = file;
                let _: (&RepoPath, &Kind, &usize) = (path, kind, tests_left_out);
                assert!(thing(of_file) < 1.0);
                seen.2 += 1;
                for function in functions {
                    let Function {
                        thing: of_function,
                        name,
                        is_test,
                    } = function;
                    let _: (&QualifiedName, &bool) = (name, is_test);
                    let found: Option<FoundFunction> = answer.function(&of_function.id);
                    let expected = FoundFunction {
                        group,
                        file,
                        function,
                    };
                    assert_eq!(found, Some(expected));
                    assert!(thing(of_function) < 1.0);
                    seen.3 += 1;
                }
            }
        }
        // Functions: 3 and 5 in lending, 1 and 1 in lending-wasm, 2 for the page, 1 in catalog.
        assert_eq!(seen, (3, 3, 13, 13));
    }
}
