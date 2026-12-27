//! What is read of a Commit, what is parsed for it and what the cache saves.
//!
//! Files and Functions are written as lines of text: `path content lines`, and `path name` with
//! the lines of the doc comment, the signature and the body, and `test` if it is one.
#![cfg(test)]

use std::collections::{BTreeMap, BTreeSet};
use std::fs;
use std::path::PathBuf;
use std::sync::atomic::{AtomicBool, AtomicU64, Ordering};
use std::sync::{Condvar, Mutex, Once};
use std::thread::{self, ThreadId};
use std::time::Duration;

use core_rules::model::{
    BlobId, CommitId, Function, Indexer, IndexerTag, LineRange, PackageKind, ParsedFile, RepoPath,
    Snapshot,
};
use git::fixtures::{Fixture, FixtureFile, ObjectId, ObjectKind};
use git::repo::{ByteCount, RepoError, Repository};
use index::functions::rust::RustIndexer;
use index::functions::typescript::TypeScriptIndexer;
use index::packages::is_manifest;
use proptest::prelude::*;
use service::snapshot::{
    Limits, ReadSnapshot, SnapshotError, SnapshotRun, read_snapshot, read_snapshot_with,
};
use store::cache::{Cache, CacheError, CacheKey};

type Opened = Result<Cache, CacheError>;

/// A folder of the test's own for the cache, removed with it.
struct Folder(PathBuf);

impl Folder {
    fn new() -> Self {
        static NEXT: AtomicU64 = AtomicU64::new(0);
        loop {
            let name = format!("orrery-s{}", NEXT.fetch_add(1, Ordering::Relaxed));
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

    fn cache(&self) -> Opened {
        Cache::open(&self.0)
    }
}

impl Drop for Folder {
    fn drop(&mut self) {
        let _ = fs::remove_dir_all(&self.0);
    }
}

/// The real Indexers behind one that notes each File it is given, and that can be told to have
/// no answer.
#[derive(Default)]
struct Noting {
    given: Mutex<Vec<String>>,
    has_no_answer: AtomicBool,
}

impl Noting {
    /// What it was given since this was last asked, by path.
    fn given(&self) -> Vec<String> {
        let mut given = std::mem::take(&mut *self.given.lock().unwrap());
        given.sort();
        given
    }

    fn read(&self, fixture: &Fixture, commit: &CommitId, cache: &mut Opened) -> ReadSnapshot {
        let repository = Repository::open(fixture.folder()).unwrap();
        read_snapshot_with(&repository, commit, cache, &[self], Limits::default()).unwrap()
    }
}

impl Indexer for Noting {
    fn tag(&self, path: &RepoPath) -> Option<IndexerTag> {
        RustIndexer
            .tag(path)
            .or_else(|| TypeScriptIndexer.tag(path))
    }

    fn parse(&self, path: &RepoPath, bytes: &[u8]) -> Option<ParsedFile> {
        self.given.lock().unwrap().push(path.to_string());
        if self.has_no_answer.load(Ordering::Relaxed) {
            return None;
        }
        match RustIndexer.tag(path) {
            Some(_) => RustIndexer.parse(path, bytes),
            None => TypeScriptIndexer.parse(path, bytes),
        }
    }
}

fn path(text: &str) -> RepoPath {
    RepoPath::new(text).unwrap()
}

fn read(fixture: &Fixture, commit: &CommitId) -> Result<ReadSnapshot, SnapshotError> {
    let folder = Folder::new();
    let repository = Repository::open(fixture.folder()).unwrap();
    read_snapshot(&repository, commit, &mut folder.cache())
}

fn files(snapshot: &Snapshot) -> Vec<String> {
    let files = snapshot.files().iter();
    files
        .map(|file| {
            format!(
                "{} {:?} {}",
                file.path(),
                file.content(),
                file.lines().get()
            )
        })
        .collect()
}

fn functions(snapshot: &Snapshot) -> Vec<String> {
    snapshot.functions().iter().map(function).collect()
}

fn function(function: &Function) -> String {
    let part = |name: &str, lines: Option<LineRange>| match lines {
        Some(lines) => format!(" {name} {}-{}", lines.first().get(), lines.last().get()),
        None => String::new(),
    };
    [
        format!("{} {}", function.id.path, function.id.name),
        part("doc", function.lines.doc()),
        part("signature", function.lines.signature()),
        part("body", function.lines.body()),
        if function.is_test { " test" } else { "" }.to_owned(),
    ]
    .concat()
}

fn problems(snapshot: &Snapshot) -> Vec<String> {
    let problems = snapshot.problems().iter();
    problems
        .map(|problem| format!("{}: {} ({})", problem.place, problem.what, problem.count))
        .collect()
}

/// Files, contents read, contents parsed, contents from the cache.
fn numbers(run: &SnapshotRun) -> [u64; 4] {
    [run.files, run.read, run.parsed, run.cached].map(|count| count.get())
}

/// Takes these blobs out of the Repository.
fn take_away<'a>(fixture: &Fixture, blobs: impl IntoIterator<Item = &'a BlobId>) {
    for blob in blobs.into_iter().collect::<BTreeSet<_>>() {
        fixture.remove(&ObjectId::new(blob.as_str())).unwrap();
    }
}

const RUST: &str = "\
/// Doubles it.
pub fn double(n: u32) -> u32 {
    n * 2
}

#[test]
fn doubles() {
    assert_eq!(double(2), 4);
}
";

const TYPESCRIPT: &str = "\
export function open(path: string): void {
  close(path);
}
";

const TSX: &str = "\
export const View = () => {
  return <p>hello</p>;
};
";

/// A Commit with a crate, an npm package and a File of every kind.
fn everything(rust: &str) -> Vec<FixtureFile> {
    let submodule = CommitId::new(&"5".repeat(40)).unwrap();
    vec![
        FixtureFile::file("Cargo.toml", "[workspace]\nmembers = [\"crates/*\"]\n"),
        FixtureFile::file("README.md", "# A title\n\nno newline at the end"),
        FixtureFile::file("at-the-limit.txt", "\n".repeat(2_000_000)),
        FixtureFile::file("crates/a/Cargo.toml", "[package]\nname = \"a\"\n"),
        FixtureFile::file("crates/a/src/lib.rs", rust),
        FixtureFile::file("empty.rs", ""),
        FixtureFile::file("image.png", b"\x89PNG\n\0\n"),
        FixtureFile::link("link.rs", "crates/a/src/lib.rs"),
        FixtureFile::file("over-the-limit.ts", "\n".repeat(2_000_001)),
        FixtureFile::file("pnpm-workspace.yaml", "packages:\n  - web\n"),
        FixtureFile::executable("run.sh", "#!/bin/sh\necho hello\n"),
        FixtureFile::submodule("vendor.ts", &submodule),
        FixtureFile::file("web/package.json", "{ \"name\": \"@x/web\" }\n"),
        FixtureFile::file("web/src/app.ts", TYPESCRIPT),
        FixtureFile::file("web/src/view.tsx", TSX),
    ]
}

mod security {
    use super::*;

