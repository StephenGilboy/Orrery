//! A File that is gone by the time it is asked where its new Functions came from.
#![cfg(test)]
#![cfg(feature = "fixtures")]

use std::fs;
use std::path::PathBuf;
use std::sync::Mutex;

use core_rules::map::BlockId;
use core_rules::model::{Indexer, IndexerTag, ParsedFile, QualifiedName, RepoPath};
use git::fixtures::{Fixture, FixtureFile, ObjectKind};
use index::functions::rust::RustIndexer;
use service::open::open_pull_request_with;
use service::snapshot::Limits;

/// The warnings of this run, each written on one line as a logger would.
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
        let mut line = Fields(record.args().to_string());
        record.key_values().visit(&mut line).unwrap();
        self.0.lock().unwrap().push(line.0);
    }

    fn flush(&self) {}
}

/// Takes this file away as soon as it is given a text with the word `gone`.
struct TakesAway(PathBuf);

impl Indexer for TakesAway {
    fn tag(&self, path: &RepoPath) -> Option<IndexerTag> {
        RustIndexer.tag(path)
    }

    fn parse(&self, path: &RepoPath, bytes: &[u8]) -> Option<ParsedFile> {
        if bytes.windows(4).any(|word| word == b"gone") {
            fs::remove_file(&self.0).unwrap();
        }
        RustIndexer.parse(path, bytes)
    }
}

/// A folder of the test's own, removed with it.
struct Folder(PathBuf);

impl Folder {
    fn new() -> Self {
        // An earlier run that was stopped may have left some.
        let mut numbers = 0_u32..;
        loop {
            let name = format!("orrery-gone{}", numbers.next().unwrap());
            let path = std::env::temp_dir().join(name);
            match fs::create_dir(&path) {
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

/// The path has a line break in it, and the texts have a word that no log may have.
#[test]
fn a_file_that_cannot_be_read_any_more_has_no_origins_and_a_warning_and_the_rest_opens() {
    log::set_logger(&LINES).unwrap();
    log::set_max_level(log::LevelFilter::Warn);
    let old = |word: &str| format!("fn old() {{\n    {word}();\n    secret();\n    two();\n}}\n");
    let new = |word: &str| old(word).replace("old", "new");
    let mut repository = Fixture::new().unwrap();
    let files = |of: &dyn Fn(&str) -> String| {
        let files = [("a\nb.rs", of("gone")), ("other.rs", of("one"))];
        files.map(|(path, text)| FixtureFile::file(path, text))
    };
    let missing = old("gone").replace("gone", "went");
    let mut base = files(&old);
    base[0] = FixtureFile::file("a\nb.rs", missing.as_str());
    let base = repository.commit(&[], "base", &base).unwrap();
    let head = repository.commit(&[&base], "head", &files(&new)).unwrap();
    let blob = repository.object(ObjectKind::Blob, missing.as_bytes());
    let blob = blob.unwrap().to_string();
    let object = repository.folder().join(".git/objects");
    let object = object.join(&blob[..2]).join(&blob[2..]);

    let data = Folder::new();
    let indexer = TakesAway(object);
    let limits = Limits::default();
    let opened =
        open_pull_request_with(repository.folder(), &head, &data.0, &[&indexer], limits).unwrap();

    let path = RepoPath::new("other.rs").unwrap();
    let name = QualifiedName::new("new").unwrap();
    let ids: Vec<_> = opened.origins.iter().map(|(id, _)| id.clone()).collect();
    assert_eq!(ids, [BlockId::function(&path, &name)]);
    assert_eq!(opened.touched.root.steps[0].files.len(), 2);
    let lines = LINES.0.lock().unwrap();
    let expected = format!(
        "where the new Functions of a File came from isn't known commit={head} \
         path=\"a\\nb.rs\" reason=\"the Repository does not have the object {blob}\""
    );
    // So no text of the File is in it, and no line break.
    assert_eq!(*lines, [expected]);
}
