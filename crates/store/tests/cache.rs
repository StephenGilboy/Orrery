//! What the cache keeps, what it gives back and what becomes of its file.
#![cfg(test)]

use std::collections::BTreeMap;
use std::fs::{self, Permissions};
use std::os::unix::fs::{PermissionsExt, symlink};
use std::os::unix::net::UnixListener;
use std::path::{Path, PathBuf};
use std::sync::atomic::{AtomicU64, Ordering};

use core_rules::model::{
    BlobId, Content, ErrorCount, IndexerTag, LineRange, ModelError, ParsedFile, ParsedFunction,
};
use proptest::prelude::*;
use rusqlite::Connection;
use store::cache::{Cache, CacheError, CacheKey};

const FILE: &str = "cache.sqlite";
const JOURNAL: &str = "cache.sqlite-journal";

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

mod security {
    use super::*;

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

    #[test]
    fn given_a_file_that_is_no_cache_when_opened_then_cache_unavailable() {
        for bytes in [&b"no database"[..], b""] {
            let folder = Folder::new();
            fs::write(folder.at(FILE), bytes).unwrap();
            assert_eq!(unavailable(Cache::open(&folder.0)), folder.0);
        }
    }
}