    #[test]
    fn given_a_repository_when_its_snapshot_is_read_then_nothing_in_its_folder_has_changed() {
        let mut fixture = Fixture::new().unwrap();
        let commit = fixture.commit(&[], "all", &everything(RUST)).unwrap();
        let before = fixture.contents().unwrap();
        read(&fixture, &commit).unwrap();
        assert!(fixture.contents().unwrap() == before);
    }

    /// Neither is followed, wherever it points, and a manifest is no different.
    #[test]
    fn given_links_and_submodules_with_the_names_of_manifests_then_none_is_read() {
        let mut fixture = Fixture::new().unwrap();
        let submodule = CommitId::new(&"5".repeat(40)).unwrap();
        let manifests = [
            FixtureFile::link("Cargo.toml", "/etc/passwd"),
            FixtureFile::submodule("a/Cargo.toml", &submodule),
        ];
        let commit = fixture.commit(&[], "links", &manifests).unwrap();
        let given = read(&fixture, &commit).unwrap();
        let expected = ["Cargo.toml Link 0", "a/Cargo.toml Submodule 0"];
        assert_eq!(files(&given.snapshot), expected);
        let expected =
            ["Cargo.toml", "a/Cargo.toml"].map(|at| format!("{at}: it was not read (1)"));
        assert_eq!(problems(&given.snapshot), expected);
        assert_eq!(numbers(&given.run), [2, 0, 0, 0]);
    }

    #[test]
    fn given_names_and_words_of_a_repository_then_its_log_line_holds_none_of_them() {
        listen();
        let mut fixture = Fixture::new().unwrap();
        let named = [
            FixtureFile::file("secret-path\n.rs", "fn secret_word() {}\n"),
            FixtureFile::file("secret/Cargo.toml", "secret-key ="),
        ];
        let commit = fixture.commit(&[], "secret title", &named).unwrap();
        read(&fixture, &commit).unwrap();
        let lines = lines_about(&commit);
        assert_eq!(lines.len(), 1);
        assert!(!lines[0].contains("secret"), "{}", lines[0]);
        assert!(!lines[0].contains('\n'));
        // Nor does any line that doesn't name the Commit.
        let all = LINES.0.lock().unwrap();
        assert!(all.iter().all(|line| !line.contains("secret")));
    }
}

mod contents {
    use super::*;

    #[test]
    fn the_packages_files_and_functions_of_a_commit_are_those_written_here() {
        let mut fixture = Fixture::new().unwrap();
        let commit = fixture.commit(&[], "all", &everything(RUST)).unwrap();
        let given = read(&fixture, &commit).unwrap();
        let snapshot = &given.snapshot;
        assert_eq!(snapshot.commit(), &commit);
        let packages = snapshot.packages().iter();
        let packages: Vec<_> = packages
            .map(|package| (package.root().to_string(), package.name(), package.kind()))
            .collect();
        assert_eq!(
            packages,
            [
                (String::new(), "(root)", PackageKind::Root),
                ("crates/a".to_owned(), "a", PackageKind::Crate),
                ("web".to_owned(), "@x/web", PackageKind::Npm),
            ]
        );
        assert_eq!(
            files(snapshot),
            [
                "Cargo.toml Text 2",
                "README.md Text 3",
                "at-the-limit.txt Text 2000000",
                "crates/a/Cargo.toml Text 2",
                "crates/a/src/lib.rs Text 9",
                "empty.rs Text 0",
                "image.png Binary 0",
                "link.rs Link 0",
                "over-the-limit.ts TooLarge 0",
                "pnpm-workspace.yaml Text 2",
                "run.sh Text 2",
                "vendor.ts Submodule 0",
                "web/package.json Text 1",
                "web/src/app.ts Text 3",
                "web/src/view.tsx Text 3",
            ]
        );
        assert_eq!(
            functions(snapshot),
            [
                "crates/a/src/lib.rs double doc 1-1 signature 2-2 body 3-4",
                "crates/a/src/lib.rs doubles signature 6-7 body 8-9 test",
                "web/src/app.ts open signature 1-1 body 2-3",
                "web/src/view.tsx View signature 1-1 body 2-3",
            ]
        );
        assert_eq!(problems(snapshot), [""; 0]);
        assert!(given.without_functions.is_empty() && given.read_in_part.is_empty());
        // Of the 13 contents, 4 are Rust or TypeScript and small enough. The 4 manifests are
        // read once more.
        assert_eq!(numbers(&given.run), [15, 17, 4, 0]);
    }

    /// The first thing anybody sees of a new Repository.
    #[test]
    fn a_commit_without_files_has_the_root_package_and_nothing_else() {
        let mut fixture = Fixture::new().unwrap();
        let commit = fixture.commit(&[], "empty", &[]).unwrap();
        let given = read(&fixture, &commit).unwrap();
        assert_eq!(given.snapshot.packages().iter().count(), 1);
        assert!(given.snapshot.files().is_empty());
        assert!(given.snapshot.functions().is_empty());
        assert!(given.snapshot.problems().is_empty());
        assert_eq!(numbers(&given.run), [0; 4]);
    }

    #[test]
    fn each_file_keeps_the_id_of_its_own_blob() {
        let mut fixture = Fixture::new().unwrap();
        let commit = fixture.commit(&[], "all", &everything(RUST)).unwrap();
        let given = read(&fixture, &commit).unwrap();
        let repository = Repository::open(fixture.folder()).unwrap();
        let tree = repository.tree(&commit).unwrap();
        let listed: Vec<_> = tree.files.iter().map(|f| (&f.path, &f.blob)).collect();
        let files: Vec<_> = given
            .snapshot
            .files()
            .iter()
            .map(|f| (f.path(), f.blob()))
            .collect();
        assert_eq!(files, listed);
    }

    #[test]
    fn problems_of_the_tree_the_manifests_and_the_parsers_are_all_told() {
        let mut fixture = Fixture::new().unwrap();
        let blob = |bytes: &[u8]| fixture.object(ObjectKind::Blob, bytes).unwrap();
        // One place that can't be parsed, and three.
        let one = blob(b"fn f() {}\n)\n");
        let three = blob(b"fn f() {}\n)\nfn g() {}\n)\nfn h() {}\n)\n");
        let manifest = blob(b"[workspace");
        let tree = fixture
            .tree(&[
                ("100644", b"..", &one),
                ("100644", b"Cargo.toml", &manifest),
                ("100644", b"one.rs", &one),
                ("100644", b"three.rs", &three),
            ])
            .unwrap();
        let commit = fixture.commit_of(&tree, &[], "broken").unwrap();
        let given = read(&fixture, &commit).unwrap();
        assert_eq!(
            problems(&given.snapshot),
            [
                "Cargo.toml: it does not parse (1)",
                "..: left out: it is not one path inside the Repository (1)",
                "one.rs: places in it could not be parsed (1)",
                "three.rs: places in it could not be parsed (3)",
            ]
        );
        let expected = ["Cargo.toml Text 1", "one.rs Text 2", "three.rs Text 6"];
        assert_eq!(files(&given.snapshot), expected);
        // What could be parsed is there, so nothing is missing without a word.
        assert_eq!(given.snapshot.functions().len(), 4);
        assert!(given.without_functions.is_empty());
        // Neither the entry that was left out nor the manifest is a File read in part.
        let expected = BTreeSet::from([path("one.rs"), path("three.rs")]);
        assert_eq!(given.read_in_part, expected);
    }

