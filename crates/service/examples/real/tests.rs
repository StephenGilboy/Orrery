//! What is said of a clone that lacks something, of a Pull request that is not as written, and of
//! the inside of its Functions.

mod inside;
mod rows;

use std::fs;
use std::path::PathBuf;
use std::sync::Arc;
use std::sync::atomic::{AtomicU64, Ordering};

use core_rules::inside::Opener;
use core_rules::model::{CommitId, QualifiedName, RepoPath};
use core_rules::world::{File, Function, Presence};
use git::fixtures::{Fixture, FixtureFile, ObjectId};
use service::api::Service;
use service::fixtures::PullRequestFixture;
use service::folder::DataFolder;
use service::open::{OpenWarning, OpenedPullRequest, open_pull_request};
use service::snapshot::{FileCount, SnapshotRun};

use crate::missing::missing;
use crate::opened::{Name, differences, differences_of_second};
use crate::written::{Shown, Written, WrittenInside};
use crate::{end, run, snapshot_differences};

/// A folder of the test's own, removed with it.
struct Folder(PathBuf);

impl Folder {
    fn new() -> Self {
        static NEXT: AtomicU64 = AtomicU64::new(0);
        loop {
            let name = format!("orrery-real{}", NEXT.fetch_add(1, Ordering::Relaxed));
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
}

impl Drop for Folder {
    fn drop(&mut self) {
        let _ = fs::remove_dir_all(&self.0);
    }
}

/// How many lines stand above the rows of a Function that opened whole.
const HEADING: usize = 4;

type Files<'a> = &'a [(&'a str, &'a str)];

/// A service with a Pull request open that turns the one list of Files into the other.
struct World {
    service: Service,
    _repository: Fixture,
    _data: Folder,
}

impl World {
    fn of(base: Files<'_>, head: Files<'_>) -> Self {
        Self::made(base, head, |data| Service::new(data, || ()))
    }

    fn with(base: Files<'_>, head: Files<'_>, opener: impl Opener + Send + Sync + 'static) -> Self {
        let make = |data| Service::with_opener(data, || (), opener);
        Self::made(base, head, make)
    }

    fn made(base: Files<'_>, head: Files<'_>, make: impl FnOnce(DataFolder) -> Service) -> Self {
        let files = |files: Files<'_>| {
            let files = files.iter().map(|(at, text)| FixtureFile::file(at, *text));
            files.collect::<Vec<_>>()
        };
        let mut repository = Fixture::new().unwrap();
        let base = repository.commit(&[], "base", &files(base)).unwrap();
        let head = repository.commit(&[&base], "head", &files(head)).unwrap();
        let data = Folder::new();
        let service = make(DataFolder::at(&data.0).unwrap());
        service.open_repository(repository.folder()).unwrap();
        service.open_pull_request(&head).unwrap();
        Self {
            service,
            _repository: repository,
            _data: data,
        }
    }

    /// What is printed of a Function in the open Pull request.
    fn printed(&self, path: &str, name: &str) -> Option<Vec<String>> {
        let (path, name) = (RepoPath::new(path), QualifiedName::new(name));
        let answer = crate::inside::open(&self.service, &path.unwrap(), &name.unwrap(), "a test");
        answer.unwrap().map(|answer| answer.lines)
    }
}

mod what_a_clone_lacks {
    use super::*;

    const ADVICE: &str = "A full clone has it: git fetch, with --unshallow if it is shallow";

    /// A Repository with three Commits, one after the other.
    fn three() -> (Fixture, [CommitId; 3]) {
        let mut repository = Fixture::new().unwrap();
        let mut commit = |parents: &[&CommitId], text: &str| {
            let files = [FixtureFile::file("a.rs", text)];
            repository.commit(parents, text, &files).unwrap()
        };
        let first = commit(&[], "one");
        let second = commit(&[&first], "two");
        let third = commit(&[&second], "three");
        (repository, [first, second, third])
    }

    fn of(number: u64, commit: CommitId) -> (String, CommitId) {
        (format!("#{number}"), commit)
    }

    fn unknown() -> CommitId {
        CommitId::new(&"a".repeat(40)).unwrap()
    }

    #[test]
    fn given_a_checkout_with_every_commit_then_nothing_is_missing_and_nothing_is_written() {
        let (repository, [_, second, third]) = three();
        let before = repository.contents().unwrap();
        let none: [&str; 0] = [];
        assert_eq!(
            missing(repository.folder(), &[of(2, second), of(3, third)]),
            none
        );
        assert_eq!(repository.contents().unwrap(), before);
    }

