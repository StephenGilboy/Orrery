//! What the state file keeps, the events of each Walkthrough and the slots, and what was opened
//! last. None of it can be made again.
#![cfg(test)]

use std::collections::BTreeSet;
use std::ffi::OsStr;
use std::fs::{self, Permissions};
use std::os::unix::ffi::OsStrExt;
use std::os::unix::fs::{PermissionsExt, symlink};
use std::os::unix::net::UnixListener;
use std::path::PathBuf;
use std::sync::Barrier;
use std::sync::atomic::{AtomicU64, Ordering};
use std::thread;

use core_rules::map::{BlockId, Slot, SlotEntry, SlotTable};
use core_rules::model::{
    BlobId, CommitId, ErrorCount, IndexerTag, PackageRoot, ParsedFile, PullRequestId, RepoPath,
    StepContents, StepFile, StepKey,
};
use core_rules::walk::{
    Event, EventKind, EventTime, Narration, OpenedStep, OpenedSteps, Walkthrough,
};
use proptest::prelude::*;
use rusqlite::Connection;
use store::cache::{Cache, CacheKey};
use store::state::{Recent, State, StateError};

const FILE: &str = "state.sqlite";
const JOURNAL: &str = "state.sqlite-journal";

/// A folder of the test's own, removed with it. Its name is short, because a socket's path has to
/// be.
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

    fn at(&self, name: &str) -> PathBuf {
        self.0.join(name)
    }

    fn open(&self) -> State {
        State::open(&self.0).unwrap()
    }

    fn sqlite(&self) -> Connection {
        Connection::open(self.at(FILE)).unwrap()
    }

    /// The name and the mode of everything in it.
    fn files(&self) -> Vec<(String, u32)> {
        let entries = fs::read_dir(&self.0).unwrap().map(|entry| entry.unwrap());
        let mut files: Vec<_> = entries
            .map(|entry| {
                let mode = entry.metadata().unwrap().permissions().mode() & 0o777;
                (entry.file_name().into_string().unwrap(), mode)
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

fn pull_request(base: char, head: char) -> PullRequestId {
    let commit = |digit: char| CommitId::new(&digit.to_string().repeat(40)).unwrap();
    PullRequestId {
        base: commit(base),
        head: commit(head),
    }
}

fn key(text: &str) -> StepKey {
    StepKey::parse(text).unwrap()
}

/// Opened with these keys, each Step holding one File of this name.
fn opened(keys: &[&str], file: &str) -> EventKind {
    let steps = keys.iter().map(|at| {
        let file = StepFile::new(RepoPath::new(file).unwrap(), None, vec![]).unwrap();
        OpenedStep {
            key: key(at),
            contents: StepContents::new(vec![file]).unwrap(),
        }
    });
    EventKind::Opened(OpenedSteps::new(steps.collect()).unwrap())
}

fn narrated(at: &str, text: &str, by: &str) -> EventKind {
    EventKind::NarrationSet {
        key: key(at),
        narration: Narration::new(text.to_owned(), by).unwrap(),
    }
}

fn at(millis: i64, kind: EventKind) -> Event {
    let at = EventTime::from_millis(millis);
    Event { at, kind }
}

const KEYS: [&str; 3] = ["code:a", "tests", "paper-trail"];

/// The folder that the error names. Its reason has to say something.
fn unavailable<T>(given: Result<T, StateError>) -> PathBuf {
    let Err(StateError::Unavailable { folder, reason }) = given else {
        panic!("the state file could be used");
    };
    assert!(!reason.is_empty());
    folder
}

/// The id of the Package in this folder, or of the root for none.
fn package(folder: &str) -> BlockId {
    BlockId::package(&PackageRoot::try_from(folder.to_owned()).unwrap())
}

fn entry(parent: Option<&BlockId>, child: &BlockId, slot: u32) -> SlotEntry {
    SlotEntry {
        parent: parent.cloned(),
        child: child.clone(),
        slot: Slot::new(slot),
    }
}

fn table(entries: &[SlotEntry]) -> SlotTable {
    SlotTable::new(entries.to_vec()).unwrap()
}

const RECENT: &str = "recent.json";

fn recent() -> Recent {
    Recent {
        repository: PathBuf::from("/a \"b\"/ü"),
        pull_request: Some(pull_request('a', 'b')),
    }
}

mod security {
    use super::*;

    #[test]
    fn given_a_package_path_that_reads_like_sql_when_its_slot_is_stored_then_it_comes_back() {
        let folder = Folder::new();
        let mut state = folder.open();
        let odd = package("a'; DROP TABLE slots;--\n\"");
        let stored = table(&[entry(None, &odd, 1), entry(Some(&odd), &package("b"), 0)]);
        state.keep_slots(&stored).unwrap();
        assert_eq!(state.slots().unwrap(), stored);
        assert_eq!(state.events(&pull_request('a', 'b')).unwrap(), []);
    }

    #[test]
    fn given_a_link_in_place_of_recent_json_then_it_reads_as_none_and_a_write_leaves_its_target() {
        for name in [RECENT, "recent.json.new"] {
            let (folder, elsewhere) = (Folder::new(), Folder::new());
            recent().write(&elsewhere.0).unwrap();
            let target = elsewhere.at(RECENT);
            fs::set_permissions(&target, Permissions::from_mode(0o644)).unwrap();
            let before = fs::read(&target).unwrap();
            symlink(&target, folder.at(name)).unwrap();
            assert_eq!(Recent::read(&folder.0), None);
            let other = Recent {
                pull_request: None,
                ..recent()
            };
            other.write(&folder.0).unwrap();
            assert_eq!(Recent::read(&folder.0), Some(other));
            assert_eq!(folder.files(), [(RECENT.to_owned(), 0o600)]);
            assert_eq!(fs::read(&target).unwrap(), before);
            assert_eq!(elsewhere.files(), [(RECENT.to_owned(), 0o644)]);
        }
    }

    #[test]
    fn given_narration_that_reads_like_sql_when_it_is_stored_then_it_comes_back_and_nothing_else_changed()
     {
        let folder = Folder::new();
        let mut state = folder.open();
        let (one, two) = (pull_request('a', 'b'), pull_request('a', 'c'));
        let other = at(1, narrated("tests", "other", "n"));
        state.add(&two, [&other]).unwrap();
        let odd = [
            at(
                2,
                opened(&["code:a'; DROP TABLE events;--\n\"", "tests"], "'\"\n;"),
            ),
            at(
                3,
                narrated("tests", "'); DELETE FROM events;--\n\"", "'; --\""),
            ),
            at(
                4,
                EventKind::UnderstoodSet(key("code:a'; DROP TABLE events;--\n\"")),
            ),
        ];
        state.add(&one, &odd).unwrap();
        assert_eq!(state.events(&one).unwrap(), odd);
        assert_eq!(state.events(&two).unwrap(), [other]);
    }

    #[test]
    fn narration_and_names_with_odd_characters_come_back_as_they_were() {
        let folder = Folder::new();
        let mut state = folder.open();
        let odd = [
            at(1, narrated("tests", " a\r\n\0\u{202e} ", " A b ")),
            at(2, narrated("code:a", &"𝄞".repeat(4000), &"é".repeat(100))),
            at(3, narrated("paper-trail", "\u{1b}[31m\\u0000\u{feff}", "")),
        ];
        state.add(&pull_request('a', 'b'), &odd).unwrap();
        assert_eq!(state.events(&pull_request('a', 'b')).unwrap(), odd);
    }

    #[test]
    fn given_a_link_in_place_of_the_file_or_its_journal_when_opened_then_its_target_is_unchanged() {
        for name in [FILE, JOURNAL] {
            let (folder, elsewhere) = (Folder::new(), Folder::new());
            drop(elsewhere.open());
            let target = elsewhere.at(FILE);
            fs::set_permissions(&target, Permissions::from_mode(0o644)).unwrap();
            let before = fs::read(&target).unwrap();
            symlink(&target, folder.at(name)).unwrap();
            assert_eq!(unavailable(State::open(&folder.0)), folder.0);
            assert_eq!(fs::read(&target).unwrap(), before);
            assert_eq!(elsewhere.files(), [(FILE.to_owned(), 0o644)]);
        }
    }

    #[test]
    fn given_a_link_to_nothing_a_folder_or_a_socket_in_place_of_a_file_then_it_is_left_alone() {
        for name in [FILE, JOURNAL] {
            let folder = Folder::new();
            symlink(folder.at("nothing"), folder.at(name)).unwrap();
            assert_eq!(unavailable(State::open(&folder.0)), folder.0);
            assert_eq!(fs::read_dir(&folder.0).unwrap().count(), 1);

            let folder = Folder::new();
            fs::create_dir(folder.at(name)).unwrap();
            assert_eq!(unavailable(State::open(&folder.0)), folder.0);
            assert_eq!(folder.files().len(), 1);

            let folder = Folder::new();
            let _socket = UnixListener::bind(folder.at(name)).unwrap();
            let before = folder.files();
            assert_eq!(unavailable(State::open(&folder.0)), folder.0);
            assert_eq!(folder.files(), before);
        }
    }
}

mod events {
    use super::*;

    /// One of each kind, with times that run backwards.
    fn one_of_each() -> Vec<Event> {
        vec![
            at(9, opened(&KEYS, "x")),
            at(8, EventKind::MarkerMoved(key("tests"))),
            at(7, EventKind::UnderstoodSet(key("tests"))),
            at(6, EventKind::UnderstoodCleared(key("code:a"))),
            at(-5, narrated("tests", "Why.", "n")),
            at(i64::MIN, opened(&KEYS, "y")),
        ]
    }

    #[test]
    fn a_new_file_has_no_events() {
        let state = Folder::new().open();
        assert_eq!(state.events(&pull_request('a', 'b')).unwrap(), []);
    }

    #[test]
    fn events_come_back_in_order_with_their_times_after_the_file_is_closed_and_opened_again() {
        let folder = Folder::new();
        let mut state = folder.open();
        // They share a Commit with the first, or have its two the other way round.
        let others = [('a', 'c'), ('c', 'b'), ('b', 'a')];
        for (millis, (base, head)) in (1..).zip(others) {
            let moved = at(millis, EventKind::MarkerMoved(key("tests")));
            state.add(&pull_request(base, head), [&moved]).unwrap();
        }
        let events = one_of_each();
        for event in &events {
            state.add(&pull_request('a', 'b'), [event]).unwrap();
        }
        drop(state);
        let state = folder.open();
        assert_eq!(state.events(&pull_request('a', 'b')).unwrap(), events);
        for (millis, (base, head)) in (1..).zip(others) {
            let given = state.events(&pull_request(base, head)).unwrap();
            assert_eq!(given, [at(millis, EventKind::MarkerMoved(key("tests")))]);
        }
        assert_eq!(state.events(&pull_request('c', 'a')).unwrap(), []);
    }

    #[test]
    fn a_new_event_takes_the_place_of_the_earlier_one_with_its_subject_and_stands_last() {
        let folder = Folder::new();
        let mut state = folder.open();
        let id = pull_request('a', 'b');
        let mut events = one_of_each();
        state.add(&id, &events).unwrap();
        for (old, new) in [
            (1, EventKind::MarkerMoved(key("code:a"))),
            (1, EventKind::UnderstoodCleared(key("tests"))),
            (1, EventKind::UnderstoodSet(key("code:a"))),
            (1, narrated("tests", "New.", "n")),
        ] {
            let new = at(1, new);
            state.add(&id, [&new]).unwrap();
            assert_eq!(events.remove(old).subject(), new.subject());
            events.push(new);
            assert_eq!(state.events(&id).unwrap(), events);
        }
        // The same Opened once more is one more event.
        let again = events[0].clone();
        state.add(&id, [&again]).unwrap();
        events.push(again);
        assert_eq!(state.events(&id).unwrap(), events);
    }

    #[test]
    fn steps_whose_keys_differ_only_in_case_are_two() {
        let folder = Folder::new();
        let mut state = folder.open();
        let id = pull_request('a', 'b');
        let events = ["code:a", "code:A"].map(|of| at(0, EventKind::UnderstoodSet(key(of))));
        state.add(&id, &events).unwrap();
        assert_eq!(state.events(&id).unwrap(), events);
    }

    #[test]
    fn a_flood_leaves_one_narration_a_step_one_marker_move_and_every_opened() {
        let folder = Folder::new();
        let mut state = folder.open();
        let id = pull_request('a', 'b');
        let text = "𝄞".repeat(4000);
        let first = [at(0, opened(&KEYS, "x")), at(1, opened(&KEYS, "y"))];
        state.add(&id, &first).unwrap();
        let flood: Vec<Event> = (0..300)
            .flat_map(|turn| {
                let step = KEYS[turn % 3];
                let narration = narrated(step, &text, &format!("n{turn}"));
                [narration, EventKind::MarkerMoved(key(step))]
            })
            .map(|kind| at(2, kind))
            .collect();
        // Ten thousand of each: a part one by one, as they would come, and the rest together.
        for event in &flood {
            state.add(&id, [event]).unwrap();
        }
        for _ in 0..33 {
            state.add(&id, &flood).unwrap();
        }
        let left = state.events(&id).unwrap();
        assert_eq!(left[..2], first);
        // The last turn of each Step, and the very last Marker move.
        let last = &flood[flood.len() - 6..];
        assert_eq!(left[2..], [0, 2, 4, 5].map(|place| last[place].clone()));
        assert!(fs::metadata(folder.at(FILE)).unwrap().len() < 1_000_000);
    }

    #[test]
    fn given_a_second_event_that_cant_be_stored_then_the_first_is_not_either_and_nothing_is_lost() {
        let folder = Folder::new();
        let mut state = folder.open();
        let id = pull_request('a', 'b');
        let before = one_of_each();
        state.add(&id, &before).unwrap();
        let refuse = "CREATE TRIGGER t BEFORE INSERT ON events WHEN new.subject = 'marker'
            BEGIN SELECT RAISE(ABORT, 'refused'); END";
        folder.sqlite().execute_batch(refuse).unwrap();
        let two = [
            at(1, narrated("tests", "New.", "n")),
            at(2, EventKind::MarkerMoved(key("tests"))),
        ];
        assert_eq!(unavailable(state.add(&id, &two)), folder.0);
        assert_eq!(state.events(&id).unwrap(), before);
    }

    #[test]
    fn the_file_itself_refuses_a_second_event_with_one_subject() {
        let folder = Folder::new();
        let id = pull_request('a', 'b');
        folder.open().add(&id, &one_of_each()).unwrap();
        let again = "INSERT INTO events (base, head, subject, event)
            SELECT base, head, subject, event FROM events WHERE subject";
        for (which, stored) in [("IS NULL", true), ("= 'marker'", false)] {
            let given = folder.sqlite().execute(&format!("{again} {which}"), []);
            assert_eq!(given.is_ok(), stored, "{which}");
        }
    }

    fn any_events() -> impl Strategy<Value = Vec<Event>> {
        let step = || prop::sample::select(KEYS.to_vec());
        let kind = prop_oneof![
            (1..=3_usize, "[xy]").prop_map(|(count, file)| opened(&KEYS[..count], &file)),
            step().prop_map(|at| EventKind::MarkerMoved(key(at))),
            step().prop_map(|at| EventKind::UnderstoodSet(key(at))),
            step().prop_map(|at| EventKind::UnderstoodCleared(key(at))),
            (step(), "\\PC{0,9}x", ".{0,9}").prop_map(|(at, text, by)| narrated(at, &text, &by)),
        ];
        let event = (any::<i64>(), kind).prop_map(|(millis, kind)| at(millis, kind));
        prop::collection::vec(event, 0..16)
    }

    proptest! {
        #[test]
        fn any_events_that_are_stored_add_up_to_the_same_walkthrough(
            events in any_events(),
            cut in 0..16_usize,
        ) {
            let folder = Folder::new();
            let mut state = folder.open();
            let id = pull_request('a', 'b');
            let (one, two) = events.split_at(cut.min(events.len()));
            state.add(&id, one).unwrap();
            state.add(&id, two).unwrap();
            let left = state.events(&id).unwrap();
            prop_assert_eq!(Walkthrough::fold(&left), Walkthrough::fold(&events));
            let subjects: Vec<_> = left.iter().filter_map(Event::subject).collect();
            let different: BTreeSet<_> = subjects.iter().collect();
            prop_assert_eq!(subjects.len(), different.len());
        }
    }
}

mod slots {
    use super::*;

    #[test]
    fn a_new_file_has_an_empty_slot_table() {
        assert_eq!(Folder::new().open().slots().unwrap(), SlotTable::default());
    }

    #[test]
    fn slots_come_back_after_a_restart_each_under_its_parent() {
        let folder = Folder::new();
        let (root, a, b) = (package(""), package("a"), package("b"));
        // The same child under no parent, under the root Package and under another.
        let stored = table(&[
            entry(None, &a, 0),
            entry(Some(&root), &a, 7),
            entry(Some(&b), &a, 0),
            entry(None, &root, u32::MAX),
        ]);
        folder.open().keep_slots(&stored).unwrap();
        assert_eq!(folder.open().slots().unwrap(), stored);
        // Each is found again under its own parent, so none is new.
        folder.open().keep_slots(&stored).unwrap();
        assert_eq!(folder.open().slots().unwrap(), stored);
    }

    #[test]
    fn a_later_table_only_adds() {
        let folder = Folder::new();
        let mut state = folder.open();
        let children = ["a", "b", "c"].map(package);
        let first = table(&[entry(None, &children[0], 0), entry(None, &children[1], 2)]);
        state.keep_slots(&first).unwrap();
        state.keep_slots(&first).unwrap();
        assert_eq!(state.slots().unwrap(), first);
        // One with fewer takes none away.
        state.keep_slots(&SlotTable::default()).unwrap();
        state
            .keep_slots(&table(&[entry(None, &children[1], 2)]))
            .unwrap();
        assert_eq!(state.slots().unwrap(), first);

        let more = first.with(None, children.clone());
        assert_eq!(more.slot(None, &children[2]), Some(Slot::new(1)));
        state.keep_slots(&more).unwrap();
        assert_eq!(state.slots().unwrap(), more);
    }

    #[test]
    fn a_table_that_disagrees_with_the_stored_one_is_refused_and_none_of_it_is_stored() {
        let folder = Folder::new();
        let mut state = folder.open();
        let (a, b, c) = (package("a"), package("b"), package("c"));
        let stored = table(&[entry(None, &b, 1), entry(Some(&a), &b, 5)]);
        state.keep_slots(&stored).unwrap();
        for other in [
            // The child has another slot, or its slot another child.
            [entry(None, &a, 0), entry(None, &b, 2)],
            [entry(None, &a, 0), entry(None, &c, 1)],
            [entry(None, &a, 0), entry(Some(&a), &c, 5)],
        ] {
            let given = state.keep_slots(&table(&other));
            assert_eq!(given, Err(StateError::SlotsChanged));
            assert_eq!(state.slots().unwrap(), stored);
        }
    }

    #[test]
    fn given_two_that_give_slots_from_one_table_then_the_second_has_to_read_it_again() {
        let folder = Folder::new();
        let (mut one, mut two) = (folder.open(), folder.open());
        let read = two.slots().unwrap();
        one.keep_slots(&read.with(None, [package("a")])).unwrap();
        let laid_out = read.with(None, [package("b")]);
        assert_eq!(two.keep_slots(&laid_out), Err(StateError::SlotsChanged));
        let again = two.slots().unwrap().with(None, [package("b")]);
        two.keep_slots(&again).unwrap();
        assert_eq!(one.slots().unwrap(), again);
        assert_eq!(again.slot(None, &package("b")), Some(Slot::new(1)));
    }

    #[test]
    fn given_four_that_give_slots_at_once_then_each_has_to_read_again_at_most_and_none_is_lost() {
        let folder = Folder::new();
        let start = Barrier::new(4);
        thread::scope(|scope| {
            for writer in ["a", "b", "c", "d"] {
                let (folder, start) = (&folder, &start);
                scope.spawn(move || {
                    let mut state = folder.open();
                    start.wait();
                    for n in 0..15 {
                        let child = package(&format!("{writer}/{n}"));
                        loop {
                            let table = state.slots().unwrap().with(None, [child.clone()]);
                            match state.keep_slots(&table) {
                                Err(StateError::SlotsChanged) => {}
                                kept => break kept.unwrap(),
                            }
                        }
                    }
                });
            }
        });
        let slots: Vec<_> = folder.open().slots().unwrap().entries().collect();
        assert_eq!(slots.len(), 60);
        assert!(slots.iter().all(|one| one.slot.get() < 60));
    }

    #[test]
    fn the_file_itself_refuses_a_second_slot_for_a_child_and_a_second_child_for_a_slot() {
        let folder = Folder::new();
        let mut state = folder.open();
        state
            .keep_slots(&table(&[entry(None, &package("a"), 0)]))
            .unwrap();
        for row in ["'', 'package:a', 1", "'', 'package:b', 0"] {
            let insert = format!("INSERT INTO slots VALUES ({row})");
            assert!(folder.sqlite().execute(&insert, []).is_err(), "{row}");
        }
    }

    #[test]
    fn given_a_slot_that_cant_be_stored_or_read_then_the_state_file_is_unavailable() {
        let folder = Folder::new();
        let mut state = folder.open();
        let refuse = "CREATE TRIGGER t BEFORE INSERT ON slots WHEN new.slot = 1
            BEGIN SELECT RAISE(ABORT, 'refused'); END";
        folder.sqlite().execute_batch(refuse).unwrap();
        let two = table(&[entry(None, &package("a"), 0), entry(None, &package("b"), 1)]);
        assert_eq!(unavailable(state.keep_slots(&two)), folder.0);
        assert_eq!(state.slots().unwrap(), SlotTable::default());

        for row in [
            "'', 'a', 0",
            "'x', 'package:a', 0",
            "'', 'package:a', -1",
            "'', 'package:a', 4294967296",
            "'', 'secret', 4242424242424",
            "'secret', 'package:a', 0",
            "'', CAST(x'ff' AS TEXT), 0",
        ] {
            let sqlite = folder.sqlite();
            let insert = format!("DELETE FROM slots; INSERT INTO slots VALUES ({row})");
            sqlite.execute_batch(&insert).unwrap();
            let error = state.slots().unwrap_err();
            let text = format!("{error} {error:?}");
            assert!(!text.contains("secret") && !text.contains("4242"), "{text}");
            assert_eq!(unavailable::<()>(Err(error)), folder.0, "{row}");
            assert_eq!(unavailable(state.keep_slots(&two)), folder.0, "{row}");
        }
    }
}

mod what_was_opened_last {
    use super::*;

    #[test]
    fn it_comes_back_with_and_without_a_pull_request_and_the_later_one_counts() {
        let folder = Folder::new();
        assert_eq!(Recent::read(&folder.0), None);
        let alone = Recent {
            pull_request: None,
            ..recent()
        };
        for last in [recent(), alone, recent()] {
            last.write(&folder.0).unwrap();
            assert_eq!(Recent::read(&folder.0), Some(last));
            assert_eq!(folder.files(), [(RECENT.to_owned(), 0o600)]);
        }
    }

    #[test]
    fn four_that_write_at_once_all_can_and_one_of_them_counts() {
        let folder = Folder::new();
        let start = Barrier::new(4);
        thread::scope(|scope| {
            for _ in 0..4 {
                scope.spawn(|| {
                    start.wait();
                    for _ in 0..25 {
                        recent().write(&folder.0).unwrap();
                    }
                });
            }
        });
        assert_eq!(Recent::read(&folder.0), Some(recent()));
    }

    #[test]
    fn its_json_never_changes() {
        let folder = Folder::new();
        recent().write(&folder.0).unwrap();
        let json = format!(
            r#"{{"repository":"/a \"b\"/ü","pull_request":{{"base":"{}","head":"{}"}}}}"#,
            "a".repeat(40),
            "b".repeat(40)
        );
        assert_eq!(fs::read_to_string(folder.at(RECENT)).unwrap(), json);
    }

    #[test]
    fn given_one_that_is_damaged_when_read_then_there_is_none_and_a_write_mends_it() {
        let folder = Folder::new();
        let damaged = [
            "",
            "{",
            "null",
            r#"{"repository":"/a"}"#,
            r#"{"pull_request":null}"#,
            r#"{"repository":"/a","pull_request":{"base":"a","head":"b"}}"#,
        ];
        for json in damaged {
            fs::write(folder.at(RECENT), json).unwrap();
            assert_eq!(Recent::read(&folder.0), None, "{json}");
        }
        fs::write(folder.at(RECENT), b"\xff").unwrap();
        assert_eq!(Recent::read(&folder.0), None);
        // What a write that was cut off leaves.
        fs::write(folder.at("recent.json.new"), "{").unwrap();
        recent().write(&folder.0).unwrap();
        assert_eq!(Recent::read(&folder.0), Some(recent()));
        assert_eq!(folder.files(), [(RECENT.to_owned(), 0o600)]);
    }

    #[test]
    fn given_no_folder_or_something_in_the_way_when_written_then_the_error_names_the_folder() {
        let folder = Folder::new();
        let missing = folder.at("missing");
        assert_eq!(unavailable(recent().write(&missing)), missing);
        assert_eq!(Recent::read(&missing), None);
        // JSON has no way to write this path.
        let unwritable = Recent {
            repository: PathBuf::from(OsStr::from_bytes(b"/\xff")),
            ..recent()
        };
        assert_eq!(unavailable(unwritable.write(&folder.0)), folder.0);
        assert_eq!(folder.files(), []);
        fs::create_dir(folder.at(RECENT)).unwrap();
        assert_eq!(unavailable(recent().write(&folder.0)), folder.0);
        assert_eq!(Recent::read(&folder.0), None);
    }
}

mod file {
    use super::*;

    #[test]
    fn the_file_is_the_owners_only_and_nothing_else_is_made() {
        let folder = Folder::new();
        let id = pull_request('a', 'b');
        let event = at(1, opened(&KEYS, "x"));
        folder.open().add(&id, [&event]).unwrap();
        let only = [(FILE.to_owned(), 0o600)];
        assert_eq!(folder.files(), only);
        for other in [0o644, 0o400] {
            fs::set_permissions(folder.at(FILE), Permissions::from_mode(other)).unwrap();
            let state = folder.open();
            assert_eq!(folder.files(), only, "{other:o}");
            assert_eq!(state.events(&id).unwrap(), std::slice::from_ref(&event));
        }
    }

    #[test]
    fn given_a_folder_behind_a_link_when_opened_then_the_file_is_in_that_folder() {
        let (folder, elsewhere) = (Folder::new(), Folder::new());
        let link = elsewhere.at("link");
        symlink(&folder.0, &link).unwrap();
        drop(State::open(&link).unwrap());
        assert_eq!(folder.files(), [(FILE.to_owned(), 0o600)]);
    }

    #[test]
    fn given_no_folder_when_opened_then_the_error_names_it_and_none_is_made() {
        let folder = Folder::new();
        let missing = folder.at("missing");
        let given = State::open(&missing).err().unwrap();
        let text = given.to_string();
        assert!(text.contains(missing.to_str().unwrap()), "{text}");
        assert!(text.contains("No such file"), "{text}");
        assert_eq!(folder.files(), []);
    }

    #[test]
    fn given_the_cache_beside_it_when_that_is_deleted_and_made_again_then_not_a_byte_changes() {
        let folder = Folder::new();
        let id = pull_request('a', 'b');
        let event = at(1, opened(&KEYS, "x"));
        folder.open().add(&id, [&event]).unwrap();
        let before = fs::read(folder.at(FILE)).unwrap();
        let entry = CacheKey {
            blob: BlobId::new(&"c".repeat(40)).unwrap(),
            tag: IndexerTag::new("rust", 1).unwrap(),
        };
        let parsed = ParsedFile::read(b"x\n", [], ErrorCount::new(0));
        for _ in 0..2 {
            Cache::open(&folder.0)
                .unwrap()
                .put([(&entry, &parsed)])
                .unwrap();
            fs::remove_file(folder.at("cache.sqlite")).unwrap();
        }
        assert_eq!(fs::read(folder.at(FILE)).unwrap(), before);
        assert_eq!(folder.open().events(&id).unwrap(), [event]);
    }

    #[test]
    fn given_a_write_that_was_cut_off_when_opened_then_what_was_there_before_is() {
        let (folder, copy) = (Folder::new(), Folder::new());
        let id = pull_request('a', 'b');
        let events: Vec<_> = (0..200).map(|n| at(n, opened(&KEYS, "x"))).collect();
        folder.open().add(&id, &events).unwrap();
        let before = fs::read(folder.at(FILE)).unwrap();
        // With room for one page, SQLite writes into the file long before the end.
        let sqlite = folder.sqlite();
        sqlite
            .execute_batch("PRAGMA cache_size = 1; BEGIN; UPDATE events SET event = 'cut off'")
            .unwrap();
        for name in [FILE, JOURNAL] {
            fs::copy(folder.at(name), copy.at(name)).unwrap();
        }
        assert!(fs::read(copy.at(FILE)).unwrap() != before);
        assert_eq!(copy.open().events(&id).unwrap(), events);
        assert_eq!(copy.files(), [(FILE.to_owned(), 0o600)]);
    }

    #[test]
    fn given_two_that_have_it_open_when_each_adds_events_then_all_are_there() {
        let folder = Folder::new();
        let start = Barrier::new(4);
        thread::scope(|scope| {
            for head in ['b', 'c', 'd', 'e'] {
                let (folder, start) = (&folder, &start);
                scope.spawn(move || {
                    start.wait();
                    let mut state = folder.open();
                    for millis in 0..20 {
                        let event = at(millis, opened(&KEYS, "x"));
                        state.add(&pull_request('a', head), [&event]).unwrap();
                    }
                });
            }
        });
        let state = folder.open();
        for head in ['b', 'c', 'd', 'e'] {
            assert_eq!(state.events(&pull_request('a', head)).unwrap().len(), 20);
        }
    }

    /// Until a file that isn't sound is set aside, it stays as it is and can't be used.
    #[test]
    fn given_a_file_that_isnt_sound_when_opened_then_it_is_refused_and_unchanged() {
        let folder = Folder::new();
        let id = pull_request('a', 'b');
        folder
            .open()
            .add(&id, [&at(1, opened(&KEYS, "x"))])
            .unwrap();
        let sound = fs::read(folder.at(FILE)).unwrap();
        let mut newer = sound.clone();
        newer[63] += 1;
        let cases = [
            &[][..],
            b"no database",
            &sound[..50],
            &sound[..sound.len() - 1],
            &newer,
        ];
        for bytes in cases {
            fs::write(folder.at(FILE), bytes).unwrap();
            assert_eq!(unavailable(State::open(&folder.0)), folder.0);
            assert_eq!(fs::read(folder.at(FILE)).unwrap(), bytes);
        }
        for change in ["DROP INDEX events_by_subject", "CREATE TABLE more (x)"] {
            fs::write(folder.at(FILE), &sound).unwrap();
            folder.sqlite().execute_batch(change).unwrap();
            assert_eq!(unavailable(State::open(&folder.0)), folder.0, "{change}");
        }
    }

    #[test]
    fn given_an_event_that_cant_be_read_then_the_error_holds_none_of_it() {
        let folder = Folder::new();
        let mut state = folder.open();
        let id = pull_request('a', 'b');
        state
            .add(&id, [&at(1, narrated("tests", "secret", "n"))])
            .unwrap();
        let spoil = "UPDATE events SET event = replace(event, '{\"key\"', '\"secret\", {\"key\"')";
        assert_eq!(folder.sqlite().execute(spoil, []).unwrap(), 1);
        let error = state.events(&id).unwrap_err();
        assert!(!format!("{error} {error:?}").contains("secret"));
        assert_eq!(unavailable::<()>(Err(error)), folder.0);
    }
}