    #[test]
    fn a_file_of_which_a_place_cant_be_parsed_is_read_in_part_also_from_the_cache() {
        let (mut fixture, folder) = (Fixture::new().unwrap(), Folder::new());
        let files = [
            ("binary.rs", &b"fn f() {}\n)\n\0"[..]),
            ("broken.rs", b"fn f() {}\n)\n"),
            ("broken.ts", b"function f() {}\n)\n"),
            ("copy/broken.rs", b"fn f() {}\n)\n"),
            ("other.py", b"def f(:\n)\n"),
            ("sound.rs", b"fn f() {}\n"),
        ];
        let files = files.map(|(path, text)| FixtureFile::file(path, text));
        let commit = fixture.commit(&[], "six", &files).unwrap();
        let repository = Repository::open(fixture.folder()).unwrap();
        let expected = ["broken.rs", "broken.ts", "copy/broken.rs"].map(path);
        for parsed in [4, 0] {
            let given = read_snapshot(&repository, &commit, &mut folder.cache()).unwrap();
            assert_eq!(given.run.parsed.get(), parsed);
            assert_eq!(given.read_in_part, BTreeSet::from(expected.clone()));
            assert!(given.without_functions.is_empty());
        }
    }

    #[test]
    fn a_manifest_that_is_too_large_is_a_problem_and_one_that_can_be_run_is_read() {
        let mut fixture = Fixture::new().unwrap();
        let workspace = "[workspace]\nmembers = [\"a\", \"b\"]\n";
        let large = "[package]\nname = \"b\"\n#".to_owned() + &"x".repeat(2_000_000);
        let manifests = [
            FixtureFile::executable("Cargo.toml", workspace),
            FixtureFile::executable("a/Cargo.toml", "[package]\nname = \"a\"\n"),
            FixtureFile::file("b/Cargo.toml", large),
        ];
        let commit = fixture.commit(&[], "manifests", &manifests).unwrap();
        let snapshot = read(&fixture, &commit).unwrap().snapshot;
        let names: Vec<_> = snapshot.packages().iter().map(|p| p.name()).collect();
        assert_eq!(names, ["(root)", "a"]);
        assert_eq!(problems(&snapshot), ["b/Cargo.toml: it was not read (1)"]);
    }

    #[test]
    fn given_an_unknown_commit_or_a_missing_object_then_the_error_says_which() {
        let mut fixture = Fixture::new().unwrap();
        let unknown = CommitId::new(&"1".repeat(40)).unwrap();
        let expected = SnapshotError::Repo(RepoError::UnknownCommit(unknown.to_string()));
        assert_eq!(read(&fixture, &unknown).unwrap_err(), expected);

        let gone = ObjectId::new(&"2".repeat(40));
        let expected = SnapshotError::Repo(RepoError::MissingObject(gone.to_string()));
        for (mode, name) in [
            ("40000", "folder"),
            ("100644", "a.rs"),
            ("100644", "a.txt"),
            ("100644", "package.json"),
        ] {
            let tree = fixture.tree(&[(mode, name.as_bytes(), &gone)]).unwrap();
            let commit = fixture.commit_of(&tree, &[], "lacks one").unwrap();
            assert_eq!(read(&fixture, &commit).unwrap_err(), expected, "{name}");
        }
    }

    /// Its lines are in the cache, so it is asked for only as a manifest.
    #[test]
    fn given_a_manifest_that_went_missing_after_its_lines_were_stored_then_that_is_an_error() {
        let (mut fixture, folder) = (Fixture::new().unwrap(), Folder::new());
        let manifest = [FixtureFile::file("package.json", "{}")];
        let commit = fixture.commit(&[], "one", &manifest).unwrap();
        let repository = Repository::open(fixture.folder()).unwrap();
        let given = read_snapshot(&repository, &commit, &mut folder.cache()).unwrap();
        let blob = given.snapshot.files()[0].blob();
        take_away(&fixture, [blob]);
        let given = read_snapshot(&repository, &commit, &mut folder.cache());
        let expected = SnapshotError::Repo(RepoError::MissingObject(blob.to_string()));
        assert_eq!(given.unwrap_err(), expected);
    }
}

mod what_is_parsed {
    use super::*;

    #[test]
    fn a_base_is_parsed_whole_and_a_head_with_one_changed_file_parses_that_one() {
        let (mut fixture, folder) = (Fixture::new().unwrap(), Folder::new());
        let base = fixture.commit(&[], "base", &everything(RUST)).unwrap();
        let changed = everything(&RUST.replace("n * 2", "n + n"));
        let head = fixture.commit(&[&base], "head", &changed).unwrap();
        let (indexer, mut cache) = (Noting::default(), folder.cache());

        let first = indexer.read(&fixture, &base, &mut cache);
        let parsed = [
            "crates/a/src/lib.rs",
            "empty.rs",
            "web/src/app.ts",
            "web/src/view.tsx",
        ];
        assert_eq!(indexer.given(), parsed);
        assert_eq!(numbers(&first.run), [15, 17, 4, 0]);

        let second = indexer.read(&fixture, &head, &mut cache);
        assert_eq!(indexer.given(), ["crates/a/src/lib.rs"]);
        // That File and the 4 manifests.
        assert_eq!(numbers(&second.run), [15, 5, 1, 12]);
        assert_eq!(functions(&second.snapshot), functions(&first.snapshot));
    }

    #[test]
    fn a_second_snapshot_equals_the_first_with_every_blob_but_the_manifests_gone() {
        let (mut fixture, folder) = (Fixture::new().unwrap(), Folder::new());
        let commit = fixture.commit(&[], "all", &everything(RUST)).unwrap();
        let indexer = Noting::default();
        let first = indexer.read(&fixture, &commit, &mut folder.cache());
        indexer.given();

        let submodule = path("vendor.ts");
        let files = first.snapshot.files().iter();
        let others = files.filter(|f| !is_manifest(f.path()) && f.path() != &submodule);
        take_away(&fixture, others.map(|file| file.blob()));
        let second = indexer.read(&fixture, &commit, &mut folder.cache());
        assert_eq!(second.snapshot, first.snapshot);
        assert_eq!(indexer.given(), [""; 0]);
        assert_eq!(numbers(&second.run), [15, 4, 0, 13]);
    }