    #[test]
    fn given_commits_that_are_not_there_then_each_has_a_line_with_its_number() {
        let (repository, [_, second, _]) = three();
        let commits = [of(64, unknown()), of(2, second), of(538, unknown())];
        let lines = missing(repository.folder(), &commits);
        assert_eq!(
            lines,
            [64, 538].map(|number| format!(
                "#{number}: there is no Commit {:?}. {ADVICE}",
                unknown().to_string()
            ))
        );
    }

    /// As a shallow clone is: the Commit is there and names a parent that isn't.
    #[test]
    fn given_a_commit_without_its_base_then_the_base_is_missing() {
        let (repository, [_, second, third]) = three();
        repository
            .remove(&ObjectId::new(&second.to_string()))
            .unwrap();
        let lines = missing(repository.folder(), &[of(3, third)]);
        assert_eq!(
            lines,
            [format!(
                "#3: there is no Commit {:?}. {ADVICE}",
                second.to_string()
            )]
        );
    }

    #[test]
    fn given_a_bare_clone_then_it_says_so_and_what_to_do() {
        let (repository, [_, second, _]) = three();
        let bare = repository.folder().join(".git");
        let lines = missing(&bare, &[of(2, second), of(3, unknown())]);
        let expected =
            format!("{bare:?} is a bare clone. Orrery opens a checkout: clone it without --bare");
        assert_eq!(lines, [expected]);
    }

    #[test]
    fn given_a_folder_that_is_no_clone_or_isnt_there_then_that_is_the_one_line() {
        let folder = Folder::new();
        for folder in [folder.0.clone(), folder.0.join("none")] {
            let lines = missing(&folder, &[of(1, unknown()), of(2, unknown())]);
            let expected = format!("{} is not a git checkout", folder.display());
            assert_eq!(lines, [format!("{expected:?}")]);
        }
    }

    /// Each has only some of what a bare clone has, or what a checkout has beside it.
    #[test]
    fn given_a_folder_that_only_resembles_a_bare_clone_then_it_is_not_called_one() {
        for (head, objects, git) in [
            (true, false, false),
            (false, true, false),
            (true, true, true),
        ] {
            let folder = Folder::new();
            if head {
                fs::write(folder.0.join("HEAD"), "").unwrap();
            }
            for (name, is_there) in [("objects", objects), (".git", git)] {
                if is_there {
                    fs::create_dir(folder.0.join(name)).unwrap();
                }
            }
            let expected = format!("{} is not a git checkout", folder.0.display());
            let lines = missing(&folder.0, &[of(1, unknown())]);
            assert_eq!(lines, [format!("{expected:?}")], "{head} {objects} {git}");
        }
    }
}

mod what_is_not_as_written {
    use super::*;

    const FUNCTIONS: &[&str] = &[
        "crates/lending/src/loans.rs//Loans::may_borrow DocOnly",
        "crates/lending/src/loans.rs//fee Body",
    ];

    /// What the fixture has, but for its Functions.
    const WRITTEN: [(Name, &[&str]); 6] = [
        (Name::Files, &["code 1", "tests 5", "paper trail 4"]),
        (Name::Lines, &["+29 -15"]),
        (
            Name::LinesOfKinds,
            &["code +3 -6", "tests +17 -6", "paper trail +9 -3"],
        ),
        (Name::Steps, &["3"]),
        (Name::ChangedGroups, &["(root)", "Lending"]),
        (
            Name::Packages,
            &["the root 1", "crates: Crate 3", "web/packages: Npm 1"],
        ),
    ];

    fn opened_twice() -> [OpenedPullRequest; 2] {
        let fixture = PullRequestFixture::new().unwrap();
        let data = Folder::new();
        let open = || open_pull_request(fixture.repository.folder(), &fixture.head, &data.0);
        [open().unwrap(), open().unwrap()]
    }

    fn opened() -> OpenedPullRequest {
        let [first, _] = opened_twice();
        first
    }

    /// The names of the Functions of tests are long, so they are taken from what was found. Their
    /// number is written here.
    fn functions(opened: &OpenedPullRequest) -> Vec<String> {
        let found = differences(&[(Name::FunctionChanges, &[])], opened);
        let cut = |line: &String| line.split('"').nth(1).unwrap().to_owned();
        found.iter().map(cut).collect()
    }

    /// All that the map has in the File of the Function with such an id.
    fn functions_beside(
        opened: &mut OpenedPullRequest,
        is_it: impl Fn(&str) -> bool,
    ) -> &mut Vec<Function> {
        let groups = Arc::make_mut(&mut opened.world).groups.iter_mut();
        let mut files = groups.flat_map(|group| &mut group.files);
        let has_it = |file: &&mut File| {
            let mut functions = file.functions.iter();
            functions.any(|it| is_it(&it.thing.id.to_string()))
        };
        &mut files.find(has_it).unwrap().functions
    }

