//! What is read of a Commit, what is parsed for it and what the cache saves.
//!
//! Files and Functions are written as lines of text: `path content lines`, and `path name` with
//! the lines of the doc comment, the signature and the body, and `test` if it is one.
#![cfg(test)]

use std::collections::{BTreeMap, BTreeSet};
use std::fs;
use std::path::PathBuf;
use std::sync::atomic::{AtomicBool, AtomicU64, Ordering};
use std::sync::{Mutex, Once};

use core_rules::model::{
    BlobId, CommitId, Function, Indexer, IndexerTag, LineRange, PackageKind, ParsedFile, RepoPath,
    Snapshot,
};
use git::fixtures::{Fixture, FixtureFile, ObjectId, ObjectKind};
use git::repo::{RepoError, Repository};
use index::functions::rust::RustIndexer;
use index::functions::typescript::TypeScriptIndexer;
use index::packages::is_manifest;
use service::snapshot::{
    ReadSnapshot, SnapshotError, SnapshotRun, read_snapshot, read_snapshot_with,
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
        read_snapshot_with(&repository, commit, cache, &[self]).unwrap()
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
        assert!(given.without_functions.is_empty());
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

    #[test]
    fn given_no_cache_then_the_error_is_the_caches() {
        let mut fixture = Fixture::new().unwrap();
        let commit = fixture.commit(&[], "all", &everything(RUST)).unwrap();
        let repository = Repository::open(fixture.folder()).unwrap();
        let mut cache = Cache::open(&fixture.folder().join("nowhere"));
        let error = cache.as_ref().unwrap_err().clone();
        let given = read_snapshot(&repository, &commit, &mut cache);
        assert_eq!(given.unwrap_err(), SnapshotError::Cache(error));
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
        let given = read_snapshot_with(&repository, &commit, &mut folder.cache(), &indexers);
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
            assert_eq!(numbers(&given.run), [3, read, 1, cached]);
        }

        indexer.has_no_answer.store(false, Ordering::Relaxed);
        let given = indexer.read(&fixture, &commit, &mut cache);
        assert_eq!(given.snapshot.functions().len(), 4);
        assert_eq!(problems(&given.snapshot), [""; 0]);
        assert!(given.without_functions.is_empty());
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