    #[test]
    fn one_blob_at_many_paths_is_read_and_parsed_once_for_each_indexer() {
        let (mut fixture, folder) = (Fixture::new().unwrap(), Folder::new());
        let source = "function g() {}\nfunction h() {}\n";
        let same = ["a.rs", "b/a.rs", "c.ts", "d.txt", "e.md"];
        let same = same.map(|path| FixtureFile::file(path, source));
        let commit = fixture.commit(&[], "same", &same).unwrap();
        let indexer = Noting::default();
        let given = indexer.read(&fixture, &commit, &mut folder.cache());
        assert_eq!(indexer.given(), ["a.rs", "c.ts"]);
        assert_eq!(numbers(&given.run), [5, 3, 2, 0]);
        // To Rust they are no Functions.
        let functions = given.snapshot.functions_in(&path("c.ts"));
        assert_eq!(functions.len(), 2);
        assert_eq!(given.snapshot.functions(), functions);
        let broken: Vec<_> = given
            .snapshot
            .problems()
            .iter()
            .map(|p| &*p.place)
            .collect();
        assert_eq!(broken, ["a.rs", "b/a.rs"]);
        let again = indexer.read(&fixture, &commit, &mut folder.cache());
        assert_eq!(numbers(&again.run), [5, 0, 0, 3]);
        assert_eq!(again.snapshot, given.snapshot);
    }

    #[test]
    fn the_first_indexer_that_knows_a_path_gets_the_file() {
        struct Never;
        impl Indexer for Never {
            fn tag(&self, path: &RepoPath) -> Option<IndexerTag> {
                RustIndexer.tag(path)
            }
            fn parse(&self, _: &RepoPath, _: &[u8]) -> Option<ParsedFile> {
                panic!("it comes second")
            }
        }
        let (mut fixture, folder) = (Fixture::new().unwrap(), Folder::new());
        let files = [FixtureFile::file("a.rs", RUST)];
        let commit = fixture.commit(&[], "one", &files).unwrap();
        let repository = Repository::open(fixture.folder()).unwrap();
        let indexers: [&(dyn Indexer + Sync); 3] = [&TypeScriptIndexer, &RustIndexer, &Never];
        let given = read_snapshot_with(
            &repository,
            &commit,
            &mut folder.cache(),
            &indexers,
            Limits::default(),
        );
        assert_eq!(given.unwrap().snapshot.functions().len(), 2);
    }

    #[test]
    fn given_no_answer_then_the_file_has_its_lines_and_is_named_and_the_next_snapshot_parses_it() {
        let (mut fixture, folder) = (Fixture::new().unwrap(), Folder::new());
        let three = [("a.rs", RUST), ("b.rs", RUST), ("c.md", "text\n")];
        let three = three.map(|(path, text)| FixtureFile::file(path, text));
        let commit = fixture.commit(&[], "three", &three).unwrap();
        let (indexer, mut cache) = (Noting::default(), folder.cache());
        indexer.has_no_answer.store(true, Ordering::Relaxed);
        // The first time the text isn't in the cache yet either.
        for (read, cached) in [(2, 0), (1, 1)] {
            let given = indexer.read(&fixture, &commit, &mut cache);
            assert_eq!(indexer.given(), ["a.rs"]);
            let expected = ["a.rs Text 9", "b.rs Text 9", "c.md Text 1"];
            assert_eq!(files(&given.snapshot), expected);
            assert_eq!(functions(&given.snapshot), [""; 0]);
            let missing = "its Functions are missing: there was no thread to parse it on (1)";
            let expected = ["a.rs", "b.rs"].map(|at| format!("{at}: {missing}"));
            assert_eq!(problems(&given.snapshot), expected);
            let expected = BTreeSet::from([path("a.rs"), path("b.rs")]);
            assert_eq!(given.without_functions, expected);
            assert_eq!(given.read_in_part, expected);
            assert_eq!(numbers(&given.run), [3, read, 1, cached]);
        }

        indexer.has_no_answer.store(false, Ordering::Relaxed);
        let given = indexer.read(&fixture, &commit, &mut cache);
        assert_eq!(given.snapshot.functions().len(), 4);
        assert_eq!(problems(&given.snapshot), [""; 0]);
        assert!(given.without_functions.is_empty());
        assert!(given.read_in_part.is_empty());
        assert_eq!(numbers(&given.run), [3, 1, 1, 1]);
    }

    /// A tree lists neither, so without them in the cache they would come back as text.
    #[test]
    fn a_binary_and_a_too_large_file_are_kept_in_the_cache_as_what_they_are() {
        let (mut fixture, folder) = (Fixture::new().unwrap(), Folder::new());
        let commit = fixture.commit(&[], "all", &everything(RUST)).unwrap();
        let given = Noting::default().read(&fixture, &commit, &mut folder.cache());
        let key = |at: &str, tag| CacheKey {
            blob: given.snapshot.file(&path(at)).unwrap().blob().clone(),
            tag,
        };
        let binary = key("image.png", IndexerTag::plain());
        let typescript = TypeScriptIndexer.tag(&path("a.ts")).unwrap();
        let too_large = key("over-the-limit.ts", typescript);
        let stored = folder.cache().unwrap().get([&binary, &too_large]).unwrap();
        let expected = [
            (binary, ParsedFile::plain(b"\0")),
            (too_large, ParsedFile::too_large()),
        ];
        assert_eq!(stored, BTreeMap::from(expected));
    }
}

mod a_cache_that_fails {
    use super::*;

    const JOURNAL: &str = "cache.sqlite-journal";

    /// Everything but the problem of the cache is as it would be with one that works.
    fn is_complete(given: &ReadSnapshot, folder: &Folder, commit: &CommitId, fixture: &Fixture) {
        let expected = read(fixture, commit).unwrap();
        let expected = &expected.snapshot;
        assert_eq!(given.snapshot.packages(), expected.packages());
        assert_eq!(given.snapshot.files(), expected.files());
        assert_eq!(given.snapshot.functions(), expected.functions());
        assert!(given.without_functions.is_empty());
        let [problem] = given.snapshot.problems() else {
            panic!("{:?}", given.snapshot.problems());
        };
        let reason = problem.what.strip_prefix("the cache can't be used: ");
        assert!(reason.is_some_and(|reason| !reason.is_empty()));
        assert_eq!(problem.place, folder.0.display().to_string());
        assert_eq!(problem.count.get(), 1);
    }

    fn with_everything() -> (Fixture, CommitId, Folder) {
        let mut fixture = Fixture::new().unwrap();
        let commit = fixture.commit(&[], "all", &everything(RUST)).unwrap();
        (fixture, commit, Folder::new())
    }

    #[test]
    fn given_one_that_cant_be_opened_then_the_snapshot_is_complete_and_says_so() {
        let (fixture, commit, folder) = with_everything();
        fs::create_dir(folder.0.join("cache.sqlite")).unwrap();
        let (indexer, mut cache) = (Noting::default(), folder.cache());
        // The next Snapshot has the same handle and has to say it too.
        for _ in 0..2 {
            let given = indexer.read(&fixture, &commit, &mut cache);
            is_complete(&given, &folder, &commit, &fixture);
            assert_eq!(numbers(&given.run), [15, 17, 4, 0]);
        }
    }