    #[test]
    fn given_what_the_fixture_has_then_there_is_no_difference() {
        let none: [&str; 0] = [];
        assert_eq!(differences(&WRITTEN, &opened()), none);
    }

    #[test]
    fn the_functions_are_told_by_file_name_and_edit_alike_from_the_steps_and_from_the_map() {
        let opened = opened();
        let all = functions(&opened);
        assert_eq!(all.len(), 8);
        assert!(FUNCTIONS.iter().all(|line| all.contains(&line.to_string())));
        for edit in [("Added", 3), ("Removed", 2), ("Body", 2), ("DocOnly", 1)] {
            let has = |line: &&String| line.ends_with(&format!(" {}", edit.0));
            assert_eq!(all.iter().filter(has).count(), edit.1, "{}", edit.0);
        }
        let all: Vec<&str> = all.iter().map(String::as_str).collect();
        let none: [&str; 0] = [];
        for name in [Name::FunctionChanges, Name::FunctionsOnMap] {
            assert_eq!(differences(&[(name, &all)], &opened), none);
        }
    }

    /// One that is other is one that is missing and one too many.
    #[test]
    fn given_one_line_that_is_other_then_both_are_told_for_every_name() {
        let opened = opened();
        for (name, lines) in WRITTEN {
            let mut other = lines.to_vec();
            let last = other.pop().unwrap();
            other.push("other 7");
            assert_eq!(
                differences(&[(name, &other)], &opened),
                [
                    format!("{name}: \"other 7\" is written, and was not found"),
                    format!("{name}: {last:?} was found, and is not written"),
                ]
            );
        }
    }

    #[test]
    fn given_a_line_twice_and_found_once_then_one_is_missing() {
        assert_eq!(
            differences(&[(Name::Steps, &["3", "3"])], &opened()),
            ["Steps: \"3\" is written, and was not found"]
        );
    }

    #[test]
    fn given_a_function_on_the_map_twice_and_written_once_then_one_is_too_many() {
        let mut opened = opened();
        let all = functions(&opened);
        let all: Vec<&str> = all.iter().map(String::as_str).collect();
        let is_fee = |line: &str| line.ends_with("//fee");
        let all_in_file = functions_beside(&mut opened, is_fee);
        let fee = all_in_file
            .iter()
            .find(|it| is_fee(&it.thing.id.to_string()));
        let fee = fee.unwrap().clone();
        all_in_file.push(fee);
        assert_eq!(
            differences(&[(Name::FunctionsOnMap, &all)], &opened),
            [format!(
                "Functions on the map: {:?} was found, and is not written",
                FUNCTIONS[1]
            )]
        );
    }

    #[test]
    fn given_a_function_that_came_or_is_gone_on_the_map_then_only_the_map_differs() {
        let mut opened = opened();
        let all = functions(&opened);
        let all: Vec<&str> = all.iter().map(String::as_str).collect();
        let written = [
            (Name::FunctionChanges, &*all),
            (Name::FunctionsOnMap, &*all),
        ];
        let is_fee = |line: &str| line.ends_with("//fee");
        let all_in_file = functions_beside(&mut opened, is_fee);
        let mut fees = all_in_file.iter_mut();
        let fee = fees.find(|it| is_fee(&it.thing.id.to_string())).unwrap();
        fee.thing.presence = Presence::OnlyHead;
        let gone = format!(
            "Functions on the map: {:?} is written, and was not found",
            FUNCTIONS[1]
        );
        assert_eq!(
            differences(&written, &opened),
            [
                gone.clone(),
                "Functions on the map: \"crates/lending/src/loans.rs//fee Added\" was found, and is not written".to_owned()
            ]
        );
        let all_in_file = functions_beside(&mut opened, is_fee);
        all_in_file.retain(|it| !is_fee(&it.thing.id.to_string()));
        assert_eq!(differences(&written, &opened), [gone]);
    }

