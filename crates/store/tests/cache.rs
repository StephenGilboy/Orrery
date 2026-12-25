//! What the cache keeps, what it gives back and what becomes of its file.
#![cfg(test)]

use std::collections::BTreeMap;
use std::fs::{self, Permissions};
use std::os::unix::fs::{PermissionsExt, symlink};
use std::os::unix::net::UnixListener;
use std::path::{Path, PathBuf};
use std::sync::atomic::{AtomicU64, Ordering};
use std::sync::{Barrier, Mutex, Once};
use std::thread;
use std::time::Duration;

use core_rules::model::{
    BlobId, Content, ErrorCount, IndexerTag, LineRange, ModelError, ParsedFile, ParsedFunction,
};
use proptest::prelude::*;
use rusqlite::Connection;
use store::cache::{Cache, CacheError, CacheKey};

const FILE: &str = "cache.sqlite";
const JOURNAL: &str = "cache.sqlite-journal";
const OLD: &str = "cache.old.sqlite";

/// A folder of the test's own, removed with it. Its name is short, because a socket's path has to
/// be.
struct Folder(PathBuf);

impl Folder {
    fn new() -> Self {
        static NEXT: AtomicU64 = AtomicU64::new(0);
        loop {
            let name = format!("orrery-c{}", NEXT.fetch_add(1, Ordering::Relaxed));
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

    fn at(&self, name: &str) -> PathBuf {
        self.0.join(name)
    }

    fn open(&self) -> Cache {
        Cache::open(&self.0).unwrap()
    }

    /// The cache's file as SQLite sees it, for what the cache itself has no question for.
    fn sqlite(&self) -> Connection {
        Connection::open(self.at(FILE)).unwrap()
    }

    /// The name and the mode of everything in it.
    fn files(&self) -> Vec<(String, u32)> {
        let mut files: Vec<_> = fs::read_dir(&self.0)
            .unwrap()
            .map(|entry| entry.unwrap())
            .map(|entry| {
                let name = entry.file_name().into_string().unwrap();
                let mode = entry.metadata().unwrap().permissions().mode() & 0o777;
                (name, mode)
            })
            .collect();
        files.sort();
        files
    }
}

impl Drop for Folder {
    fn drop(&mut self) {
        let _ = fs::remove_dir_all(&self.0);
    }
}

fn set_mode(path: &Path, mode: u32) {
    fs::set_permissions(path, Permissions::from_mode(mode)).unwrap();
}

/// The key of a made-up blob under an Indexer's name and version.
fn key(blob: u32, name: &str, version: u32) -> CacheKey {
    CacheKey {
        blob: BlobId::new(&format!("{blob:040x}")).unwrap(),
        tag: IndexerTag::new(name, version).unwrap(),
    }
}

fn lines(first: u32, last: u32) -> Option<LineRange> {
    Some(LineRange::new(first, last).unwrap())
}

/// A File of ten lines with one Function of this name.
fn with_function(name: &str) -> ParsedFile {
    let function = ParsedFunction::new(name, lines(1, 2), lines(3, 3), lines(4, 9), true);
    ParsedFile::read(&b"x\n".repeat(10), [function], ErrorCount::new(0))
}

fn get_one(cache: &Cache, key: &CacheKey) -> Option<ParsedFile> {
    cache.get([key]).unwrap().remove(key)
}

/// The folder that the error names. Its reason has to say something.
fn unavailable<T>(given: Result<T, CacheError>) -> PathBuf {
    let Err(CacheError::CacheUnavailable { folder, reason }) = given else {
        panic!("the cache could be used");
    };
    assert!(!reason.is_empty());
    folder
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

/// Has to be called before the cache is opened.
fn listen() {
    static ONCE: Once = Once::new();
    ONCE.call_once(|| {
        log::set_logger(&LINES).unwrap();
        log::set_max_level(log::LevelFilter::Trace);
    });
}

/// The lines about this folder. Each has it in quotes, so one name can't be the start of another.
fn lines_about(folder: &Path) -> Vec<String> {
    let named = format!("{folder:?}");
    let lines = LINES.0.lock().unwrap();
    lines
        .iter()
        .filter(|line| line.contains(&named))
        .cloned()
        .collect()
}

fn moved_aside(folder: &Path, reason: &str) -> String {
    format!(
        "WARN the cache can't be used and starts again empty \
         folder={folder:?} moved_to={OLD} reason={reason}"
    )
}

/// A cache with one entry, closed.
fn with_one_entry() -> (Folder, CacheKey) {
    let (folder, key) = (Folder::new(), key(1, "rust", 1));
    folder.open().put([(&key, &with_function("old"))]).unwrap();
    (folder, key)
}

/// Opens a folder whose file is no good: it stands under the other name as it was, and an empty
/// cache that works has its place.
fn starts_again(folder: &Path, reason: &str) {
    listen();
    let earlier = lines_about(folder).len();
    let bytes = fs::read(folder.join(FILE)).unwrap();
    let mut cache = Cache::open(folder).unwrap();
    assert!(fs::read(folder.join(OLD)).unwrap() == bytes);
    assert_eq!(
        lines_about(folder)[earlier..],
        [moved_aside(folder, reason)]
    );

    let sqlite = Connection::open(folder.join(FILE)).unwrap();
    let entries: u32 = sqlite
        .query_row("SELECT count(*) FROM entries", [], |row| row.get(0))
        .unwrap();
    assert_eq!(entries, 0);
    drop(sqlite);
    let key = key(8, "rust", 1);
    cache.put([(&key, &with_function("new"))]).unwrap();
    drop(cache);
    let again = Cache::open(folder).unwrap();
    assert_eq!(get_one(&again, &key), Some(with_function("new")));
    assert_eq!(lines_about(folder).len(), earlier + 1);
}

mod security {
    use super::*;

    #[test]
    fn given_a_folder_whose_name_holds_a_newline_when_a_cache_is_moved_aside_then_the_log_has_one_line()
     {
        let folder = Folder::new();
        let inside = folder.at("a\nWARN b\u{1b}");
        fs::create_dir(&inside).unwrap();
        fs::write(inside.join(FILE), "no database").unwrap();
        starts_again(&inside, "Damaged");
        let lines = lines_about(&inside);
        assert_eq!(lines.len(), 1);
        assert!(!lines[0].contains(char::is_control), "{lines:?}");
    }

    #[test]
    fn given_a_function_name_that_reads_like_sql_when_it_is_stored_then_it_comes_back_unchanged() {
        let folder = Folder::new();
        let mut cache = folder.open();
        let names = [
            "a'b\"c;\nd",
            "'); DROP TABLE entries; --",
            "\0",
            "?1 :a \\ \u{202e}\r",
        ];
        let other = (key(9, "rust", 1), with_function("other"));
        cache.put([(&other.0, &other.1)]).unwrap();
        for (blob, name) in (0..).zip(names) {
            let (key, file) = (key(blob, name, 1), with_function(name));
            cache.put([(&key, &file)]).unwrap();
            let back = get_one(&cache, &key).unwrap();
            assert_eq!(back, file);
            assert_eq!(back.functions()[0].name.as_str(), name);
        }
        assert_eq!(get_one(&cache, &other.0), Some(other.1));
        let entries: u32 = folder
            .sqlite()
            .query_row("SELECT count(*) FROM entries", [], |row| row.get(0))
            .unwrap();
        assert_eq!(entries, 5);
    }

    #[test]
    fn given_a_link_in_place_of_the_file_or_its_journal_when_opened_then_its_target_is_unchanged() {
        // An empty file is one that SQLite would make a cache of.
        for bytes in [&b"mine"[..], b""] {
            for name in [FILE, JOURNAL] {
                let (folder, elsewhere) = (Folder::new(), Folder::new());
                let target = elsewhere.at("target");
                fs::write(&target, bytes).unwrap();
                set_mode(&target, 0o644);
                symlink(&target, folder.at(name)).unwrap();
                assert_eq!(unavailable(Cache::open(&folder.0)), folder.0);
                assert_eq!(fs::read(&target).unwrap(), bytes);
                assert_eq!(elsewhere.files(), [("target".to_owned(), 0o644)]);
                assert_eq!(fs::read_link(folder.at(name)).unwrap(), target);
                assert_eq!(folder.files().len(), 1, "{name}");
            }
        }
    }

    #[test]
    fn given_a_link_to_nothing_when_opened_then_nothing_is_made_there() {
        for name in [FILE, JOURNAL] {
            let (folder, elsewhere) = (Folder::new(), Folder::new());
            symlink(elsewhere.at("target"), folder.at(name)).unwrap();
            unavailable(Cache::open(&folder.0));
            assert_eq!(elsewhere.files(), []);
            assert_eq!(folder.files().len(), 1);
        }
    }

    #[test]
    fn given_a_folder_or_a_socket_in_place_of_the_file_or_its_journal_then_it_is_left_alone() {
        for name in [FILE, JOURNAL] {
            let folder = Folder::new();
            fs::create_dir(folder.at(name)).unwrap();
            set_mode(&folder.at(name), 0o755);
            unavailable(Cache::open(&folder.0));
            assert_eq!(folder.files(), [(name.to_owned(), 0o755)]);

            let folder = Folder::new();
            let _socket = UnixListener::bind(folder.at(name)).unwrap();
            set_mode(&folder.at(name), 0o755);
            unavailable(Cache::open(&folder.0));
            assert_eq!(folder.files(), [(name.to_owned(), 0o755)]);
        }
    }
}

mod entries {
    use super::*;

    #[test]
    fn given_files_of_every_kind_when_they_are_stored_then_each_comes_back_identical() {
        let shapes = [
            ParsedFunction::new("all", lines(1, 1), lines(2, 2), lines(3, 4), false),
            ParsedFunction::new("one line", None, None, lines(5, 5), true),
            ParsedFunction::new("signature", None, lines(6, 6), None, false),
            ParsedFunction::new("body", None, None, lines(7, 8), false),
        ];
        let source = b"x\n".repeat(8);
        let files = [
            ParsedFile::read(&source, shapes, ErrorCount::new(3)),
            ParsedFile::read(b"no newline", [], ErrorCount::new(u32::MAX)),
            ParsedFile::plain(b"a\nb\n"),
            ParsedFile::plain(b""),
            ParsedFile::plain(b"\0"),
            ParsedFile::too_large(),
        ];
        let stored: BTreeMap<_, _> = (0..).map(|blob| key(blob, "rust", 1)).zip(files).collect();
        let folder = Folder::new();
        let mut cache = folder.open();
        cache.put(&stored).unwrap();
        let back = cache.get(stored.keys()).unwrap();
        assert_eq!(back, stored);

        let first = &back[&key(0, "rust", 1)];
        assert_eq!((first.lines().get(), first.parse_errors().get()), (8, 3));
        assert_eq!(first.functions().len(), 4);
        let content: Vec<_> = back.values().map(ParsedFile::content).collect();
        assert_eq!(
            content[3..],
            [Content::Text, Content::Binary, Content::TooLarge]
        );
    }

    fn any_function() -> impl Strategy<Value = Result<ParsedFunction, ModelError>> {
        let part = || proptest::option::of((1..60_u32, 0..9_u32));
        let range = |part: Option<(u32, u32)>| {
            part.map(|(first, more)| LineRange::new(first, first + more).unwrap())
        };
        ("(?s).{0,9}", part(), part(), part(), any::<bool>()).prop_map(
            move |(name, doc, signature, body, is_test)| {
                ParsedFunction::new(&name, range(doc), range(signature), range(body), is_test)
            },
        )
    }

    fn any_file() -> impl Strategy<Value = ParsedFile> {
        let functions = proptest::collection::vec(any_function(), 0..12);
        let source = prop_oneof![
            4 => (0..80_usize).prop_map(|lines| b"x\n".repeat(lines)),
            1 => proptest::collection::vec(any::<u8>(), 0..20),
        ];
        (source, functions, any::<u32>()).prop_map(|(source, functions, errors)| {
            ParsedFile::read(&source, functions, ErrorCount::new(errors))
        })
    }

    #[test]
    fn any_files_stored_together_come_back_equal() {
        let folder = Folder::new();
        let cache = std::cell::RefCell::new(folder.open());
        let keys = (0..4_u32, "(?s).{1,3}", 0..3_u32);
        let keys = keys.prop_map(|(blob, name, version)| key(blob, &name, version));
        proptest!(|(stored in proptest::collection::btree_map(keys, any_file(), 0..8))| {
            let mut cache = cache.borrow_mut();
            // Of two versions under one name, the one stored last is there.
            let mut last = BTreeMap::new();
            for (key, file) in &stored {
                last.insert((&key.blob, key.tag.name()), (key.clone(), file.clone()));
            }
            let expected: BTreeMap<_, _> = last.into_values().collect();
            cache.put(&stored).unwrap();
            prop_assert_eq!(cache.get(stored.keys()).unwrap(), expected);
        });
    }

    #[test]
    fn given_an_entry_when_its_blob_is_asked_for_under_another_tag_or_version_then_it_is_a_miss() {
        let folder = Folder::new();
        let mut cache = folder.open();
        let stored = key(1, "rust", 2);
        cache.put([(&stored, &with_function("f"))]).unwrap();
        for other in [
            key(1, "typescript", 2),
            key(1, "Rust", 2),
            key(1, "rust", 1),
            key(1, "rust", 3),
            key(2, "rust", 2),
        ] {
            assert_eq!(get_one(&cache, &other), None, "{other:?}");
        }
        assert_eq!(get_one(&cache, &stored), Some(with_function("f")));
    }

    #[test]
    fn given_an_entry_of_a_new_version_when_it_is_stored_then_only_the_old_one_is_gone() {
        let folder = Folder::new();
        let mut cache = folder.open();
        let old = key(1, "rust", 1);
        let kept = [key(1, "typescript", 1), key(2, "rust", 1)];
        let file = with_function("old");
        cache
            .put([(&old, &file), (&kept[0], &file), (&kept[1], &file)])
            .unwrap();
        let new = key(1, "rust", 2);
        cache.put([(&new, &with_function("new"))]).unwrap();

        assert_eq!(get_one(&cache, &old), None);
        assert_eq!(get_one(&cache, &new), Some(with_function("new")));
        assert_eq!(cache.get(&kept).unwrap().len(), 2);
        let count = |condition: &str| -> u32 {
            let count = format!("SELECT count(*) FROM entries WHERE {condition}");
            folder
                .sqlite()
                .query_row(&count, [], |row| row.get(0))
                .unwrap()
        };
        assert_eq!(count("true"), 3);
        assert_eq!(count("parsed LIKE '%\"old\"%'"), 2);
    }

    #[test]
    fn given_an_entry_when_its_key_is_stored_again_then_the_later_one_is_there() {
        let folder = Folder::new();
        let mut cache = folder.open();
        let key = key(1, "rust", 1);
        let [first, second, third] = ["first", "second", "third"].map(with_function);
        cache.put([(&key, &first)]).unwrap();
        cache.put([(&key, &second), (&key, &third)]).unwrap();
        assert_eq!(get_one(&cache, &key), Some(third));
    }

    #[test]
    fn only_what_is_there_is_given_and_a_key_may_be_asked_for_twice() {
        let folder = Folder::new();
        let mut cache = folder.open();
        cache.put([]).unwrap();
        let (there, not_there) = (key(1, "rust", 1), key(2, "rust", 1));
        assert_eq!(get_one(&cache, &there), None);
        cache.put([(&there, &with_function("f"))]).unwrap();
        let given = cache.get([&there, &not_there, &there]).unwrap();
        assert_eq!(given, BTreeMap::from([(there, with_function("f"))]));
        assert_eq!(cache.get([]).unwrap(), BTreeMap::new());
    }

    #[test]
    fn given_an_entry_that_cant_be_read_when_asked_for_then_it_is_a_miss_and_a_put_mends_it() {
        let folder = Folder::new();
        let mut cache = folder.open();
        let keys = [key(1, "rust", 1), key(2, "rust", 1)];
        let file = with_function("f");
        for spoiled in [
            "'{'",
            "''",
            // Its Function no longer lies inside the File.
            "replace(parsed, '\"lines\":10', '\"lines\":3')",
            // Not UTF-8, and still text to SQLite.
            "CAST(x'ff' AS TEXT)",
        ] {
            cache.put([(&keys[0], &file), (&keys[1], &file)]).unwrap();
            let spoil = format!("UPDATE entries SET parsed = {spoiled} WHERE blob = ?1");
            let changed = folder.sqlite().execute(&spoil, [keys[0].blob.as_str()]);
            assert_eq!(changed, Ok(1));
            let given = cache.get(&keys).unwrap();
            assert_eq!(given.keys().collect::<Vec<_>>(), [&keys[1]], "{spoiled}");
            cache.put([(&keys[0], &file)]).unwrap();
            assert_eq!(cache.get(&keys).unwrap().len(), 2);
        }
    }

    /// When this fails, the stored form has changed: raise the schema version, and then change
    /// the text here (D-79).
    #[test]
    fn the_stored_form_of_an_entry_is_the_one_of_schema_version_1() {
        let folder = Folder::new();
        let mut cache = folder.open();
        cache
            .put([(&key(7, "rust", 4), &with_function("f"))])
            .unwrap();
        let sqlite = folder.sqlite();
        let version: u32 = sqlite
            .query_row("PRAGMA user_version", [], |row| row.get(0))
            .unwrap();
        assert_eq!(version, 1);
        let row: (String, String, u32, String) = sqlite
            .query_row(
                "SELECT blob, indexer, version, parsed FROM entries",
                [],
                |row| Ok((row.get(0)?, row.get(1)?, row.get(2)?, row.get(3)?)),
            )
            .unwrap();
        let parsed = "{\"content\":\"Text\",\"lines\":10,\"parse_errors\":0,\"functions\":[\
            {\"name\":\"f\",\"lines\":{\"doc\":{\"first\":1,\"last\":2},\
            \"signature\":{\"first\":3,\"last\":3},\"body\":{\"first\":4,\"last\":9}},\
            \"is_test\":true}]}";
        let blob = format!("{:040x}", 7);
        assert_eq!(row, (blob, "rust".to_owned(), 4, parsed.to_owned()));
    }
}

mod file {
    use super::*;

    #[test]
    fn given_a_closed_cache_when_it_is_opened_again_then_everything_is_there() {
        let folder = Folder::new();
        let stored: BTreeMap<_, _> = (0..3000)
            .map(|blob| (key(blob, "rust", 1), with_function(&format!("f{blob}"))))
            .collect();
        let mut cache = folder.open();
        cache.put(&stored).unwrap();
        drop(cache);
        assert!(folder.open().get(stored.keys()).unwrap() == stored);
    }

    #[test]
    fn given_a_put_that_was_cut_off_when_the_cache_is_opened_then_what_was_there_before_is() {
        let (folder, copy) = (Folder::new(), Folder::new());
        let stored: BTreeMap<_, _> = (0..200)
            .map(|blob| (key(blob, "rust", 1), with_function("before")))
            .collect();
        folder.open().put(&stored).unwrap();
        let before = fs::read(folder.at(FILE)).unwrap();

        // With room for one page, SQLite writes into the file long before the end.
        let sqlite = folder.sqlite();
        sqlite
            .execute_batch("PRAGMA cache_size = 1; BEGIN; UPDATE entries SET parsed = 'cut off'")
            .unwrap();
        for name in [FILE, JOURNAL] {
            fs::write(copy.at(name), fs::read(folder.at(name)).unwrap()).unwrap();
        }
        assert!(fs::read(copy.at(FILE)).unwrap() != before);

        assert!(copy.open().get(stored.keys()).unwrap() == stored);
        assert_eq!(copy.files(), [(FILE.to_owned(), 0o600)]);
    }

    #[test]
    fn the_file_is_the_owners_only_and_nothing_else_is_made() {
        let folder = Folder::new();
        let mut cache = folder.open();
        let only = [(FILE.to_owned(), 0o600)];
        assert_eq!(folder.files(), only);
        let (first, second) = (key(1, "rust", 1), key(2, "rust", 1));
        cache.put([(&first, &with_function("f"))]).unwrap();
        drop(cache);
        assert_eq!(folder.files(), only);
        for other in [0o644, 0o660, 0o604, 0o400] {
            set_mode(&folder.at(FILE), other);
            let mut cache = folder.open();
            cache.put([(&second, &with_function("f"))]).unwrap();
            assert_eq!(folder.files(), only, "{other:o}");
            assert!(get_one(&cache, &first).is_some());
        }
    }

    /// As on macOS, where every temporary folder is behind a link.
    #[test]
    fn given_a_folder_behind_a_link_when_opened_then_the_cache_is_in_that_folder() {
        let (folder, elsewhere) = (Folder::new(), Folder::new());
        let link = elsewhere.at("link");
        symlink(&folder.0, &link).unwrap();
        let key = key(1, "rust", 1);
        Cache::open(&link)
            .unwrap()
            .put([(&key, &with_function("f"))])
            .unwrap();
        assert!(get_one(&folder.open(), &key).is_some());
        assert_eq!(elsewhere.files().len(), 1);
    }

    #[test]
    fn given_no_folder_when_opened_then_cache_unavailable_names_it_and_none_is_made() {
        let folder = Folder::new();
        let missing = folder.at("missing");
        let given = Cache::open(&missing).err().unwrap();
        let text = given.to_string();
        assert!(text.contains(missing.to_str().unwrap()), "{text}");
        assert!(text.contains("No such file"), "{text}");
        assert_eq!(unavailable(Err::<(), _>(given)), missing);

        let no_folder = folder.at("file");
        fs::write(&no_folder, "").unwrap();
        assert_eq!(unavailable(Cache::open(&no_folder)), no_folder);
        assert_eq!(folder.files().len(), 1);
    }

    /// A folder's mode doesn't stop root, as whom the gate may run. So a folder stands where the
    /// journal of the write would be made.
    #[test]
    fn given_a_cache_that_cant_be_written_when_entries_are_stored_then_none_of_them_is() {
        let folder = Folder::new();
        let mut cache = folder.open();
        let both = [key(1, "rust", 1), key(2, "rust", 1)];
        let file = with_function("f");
        cache.put([(&both[0], &file)]).unwrap();

        fs::create_dir(folder.at(JOURNAL)).unwrap();
        assert_eq!(unavailable(cache.get(&both)), folder.0);
        assert_eq!(unavailable(cache.put([(&both[1], &file)])), folder.0);
        fs::remove_dir(folder.at(JOURNAL)).unwrap();

        let given = cache.get(&both).unwrap();
        assert_eq!(given, BTreeMap::from([(both[0].clone(), file.clone())]));
        cache.put([(&both[1], &file)]).unwrap();
        assert_eq!(cache.get(&both).unwrap().len(), 2);
    }

    #[test]
    fn given_a_put_that_fails_at_its_second_entry_then_the_first_is_not_stored_either() {
        let folder = Folder::new();
        let mut cache = folder.open();
        let refuse = "CREATE TRIGGER t BEFORE INSERT ON entries WHEN new.indexer = 'bad'
            BEGIN SELECT RAISE(ABORT, 'refused'); END";
        folder.sqlite().execute_batch(refuse).unwrap();
        let (good, bad) = (key(1, "good", 1), key(1, "bad", 1));
        let file = with_function("f");
        let given = cache.put([(&good, &file), (&bad, &file)]);
        assert_eq!(unavailable(given), folder.0);
        assert_eq!(get_one(&cache, &good), None);
    }
}

mod moved_aside {
    use super::*;

    #[test]
    fn given_a_cache_file_cut_short_anywhere_when_opened_then_an_empty_one_takes_its_place() {
        let (folder, _) = with_one_entry();
        let whole = fs::read(folder.at(FILE)).unwrap();
        let page = 4096;
        assert!(whole.len() > 2 * page && whole.len() % page == 0);
        let ends = [0, 1, 50, 99, 100, 101, page - 1, page, page + 1, 2 * page];
        let from_the_end = [page, page - 1, 100, 2, 1].map(|cut| whole.len() - cut);
        for length in ends.into_iter().chain(from_the_end) {
            fs::write(folder.at(FILE), &whole[..length]).unwrap();
            starts_again(&folder.0, "Damaged");
        }
        fs::write(folder.at(FILE), [&whole[..], b"more"].concat()).unwrap();
        starts_again(&folder.0, "Damaged");
        assert_eq!(
            folder.files(),
            [(OLD.to_owned(), 0o600), (FILE.to_owned(), 0o600)]
        );
    }

    #[test]
    fn given_a_folder_behind_a_link_when_a_cache_is_moved_aside_then_the_log_has_the_folder_given()
    {
        let (folder, elsewhere) = (Folder::new(), Folder::new());
        let link = elsewhere.at("link");
        symlink(&folder.0, &link).unwrap();
        fs::write(folder.at(FILE), "no database").unwrap();
        starts_again(&link, "Damaged");
    }

    #[test]
    fn given_another_schema_version_when_opened_then_an_empty_cache_takes_its_place() {
        for version in [0, 2, -1] {
            let (folder, _) = with_one_entry();
            let set = format!("PRAGMA user_version = {version}");
            folder.sqlite().execute_batch(&set).unwrap();
            starts_again(&folder.0, "OtherSchema");
        }
    }

    #[test]
    fn given_a_table_that_isnt_ours_when_opened_then_an_empty_cache_takes_its_place() {
        for change in [
            "ALTER TABLE entries RENAME COLUMN blob TO file",
            "ALTER TABLE entries ADD COLUMN more TEXT",
            "CREATE TABLE more (a)",
            "CREATE INDEX more ON entries (version)",
            "DROP TABLE entries",
        ] {
            let (folder, _) = with_one_entry();
            folder.sqlite().execute_batch(change).unwrap();
            starts_again(&folder.0, "OtherSchema");
        }
    }

    #[test]
    fn given_an_index_that_leads_to_another_blobs_entry_when_opened_then_the_cache_starts_again() {
        let (folder, _) = with_one_entry();
        let (three, two) = (key(3, "rust", 1), key(2, "rust", 1));
        folder
            .open()
            .put([(&three, &with_function("three"))])
            .unwrap();
        // The index holds the blob beside the name, and the table the version in between.
        let entry = |key: &CacheKey| format!("{}rust", key.blob).into_bytes();
        let mut bytes = fs::read(folder.at(FILE)).unwrap();
        let places: Vec<_> = bytes
            .windows(44)
            .enumerate()
            .filter(|(_, window)| *window == entry(&three))
            .map(|(at, _)| at)
            .collect();
        // Its page is a leaf of an index, which SQLite marks with a 10.
        let in_index = |at: &usize| bytes[at / 4096 * 4096] == 10;
        let place = places.into_iter().find(in_index).unwrap();
        bytes[place..place + 44].copy_from_slice(&entry(&two));
        fs::write(folder.at(FILE), bytes).unwrap();
        let wrong: String = folder
            .sqlite()
            .query_row(
                "SELECT parsed FROM entries WHERE blob = ?1 AND indexer = 'rust'",
                [two.blob.as_str()],
                |row| row.get(0),
            )
            .unwrap();
        assert!(wrong.contains("three"));
        starts_again(&folder.0, "Damaged");
    }

    #[test]
    fn given_any_flipped_bit_in_the_header_when_opened_then_a_cache_is_there_that_can_be_written() {
        listen();
        let (folder, key) = with_one_entry();
        let whole = fs::read(folder.at(FILE)).unwrap();
        for bit in 0..800 {
            let mut bytes = whole.clone();
            bytes[bit / 8] ^= 1 << (bit % 8);
            fs::write(folder.at(FILE), bytes).unwrap();
            let mut cache = Cache::open(&folder.0).unwrap_or_else(|e| panic!("bit {bit}: {e}"));
            if let Some(given) = get_one(&cache, &key) {
                assert_eq!(given, with_function("old"), "bit {bit}");
            }
            let written = cache.put([(&key, &with_function("old"))]);
            assert_eq!(written, Ok(()), "bit {bit}");
        }
    }

    #[test]
    fn any_bytes_in_place_of_the_cache_are_moved_aside() {
        let folder = Folder::new();
        let bytes = proptest::collection::vec(any::<u8>(), 0..2000);
        let config = ProptestConfig::with_cases(64);
        proptest!(config, |(bytes in bytes, header in any::<bool>())| {
            let start = if header { &b"SQLite format 3\0"[..] } else { b"" };
            let bytes = [start, &bytes].concat();
            listen();
            fs::write(folder.at(FILE), &bytes).unwrap();
            let cache = Cache::open(&folder.0).unwrap();
            prop_assert!(fs::read(folder.at(OLD)).unwrap() == bytes);
            prop_assert_eq!(get_one(&cache, &key(1, "rust", 1)), None);
        });
    }

    #[test]
    fn given_a_folder_in_place_of_the_old_file_when_opened_then_the_damaged_one_stays() {
        listen();
        let folder = Folder::new();
        fs::write(folder.at(FILE), "no database").unwrap();
        fs::create_dir(folder.at(OLD)).unwrap();
        assert_eq!(unavailable(Cache::open(&folder.0)), folder.0);
        assert_eq!(fs::read(folder.at(FILE)).unwrap(), b"no database");
        assert_eq!(lines_about(&folder.0), [""; 0]);
    }

    #[test]
    fn given_a_cache_that_is_in_use_when_opened_then_it_stays_and_the_answer_is_unavailable() {
        listen();
        let (folder, key) = with_one_entry();
        let before = fs::read(folder.at(FILE)).unwrap();
        let other = folder.sqlite();
        other.execute_batch("BEGIN EXCLUSIVE").unwrap();
        assert_eq!(unavailable(Cache::open(&folder.0)), folder.0);
        assert!(fs::read(folder.at(FILE)).unwrap() == before);
        assert_eq!(folder.files().len(), 1);
        assert_eq!(lines_about(&folder.0), [""; 0]);
        other.execute_batch("COMMIT").unwrap();
        assert!(get_one(&folder.open(), &key).is_some());
    }

    #[test]
    fn given_a_cache_that_is_written_to_all_the_time_when_opened_then_it_is_never_moved() {
        listen();
        let (folder, _) = with_one_entry();
        let mut writer = folder.open();
        let last = thread::scope(|scope| {
            let writing = scope.spawn(move || {
                for blob in 0..150 {
                    writer
                        .put([(&key(blob, "ts", 1), &with_function("f"))])
                        .unwrap();
                }
                key(149, "ts", 1)
            });
            while !writing.is_finished() {
                folder.open();
            }
            writing.join().unwrap()
        });
        assert!(get_one(&folder.open(), &last).is_some());
        assert_eq!(folder.files().len(), 1);
        assert_eq!(lines_about(&folder.0), [""; 0]);
    }

    #[test]
    fn given_an_outdated_cache_when_many_open_it_at_once_then_it_is_moved_once_and_all_can_write() {
        listen();
        for _ in 0..10 {
            let (folder, _) = with_one_entry();
            folder
                .sqlite()
                .execute_batch("PRAGMA user_version = 0")
                .unwrap();
            let outdated = fs::read(folder.at(FILE)).unwrap();
            let start = Barrier::new(8);
            thread::scope(|scope| {
                for blob in 10..18 {
                    let (folder, start) = (&folder, &start);
                    scope.spawn(move || {
                        start.wait();
                        let mut cache = folder.open();
                        cache
                            .put([(&key(blob, "rust", 1), &with_function("f"))])
                            .unwrap();
                    });
                }
            });
            assert!(fs::read(folder.at(OLD)).unwrap() == outdated);
            assert_eq!(
                lines_about(&folder.0),
                [moved_aside(&folder.0, "OtherSchema")]
            );
            // The next round may get a folder of the same name.
            LINES
                .0
                .lock()
                .unwrap()
                .retain(|line| !line.contains(&format!("{:?}", folder.0)));
            let keys: Vec<_> = (10..18).map(|blob| key(blob, "rust", 1)).collect();
            assert_eq!(folder.open().get(&keys).unwrap().len(), 8);
        }
    }

    /// SQLite would play the journal into a new file that already holds a table.
    #[test]
    fn given_a_cache_deleted_while_its_journal_stayed_when_opened_then_nothing_old_comes_back() {
        let (folder, key) = with_one_entry();
        let sqlite = folder.sqlite();
        // With room for one page, SQLite soon writes into the file, and so into the journal.
        sqlite
            .execute_batch(
                "PRAGMA cache_size = 1; BEGIN; DELETE FROM entries;
                 INSERT INTO entries VALUES ('z', 'rust', 1, hex(zeroblob(20000)));
                 UPDATE entries SET version = 2",
            )
            .unwrap();
        let journal = fs::read(folder.at(JOURNAL)).unwrap();
        drop(sqlite);

        // Beside a new cache with its table in place, it does bring the old entry back.
        let made = Folder::new();
        drop(made.open());
        fs::write(made.at(JOURNAL), &journal).unwrap();
        assert!(get_one(&made.open(), &key).is_some());

        fs::remove_file(folder.at(FILE)).unwrap();
        fs::write(folder.at(JOURNAL), &journal).unwrap();
        assert_eq!(get_one(&folder.open(), &key), None);
        assert_eq!(folder.files(), [(FILE.to_owned(), 0o600)]);
    }

    type Call = fn(&mut Cache) -> Result<(), CacheError>;

    const CALLS: [(&str, Call); 2] = [
        ("get", |cache| cache.get([&key(1, "rust", 1)]).map(drop)),
        ("put", |cache| {
            cache.put([(&key(2, "rust", 1), &with_function("more"))])
        }),
    ];

    /// SQLite looks for a journal by its name, and that is now the new file's.
    #[test]
    fn given_a_cut_off_write_in_the_new_file_then_one_that_has_the_old_file_open_touches_neither() {
        let (folder, key) = with_one_entry();
        let mut old = folder.open();
        folder
            .sqlite()
            .execute_batch("CREATE TABLE more (x)")
            .unwrap();
        let before = fs::read(folder.at(FILE)).unwrap();
        starts_again(&folder.0, "OtherSchema");

        let (torn, journal) = torn();
        fs::write(folder.at(FILE), &torn).unwrap();
        fs::write(folder.at(JOURNAL), &journal).unwrap();
        for (name, call) in CALLS {
            assert_eq!(unavailable(call(&mut old)), folder.0, "{name}");
            assert!(fs::read(folder.at(OLD)).unwrap() == before, "{name}");
            assert!(fs::read(folder.at(FILE)).unwrap() == torn, "{name}");
            assert!(fs::read(folder.at(JOURNAL)).unwrap() == journal, "{name}");
        }
        assert_eq!(get_one(&folder.open(), &key), Some(with_function("old")));
    }

    /// A cache with one entry and its journal, copied in the middle of a big write.
    fn torn() -> (Vec<u8>, Vec<u8>) {
        let (folder, _) = with_one_entry();
        let sqlite = folder.sqlite();
        sqlite
            .execute_batch(
                "PRAGMA cache_size = 1; BEGIN; DELETE FROM entries;
                 INSERT INTO entries VALUES ('z', 'rust', 1, hex(zeroblob(20000)));
                 UPDATE entries SET version = 2",
            )
            .unwrap();
        let read = |name| fs::read(folder.at(name)).unwrap();
        (read(FILE), read(JOURNAL))
    }

    #[test]
    fn given_a_cache_deleted_while_it_is_open_then_a_call_is_unavailable_and_makes_nothing() {
        for (name, call) in CALLS {
            let (folder, _) = with_one_entry();
            let mut cache = folder.open();
            fs::remove_file(folder.at(FILE)).unwrap();
            assert_eq!(unavailable(call(&mut cache)), folder.0, "{name}");
            assert_eq!(folder.files(), [], "{name}");
        }
    }

    /// The first opening of every Repository goes this way.
    #[test]
    fn given_a_cache_that_was_just_made_then_it_too_is_unavailable_once_it_is_moved_aside() {
        for (name, call) in CALLS {
            let folder = Folder::new();
            let mut cache = folder.open();
            fs::rename(folder.at(FILE), folder.at(OLD)).unwrap();
            drop(folder.open());
            assert_eq!(unavailable(call(&mut cache)), folder.0, "{name}");
        }
    }

    #[test]
    fn given_another_that_moves_the_file_aside_then_a_call_waits_and_finds_it_gone() {
        for (name, call) in CALLS {
            let (folder, _) = with_one_entry();
            let mut cache = folder.open();
            let other = fs::File::open(&folder.0).unwrap();
            other.lock().unwrap();
            thread::scope(|scope| {
                let call = scope.spawn(move || call(&mut cache));
                thread::sleep(Duration::from_millis(100));
                assert!(!call.is_finished(), "{name}");
                fs::rename(folder.at(FILE), folder.at(OLD)).unwrap();
                drop(other);
                assert_eq!(unavailable(call.join().unwrap()), folder.0, "{name}");
            });
        }
    }

    #[test]
    fn given_a_call_that_waits_for_the_file_then_nobody_can_move_it_aside_until_it_is_done() {
        for (name, call) in CALLS {
            let (folder, _) = with_one_entry();
            let mut cache = folder.open();
            let sqlite = folder.sqlite();
            sqlite.execute_batch("BEGIN EXCLUSIVE").unwrap();
            let other = fs::File::open(&folder.0).unwrap();
            thread::scope(|scope| {
                let call = scope.spawn(move || call(&mut cache));
                thread::sleep(Duration::from_millis(100));
                assert!(other.try_lock().is_err(), "{name}");
                sqlite.execute_batch("COMMIT").unwrap();
                assert_eq!(call.join().unwrap(), Ok(()), "{name}");
            });
            other.try_lock().unwrap();
        }
    }

    #[test]
    fn given_keys_and_entries_that_open_the_same_folder_then_nobody_waits_for_itself() {
        let folder = Folder::new();
        let mut cache = folder.open();
        let stored = BTreeMap::from([(key(1, "rust", 1), with_function("f"))]);
        cache
            .put(stored.iter().inspect(|_| drop(folder.open())))
            .unwrap();
        let keys = stored.keys().inspect(|_| drop(folder.open()));
        assert_eq!(cache.get(keys).unwrap(), stored);
    }
}