    #[test]
    fn given_one_that_cant_be_read_then_all_is_parsed_and_its_error_stays_in_its_place() {
        let (fixture, commit, folder) = with_everything();
        let indexer = Noting::default();
        let mut cache = folder.cache();
        indexer.read(&fixture, &commit, &mut cache);
        fs::create_dir(folder.0.join(JOURNAL)).unwrap();
        let given = indexer.read(&fixture, &commit, &mut cache);
        is_complete(&given, &folder, &commit, &fixture);
        assert_eq!(numbers(&given.run), [15, 17, 4, 0]);

        // It isn't tried again, though now it would work. Opened anew, it does.
        fs::remove_dir(folder.0.join(JOURNAL)).unwrap();
        assert!(cache.is_err());
        let given = indexer.read(&fixture, &commit, &mut cache);
        is_complete(&given, &folder, &commit, &fixture);
        let given = indexer.read(&fixture, &commit, &mut folder.cache());
        assert_eq!(numbers(&given.run), [15, 4, 0, 13]);
        assert!(given.snapshot.problems().is_empty());
    }

    /// Nothing is stored here, so the reading alone has to tell.
    #[test]
    fn given_one_that_cant_be_read_and_nothing_to_store_then_a_problem_says_so() {
        let (mut fixture, folder) = (Fixture::new().unwrap(), Folder::new());
        let files = [FixtureFile::file("a.rs", RUST)];
        let commit = fixture.commit(&[], "one", &files).unwrap();
        let indexer = Noting::default();
        indexer.has_no_answer.store(true, Ordering::Relaxed);
        let mut cache = folder.cache();
        assert!(cache.is_ok());
        fs::create_dir(folder.0.join(JOURNAL)).unwrap();
        let given = indexer.read(&fixture, &commit, &mut cache);
        assert!(cache.is_err());
        let problems = problems(&given.snapshot);
        let said = problems
            .iter()
            .filter(|p| p.contains("the cache can't be used: "));
        assert_eq!((problems.len(), said.count()), (2, 1));
    }

    /// Something gets in the way after the cache was read and before it is written.
    #[test]
    fn given_one_that_cant_be_written_then_the_snapshot_is_complete_and_nothing_is_stored() {
        struct InTheWay(PathBuf);
        impl Indexer for InTheWay {
            fn tag(&self, path: &RepoPath) -> Option<IndexerTag> {
                RustIndexer.tag(path)
            }
            fn parse(&self, path: &RepoPath, bytes: &[u8]) -> Option<ParsedFile> {
                fs::create_dir(&self.0).unwrap();
                RustIndexer.parse(path, bytes)
            }
        }
        let (mut fixture, folder) = (Fixture::new().unwrap(), Folder::new());
        let one = [FixtureFile::file("a.rs", RUST)];
        let commit = fixture.commit(&[], "one", &one).unwrap();
        let journal = folder.0.join(JOURNAL);
        let repository = Repository::open(fixture.folder()).unwrap();
        let (indexer, mut cache) = (InTheWay(journal.clone()), folder.cache());
        let limits = Limits::default();
        let given = read_snapshot_with(&repository, &commit, &mut cache, &[&indexer], limits);
        is_complete(&given.unwrap(), &folder, &commit, &fixture);
        assert!(cache.is_err());

        fs::remove_dir(journal).unwrap();
        let again = Noting::default().read(&fixture, &commit, &mut folder.cache());
        assert_eq!(numbers(&again.run), [1, 1, 1, 0]);
    }
}

/// Reads a Snapshot with a new cache and with these limits.
fn read_within(fixture: &Fixture, commit: &CommitId, limits: Limits) -> ReadSnapshot {
    let folder = Folder::new();
    let repository = Repository::open(fixture.folder()).unwrap();
    let indexers: [&(dyn Indexer + Sync); 2] = [&RustIndexer, &TypeScriptIndexer];
    let cache = &mut folder.cache();
    read_snapshot_with(&repository, commit, cache, &indexers, limits).unwrap()
}

fn functions_within(bytes: usize) -> Limits {
    Limits {
        functions: ByteCount::new(bytes as u64),
        ..Limits::default()
    }
}

fn manifests_within(bytes: usize) -> Limits {
    Limits {
        manifests: ByteCount::new(bytes as u64),
        ..Limits::default()
    }
}

mod security_limits {
    use super::*;

    const LEFT_OUT: &str =
        ".: Files are without their Functions: those of all Files take too much memory";

    /// Each Commit fits exactly, and has one File too many with a byte less.
    #[test]
    fn given_functions_and_problems_past_the_limit_then_the_file_has_its_lines_and_is_named() {
        let long = "p".repeat(3_999) + "/a.rs";
        let two = "fn one() {}\nfn eleven() {}\n";
        let cases = [
            // Two Functions: each its name, its path and 100.
            (vec![("a.rs", two)], 3 + 6 + 2 * 104),
            (vec![(&*long, two)], 3 + 6 + 2 * 4_104),
            // One blob at three paths of 1, 2 and 3 letters and an ending.
            (
                vec![("a.rs", two), ("bb.rs", two), ("ccc.rs", two)],
                3 * 217 + 2 * 3,
            ),
            // A problem and no Function.
            (vec![("a.rs", ")\n")], 104),
            (vec![("a.rs", ")\n"), ("b.rs", ")\n")], 208),
            // Both.
            (vec![("a.rs", "fn f() {}\n)\n")], 105 + 104),
        ];
        for (files, exactly) in cases {
            let mut fixture = Fixture::new().unwrap();
            let written: Vec<_> = files
                .iter()
                .map(|(path, text)| FixtureFile::file(path, text))
                .collect();
            let commit = fixture.commit(&[], "one", &written).unwrap();
            let whole = read_within(&fixture, &commit, Limits::default());
            assert!(whole.without_functions.is_empty());
            let exact = read_within(&fixture, &commit, functions_within(exactly));
            assert_eq!(exact.snapshot, whole.snapshot);

            let less = read_within(&fixture, &commit, functions_within(exactly - 1));
            assert_eq!(less.snapshot.files(), whole.snapshot.files());
            // The paths of one blob are taken in their order.
            let last = path(files.last().unwrap().0);
            assert_eq!(less.without_functions, BTreeSet::from([last.clone()]));
            let mut in_part = whole.read_in_part.clone();
            in_part.insert(last.clone());
            assert_eq!(less.read_in_part, in_part);
            let others = whole.snapshot.functions().iter();
            let others: Vec<_> = others.filter(|f| f.id.path != last).cloned().collect();
            assert_eq!(less.snapshot.functions(), others);
            let named: Vec<_> = problems(&less.snapshot)
                .into_iter()
                .filter(|problem| !problem.starts_with("a.rs: places"))
                .collect();
            assert_eq!(named, [format!("{LEFT_OUT} (1)")]);
        }
    }