    #[test]
    fn given_a_warning_then_it_is_a_difference_though_nothing_is_written_of_it() {
        let mut opened = opened();
        let warning = OpenWarning::StateSetAside("a\nb".into());
        opened.warnings.push(warning);
        assert_eq!(
            differences(&[], &opened),
            [r#"warnings: "StateSetAside(\"a\\nb\")" was found, and is not written"#]
        );
    }

    #[test]
    fn a_second_opening_that_parses_or_gives_another_answer_is_a_difference() {
        let [first, second] = opened_twice();
        let none: [&str; 0] = [];
        assert_eq!(differences_of_second(&first, &second), none);
        // The first opening parsed all there is, for both Commits.
        let parsed = first.run.index.parsed().get();
        assert!(parsed > 0);
        assert_eq!(
            differences_of_second(&second, &first),
            [format!("the second opening parsed {parsed} contents")]
        );
        let mut other = second;
        Arc::make_mut(&mut other.world).groups.pop();
        assert_eq!(
            differences_of_second(&first, &other),
            ["the second opening gave another answer than the first"]
        );
    }

    #[test]
    fn a_snapshot_with_other_files_or_one_that_is_parsed_again_is_a_difference() {
        let run = |files, parsed| SnapshotRun {
            files: FileCount::new(files),
            parsed: FileCount::new(parsed),
            ..SnapshotRun::default()
        };
        let none: [&str; 0] = [];
        assert_eq!(snapshot_differences(&run(3566, 9), &run(3566, 0)), none);
        assert_eq!(
            snapshot_differences(&run(3565, 9), &run(3565, 2)),
            [
                "3566 Files are written, and 3565 were found",
                "the second Snapshot parsed 2 contents"
            ]
        );
    }
}

mod how_it_ends {
    use super::*;

    /// What the whole run says of the fixture, as if these numbers of Steps were written.
    fn run_with(steps: &[&'static [(Name, &'static [&'static str])]]) -> Result<(), String> {
        let fixture = PullRequestFixture::new().unwrap();
        let commit: &str = fixture.head.to_string().leak();
        let all = steps.iter().zip(1..);
        let all: Vec<_> = all
            .map(|(lines, number)| Written {
                number,
                commit,
                lines,
                insides: &[],
            })
            .collect();
        run(&all, fixture.repository.folder(), &Folder::new().0)
    }

    /// The fixture never has as many Files as Polyphony, so that is always one.
    #[test]
    fn each_difference_of_each_pull_request_and_of_the_snapshot_counts() {
        const RIGHT: &[(Name, &[&str])] = &[(Name::Steps, &["3"])];
        const WRONG: &[(Name, &[&str])] = &[(Name::Steps, &["3", "4"])];
        let failed = |count| Err(format!("not as written: {count}"));
        assert_eq!(run_with(&[RIGHT, RIGHT]), failed(1));
        assert_eq!(run_with(&[WRONG, RIGHT]), failed(2));
        assert_eq!(run_with(&[RIGHT, WRONG]), failed(2));
        assert_eq!(run_with(&[WRONG, WRONG]), failed(3));
    }

    /// Each has its own Functions held against what is written of them.
    #[test]
    fn the_functions_of_each_pull_request_count_too() {
        const PATH: &str = "loans.rs";
        const fn of(name: &'static str, rows: &'static [&'static str]) -> WrittenInside {
            WrittenInside {
                path: PATH,
                name,
                shown: Shown::Floor,
                rows,
            }
        }
        const F: &[WrittenInside] = &[of("f", &["new: cube a [a]"])];
        const G: &[WrittenInside] = &[of("g", &["new: cube b [b]"])];
        let mut repository = Fixture::new().unwrap();
        let mut commit = |parents: &[&CommitId], text: &str| {
            let files = [FixtureFile::file(PATH, text)];
            repository.commit(parents, text, &files).unwrap()
        };
        let f = "fn f() {\n    a();\n}\n";
        let first = commit(&[], "");
        let second = commit(&[&first], f);
        let third = commit(&[&second], &format!("{f}fn g() {{\n    b();\n}}\n"));
        let of = |number, commit: &CommitId, insides| Written {
            number,
            commit: commit.to_string().leak(),
            lines: &[],
            insides,
        };
        for (insides, wrong) in [([F, G], 1), ([F, F], 2), ([G, G], 2), ([G, F], 3)] {
            let all = [of(1, &second, insides[0]), of(2, &third, insides[1])];
            assert_eq!(
                run(&all, repository.folder(), &Folder::new().0),
                Err(format!("not as written: {wrong}"))
            );
        }
    }

    #[test]
    fn given_a_clone_that_lacks_the_commits_then_it_fails_before_it_opens_anything() {
        let (repository, data) = (Fixture::new().unwrap(), Folder::new());
        assert_eq!(
            run(&crate::ALL, repository.folder(), &data.0),
            Err("missing: 4".to_owned())
        );
        assert_eq!(fs::read_dir(&data.0).unwrap().count(), 0);
    }

    #[test]
    fn it_ends_well_only_without_a_line() {
        assert_eq!(end(&[], "missing"), Ok(()));
        let failed = Err("missing: 1".to_owned());
        assert_eq!(end(&["a line".to_owned()], "missing"), failed);
    }
}