    #[test]
    fn given_a_file_that_does_not_fit_then_a_smaller_one_after_it_is_still_taken() {
        let mut fixture = Fixture::new().unwrap();
        let large = (0..8).map(|n| {
            (
                format!("large{n}.rs"),
                format!("fn f() {{}} // {n}\nfn g() {{}}\n"),
            )
        });
        let small = ("small.rs".to_owned(), "fn f() {}\n".to_owned());
        let files: Vec<_> = large
            .chain([small])
            .map(|(path, text)| FixtureFile::file(&path, text))
            .collect();
        let commit = fixture.commit(&[], "nine", &files).unwrap();
        let given = read_within(&fixture, &commit, functions_within(109));
        assert_eq!(given.snapshot.functions().len(), 1);
        assert_eq!(given.snapshot.functions()[0].id.path, path("small.rs"));
        assert_eq!(problems(&given.snapshot), [format!("{LEFT_OUT} (8)")]);
        assert_eq!(given.without_functions.len(), 8);
        // They are taken by their ids, and one that is too large does come first.
        let small = given.snapshot.file(&path("small.rs")).unwrap().blob();
        assert!(
            given
                .snapshot
                .files()
                .iter()
                .any(|file| file.blob() < small)
        );
    }

    #[test]
    fn given_one_blob_whose_first_path_does_not_fit_then_a_shorter_one_after_it_is_still_taken() {
        let mut fixture = Fixture::new().unwrap();
        let files = ["long.rs", "z.rs"].map(|path| FixtureFile::file(path, "fn f() {}\n"));
        let commit = fixture.commit(&[], "two", &files).unwrap();
        let given = read_within(&fixture, &commit, functions_within(1 + 100 + 4));
        assert_eq!(given.snapshot.files().len(), 2);
        assert_eq!(given.without_functions, BTreeSet::from([path("long.rs")]));
        let [function] = given.snapshot.functions() else {
            panic!("{:?}", given.snapshot.functions());
        };
        assert_eq!(function.id.path, path("z.rs"));
    }

    #[test]
    fn given_no_answer_and_no_room_then_the_file_is_counted_once() {
        let (mut fixture, folder) = (Fixture::new().unwrap(), Folder::new());
        let files = [FixtureFile::file("a.rs", RUST)];
        let commit = fixture.commit(&[], "one", &files).unwrap();
        let indexer = Noting::default();
        indexer.has_no_answer.store(true, Ordering::Relaxed);
        let repository = Repository::open(fixture.folder()).unwrap();
        for (bytes, whose) in [(104, "a.rs: its Functions are missing"), (103, LEFT_OUT)] {
            let cache = &mut folder.cache();
            let limits = functions_within(bytes);
            let given = read_snapshot_with(&repository, &commit, cache, &[&indexer], limits);
            let given = given.unwrap();
            assert_eq!(given.without_functions, BTreeSet::from([path("a.rs")]));
            let problems = problems(&given.snapshot);
            assert_eq!(problems.len(), 1);
            assert!(problems[0].starts_with(whose), "{problems:?}");
        }
    }

    /// What a manifest takes from the limit.
    fn cost((path, text): &(String, String)) -> usize {
        1_000 + 10 * path.len() + text.len()
    }

    fn commit(fixture: &mut Fixture, manifests: &[(String, String)]) -> CommitId {
        let files = manifests.iter();
        let files: Vec<_> = files
            .map(|(path, text)| FixtureFile::file(path, text))
            .collect();
        fixture.commit(&[], "manifests", &files).unwrap()
    }

    const UNREAD: &str =
        ".: manifests were left out, so Packages may be missing: all of them take too much memory";

    #[test]
    fn given_manifests_past_the_limit_then_those_nearest_the_root_are_read_and_the_rest_counted() {
        let crates = "[workspace]\nmembers = [\"b\", \"A/deep/a\"]\n";
        let named = |name: &str| format!("[package]\nname = \"{name}\"\n");
        // In the order in which they are to be read. By path, the deep ones come first.
        let manifests = [
            ("Cargo.toml", crates.to_owned()),
            ("package.json", "{}".to_owned()),
            ("b/Cargo.toml", named("b")),
            ("A/deep/package.json", "{}".to_owned()),
            ("A/deep/a/Cargo.toml", named("a")),
        ]
        .map(|(path, text)| (path.to_owned(), text));
        let mut fixture = Fixture::new().unwrap();
        let commit = commit(&mut fixture, &manifests);
        let costs: Vec<usize> = manifests.iter().map(cost).collect();
        let named = |given: &ReadSnapshot| -> Vec<String> {
            let packages = given.snapshot.packages().iter().skip(1);
            packages.map(|package| package.name().to_owned()).collect()
        };

        let all = costs.iter().sum::<usize>();
        let given = read_within(&fixture, &commit, manifests_within(all));
        assert_eq!(named(&given), ["a", "b"]);
        assert_eq!(problems(&given.snapshot), [""; 0]);
        assert_eq!(numbers(&given.run)[1], 9);

        let given = read_within(&fixture, &commit, manifests_within(all - 1));
        assert_eq!(named(&given), ["b"]);
        // The workspace says which of its members is missing.
        let listed =
            r#"Cargo.toml: a listed member has no manifest, the first: "A/deep/a" (1)"#.to_owned();
        assert_eq!(
            problems(&given.snapshot),
            [listed.clone(), format!("{UNREAD} (1)")]
        );

        // Room for three. The fourth is no Package, so only its number tells of it.
        let three = costs[..3].iter().sum::<usize>();
        let given = read_within(&fixture, &commit, manifests_within(three));
        assert_eq!(named(&given), ["b"]);
        assert_eq!(problems(&given.snapshot), [listed, format!("{UNREAD} (2)")]);
        // The fourth had to be read to know that. The fifth was not.
        assert_eq!(numbers(&given.run)[1], 8);
        // Their lines don't depend on it.
        assert_eq!(given.snapshot.files().len(), 5);
        assert!(
            given
                .snapshot
                .files()
                .iter()
                .all(|file| file.lines().get() > 0)
        );
    }

    /// Each that isn't read is a problem of its own, so those have to stop at the limit as well.
    #[test]
    fn given_manifests_that_are_not_read_then_they_count_and_those_past_the_limit_have_one_problem()
    {
        let link = |path: &str| FixtureFile::link(path, "x");
        let id = CommitId::new(&"1".repeat(40)).unwrap();
        let submodule = |path: &str| FixtureFile::submodule(path, &id);
        let crates = |path: &str| FixtureFile::file(path, "[package]\n");
        type Make<'a> = &'a dyn Fn(&str) -> FixtureFile;
        let cases: [(Make, usize, usize); 3] = [
            (&link, 0, 1),
            (&submodule, 0, 1),
            (&crates, "[package]\n".len(), 0),
        ];
        for (make, bytes, problems_of_each) in cases {
            for name in ["Cargo.toml", "pnpm-workspace.yaml"] {
                let paths = (0..20).map(|n| format!("{n:02}/{name}"));
                let files: Vec<_> = paths.map(|path| make(&path)).collect();
                let mut fixture = Fixture::new().unwrap();
                let commit = fixture.commit(&[], "many", &files).unwrap();
                let seven = 7 * (1_000 + 10 * (3 + name.len()) + bytes);
                for (limit, fit) in [(seven, 7), (seven - 1, 6)] {
                    let given = read_within(&fixture, &commit, manifests_within(limit));
                    let mut told = problems(&given.snapshot);
                    assert!(told.contains(&format!("{UNREAD} ({})", 20 - fit)));
                    told.retain(|problem| problem.contains("it was not read"));
                    assert_eq!(told.len(), fit * problems_of_each);
                    // A pnpm workspace without a list is a mistake of its own.
                    assert!(given.snapshot.problems().len() <= fit + 1);
                }
            }
        }
    }

    #[test]
    fn given_a_manifest_that_is_too_large_then_it_counts_without_its_bytes() {
        let mut fixture = Fixture::new().unwrap();
        let large = [FixtureFile::file("Cargo.toml", "\n".repeat(2_000_001))];
        let commit = fixture.commit(&[], "large", &large).unwrap();
        let cost = 1_000 + 10 * "Cargo.toml".len();
        let unread = "Cargo.toml: it was not read (1)".to_owned();
        for (limit, expected) in [(cost, unread), (cost - 1, format!("{UNREAD} (1)"))] {
            let given = read_within(&fixture, &commit, manifests_within(limit));
            assert_eq!(problems(&given.snapshot), [expected]);
        }
    }

    #[test]
    fn the_usual_limits_are_those_of_the_decision() {
        let expected = Limits {
            functions: ByteCount::new(128_000_000),
            manifests: ByteCount::new(32_000_000),
            batch: ByteCount::new(64_000_000),
        };
        assert_eq!(Limits::default(), expected);
    }

    #[test]
    fn given_many_empty_manifests_or_long_paths_then_those_count_too() {
        let many = |n: usize| (format!("{n:02}/package.json"), String::new());
        let many: Vec<_> = (0..20).map(many).collect();
        let long = |n: usize| {
            (
                format!("{n:02}/{}/package.json", "p".repeat(999)),
                String::new(),
            )
        };
        let long: Vec<_> = (0..20).map(long).collect();
        for manifests in [many, long] {
            let mut fixture = Fixture::new().unwrap();
            let commit = commit(&mut fixture, &manifests);
            let ten = 10 * cost(&manifests[0]);
            for (limit, left_out) in [(2 * ten, 0), (ten, 10), (ten - 1, 11)] {
                let given = read_within(&fixture, &commit, manifests_within(limit));
                let expected = (left_out > 0).then(|| format!("{UNREAD} ({left_out})"));
                assert_eq!(problems(&given.snapshot), Vec::from_iter(expected));
            }
        }
    }
}

mod batches {
    use super::*;

    /// Takes a blob out of the Repository when it is first given a File. If that blob was read
    /// before, nobody misses it.
    struct TakesAway(Mutex<Option<PathBuf>>);

    impl Indexer for TakesAway {
        fn tag(&self, path: &RepoPath) -> Option<IndexerTag> {
            RustIndexer.tag(path)
        }

        fn parse(&self, path: &RepoPath, bytes: &[u8]) -> Option<ParsedFile> {
            if let Some(blob) = self.0.lock().unwrap().take() {
                fs::remove_file(blob).unwrap();
            }
            RustIndexer.parse(path, bytes)
        }
    }

    /// A Commit of so many Files of 23 bytes with a Function of 1 letter each, and their blobs in
    /// the order in which they are read.
    fn with_files(count: usize) -> (Fixture, CommitId, Vec<BlobId>) {
        let mut fixture = Fixture::new().unwrap();
        let file = |n| FixtureFile::file(&format!("{n}.rs"), format!("fn f() {{}} // {n:09}\n"));
        let files: Vec<_> = (0..count).map(file).collect();
        let commit = fixture.commit(&[], "many", &files).unwrap();
        let repository = Repository::open(fixture.folder()).unwrap();
        let listed = repository.tree(&commit).unwrap().files;
        let mut blobs: Vec<_> = listed.into_iter().map(|file| file.blob).collect();
        blobs.sort();
        (fixture, commit, blobs)
    }

    /// Whether this blob is read before the first File is parsed.
    fn is_in_the_first_batch(
        (fixture, commit, blobs): &(Fixture, CommitId, Vec<BlobId>),
        at: usize,
        limit: u64,
        cache: &mut Opened,
    ) -> bool {
        let (folder, name) = blobs[at].as_str().split_at(2);
        let objects = fixture.folder().join(".git/objects");
        let indexer = TakesAway(Mutex::new(Some(objects.join(folder).join(name))));
        let repository = Repository::open(fixture.folder()).unwrap();
        let limits = Limits {
            batch: ByteCount::new(limit),
            ..Limits::default()
        };
        match read_snapshot_with(&repository, commit, cache, &[&indexer], limits) {
            Ok(given) => {
                assert_eq!(given.snapshot.functions().len(), blobs.len());
                true
            }
            Err(error) => {
                let gone = RepoError::MissingObject(blobs[at].to_string());
                assert_eq!(error, SnapshotError::Repo(gone));
                false
            }
        }
    }

    /// A cache that has the File with this blob, and no other.
    fn with_one_stored(blob: &BlobId) -> Folder {
        let folder = Folder::new();
        let key = CacheKey {
            blob: blob.clone(),
            tag: RustIndexer.tag(&path("a.rs")).unwrap(),
        };
        let text = format!("fn f() {{}} // {:09}\n", 0);
        let parsed = RustIndexer.parse(&path("a.rs"), text.as_bytes());
        let mut cache = folder.cache().unwrap();
        cache.put([(&key, &parsed.unwrap())]).unwrap();
        folder
    }

    #[test]
    fn a_batch_ends_at_64_contents() {
        for (at, is_in) in [(63, true), (64, false)] {
            // Whether the first one is parsed or comes from the cache makes no difference.
            for is_stored in [false, true] {
                let commit = with_files(65);
                let first = is_stored.then(|| with_one_stored(&commit.2[0]));
                let folder = first.unwrap_or_else(Folder::new);
                let cache = &mut folder.cache();
                assert_eq!(is_in_the_first_batch(&commit, at, u64::MAX, cache), is_in);
            }
        }
    }

    #[test]
    fn a_batch_ends_once_it_holds_25_times_the_bytes_of_its_files() {
        // Two Files reach the first limit and stay just below the second.
        for (limit, third_is_in) in [(2 * 25 * 23, false), (2 * 25 * 23 + 1, true)] {
            let given = is_in_the_first_batch(&with_files(3), 2, limit, &mut Folder::new().cache());
            assert_eq!(given, third_is_in);
        }
    }

    #[test]
    fn a_file_from_the_cache_counts_with_its_functions() {
        // A File in the cache holds its Function's name and 100 bytes, the second one its text.
        for (limit, third_is_in) in [(101 + 25 * 23, false), (101 + 25 * 23 + 1, true)] {
            let commit = with_files(3);
            let folder = with_one_stored(&commit.2[0]);
            let given = is_in_the_first_batch(&commit, 2, limit, &mut folder.cache());
            assert_eq!(given, third_is_in);
        }
    }

    /// Waits in each parse until two threads are in one.
    #[derive(Default)]
    struct Together {
        inside: Mutex<u32>,
        came: Condvar,
        panics_beside: Option<ThreadId>,
    }

    impl Indexer for Together {
        fn tag(&self, path: &RepoPath) -> Option<IndexerTag> {
            RustIndexer.tag(path)
        }

        fn parse(&self, path: &RepoPath, bytes: &[u8]) -> Option<ParsedFile> {
            let mut inside = self.inside.lock().unwrap();
            *inside += 1;
            self.came.notify_all();
            let long = Duration::from_secs(20);
            let (inside, _) = self
                .came
                .wait_timeout_while(inside, long, |inside| *inside < 2)
                .unwrap();
            assert_eq!(*inside, 2);
            drop(inside);
            if self
                .panics_beside
                .is_some_and(|it| it != thread::current().id())
            {
                panic!("a fault in an Indexer");
            }
            RustIndexer.parse(path, bytes)
        }
    }

    fn read_together(indexer: &Together) -> ReadSnapshot {
        let (fixture, commit, _) = with_files(2);
        let repository = Repository::open(fixture.folder()).unwrap();
        let cache = &mut Folder::new().cache();
        read_snapshot_with(&repository, &commit, cache, &[indexer], Limits::default()).unwrap()
    }

    fn has_one_core() -> bool {
        thread::available_parallelism().is_ok_and(|cores| cores.get() == 1)
    }

    #[test]
    fn two_files_are_parsed_at_the_same_time() {
        if !has_one_core() {
            let given = read_together(&Together::default());
            assert_eq!(given.snapshot.functions().len(), 2);
        }
    }

    #[test]
    fn a_panic_of_an_indexer_on_another_thread_reaches_the_caller() {
        if !has_one_core() {
            let indexer = Together {
                panics_beside: Some(thread::current().id()),
                ..Together::default()
            };
            let read = std::panic::AssertUnwindSafe(|| read_together(&indexer));
            let panic = std::panic::catch_unwind(read).unwrap_err();
            assert_eq!(panic.downcast_ref(), Some(&"a fault in an Indexer"));
        }
    }

    /// Pieces of Files with none, one and two Functions, in both languages, and with mistakes.
    fn any_files() -> impl Strategy<Value = Vec<(String, String)>> {
        let ending = prop::sample::select(vec!["rs", "ts", "md"]);
        let piece = prop::sample::select(vec![
            "fn f() {}\n",
            "function g() {}\n",
            ")\n",
            "// text\n",
            "\0",
        ]);
        let text = prop::collection::vec(piece, 0..4).prop_map(|pieces| pieces.concat());
        let files = prop::collection::vec((ending, text), 0..12);
        files.prop_map(|files| {
            let named = files.into_iter().enumerate();
            named
                .map(|(n, (ending, text))| (format!("{n}.{ending}"), text))
                .collect()
        })
    }

    proptest! {
        #![proptest_config(ProptestConfig::with_cases(48))]

        #[test]
        fn a_snapshot_is_the_same_whatever_the_cache_had_and_however_large_a_batch_is(
            files in any_files(),
            functions in 0_u64..1_500,
            batch in 0_u64..1_000,
        ) {
            let mut fixture = Fixture::new().unwrap();
            let written = files.iter().map(|(path, text)| FixtureFile::file(path, text));
            let commit = fixture.commit(&[], "any", &written.collect::<Vec<_>>()).unwrap();
            // Some of its Files are in the cache already.
            let some = files.iter().step_by(2);
            let some = some.map(|(path, text)| FixtureFile::file(path, text));
            let earlier = fixture.commit(&[], "some", &some.collect::<Vec<_>>()).unwrap();
            let repository = Repository::open(fixture.folder()).unwrap();
            let indexers: [&(dyn Indexer + Sync); 2] = [&RustIndexer, &TypeScriptIndexer];
            let read = |commit: &CommitId, cache: &mut Opened, batch: u64| {
                let limits = Limits {
                    functions: ByteCount::new(functions),
                    batch: ByteCount::new(batch),
                    ..Limits::default()
                };
                read_snapshot_with(&repository, commit, cache, &indexers, limits).unwrap()
            };

            let folder = Folder::new();
            let whole = read(&commit, &mut folder.cache(), u64::MAX);
            let other = Folder::new();
            read(&earlier, &mut other.cache(), batch);
            for given in [
                read(&commit, &mut folder.cache(), batch),
                read(&commit, &mut other.cache(), batch),
                read(&commit, &mut Folder::new().cache(), batch),
            ] {
                prop_assert_eq!(&given.snapshot, &whole.snapshot);
                prop_assert_eq!(&given.without_functions, &whole.without_functions);
                prop_assert_eq!(&given.read_in_part, &whole.read_in_part);
            }
            let without = read(&commit, &mut Cache::open(&folder.0.join("nowhere")), batch);
            prop_assert_eq!(without.snapshot.files(), whole.snapshot.files());
            prop_assert_eq!(without.snapshot.functions(), whole.snapshot.functions());
            prop_assert_eq!(&without.without_functions, &whole.without_functions);
            prop_assert_eq!(&without.read_in_part, &whole.read_in_part);
            let problems = without.snapshot.problems().len();
            prop_assert_eq!(problems, whole.snapshot.problems().len() + 1);
        }
    }
}

#[test]
fn a_snapshot_writes_one_log_line_with_its_duration_and_numbers() {
    listen();
    let (mut fixture, folder) = (Fixture::new().unwrap(), Folder::new());
    let all = everything(RUST);
    let commit = fixture.commit(&[], "for the log", &all).unwrap();
    let run = Noting::default()
        .read(&fixture, &commit, &mut folder.cache())
        .run;
    assert!(!run.duration.is_zero());
    let ms = run.duration.as_millis();
    let line =
        format!("INFO read a Snapshot commit={commit} ms={ms} files=15 read=17 parsed=4 cached=0");
    assert_eq!(lines_about(&commit), [line]);
}

/// Keeps every log line of this run, written on one line as a logger would.
struct Lines(Mutex<Vec<String>>);

static LINES: Lines = Lines(Mutex::new(Vec::new()));

impl log::Log for Lines {
    fn enabled(&self, _: &log::Metadata) -> bool {
        true
    }

    fn log(&self, record: &log::Record) {
        struct Fields(String);
        impl<'a> log::kv::VisitSource<'a> for Fields {
            fn visit_pair(
                &mut self,
                key: log::kv::Key<'a>,
                value: log::kv::Value<'a>,
            ) -> Result<(), log::kv::Error> {
                self.0 += &format!(" {key}={value}");
                Ok(())
            }
        }
        let mut line = Fields(format!("{} {}", record.level(), record.args()));
        record.key_values().visit(&mut line).unwrap();
        self.0.lock().unwrap().push(line.0);
    }

    fn flush(&self) {}
}

/// Has to be called before the Snapshot is read.
fn listen() {
    static ONCE: Once = Once::new();
    ONCE.call_once(|| {
        log::set_logger(&LINES).unwrap();
        log::set_max_level(log::LevelFilter::Trace);
    });
}

/// Commits with other Files or another message have other ids.
fn lines_about(commit: &CommitId) -> Vec<String> {
    let lines = LINES.0.lock().unwrap();
    let about = lines.iter().filter(|line| line.contains(commit.as_str()));
    about.cloned().collect()
}
