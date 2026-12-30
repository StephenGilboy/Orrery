//! What the state file keeps, the events of each Walkthrough and the slots, and what was opened
//! last. None of it can be made again.
#![cfg(test)]

#[path = "state/explanations.rs"]
mod explanations;

use std::collections::BTreeSet;
use std::ffi::OsStr;
use std::fs::{self, Permissions};
use std::os::unix::ffi::OsStrExt;
use std::os::unix::fs::{PermissionsExt, symlink};
use std::os::unix::net::UnixListener;
use std::path::{Path, PathBuf};
use std::sync::atomic::{AtomicU64, Ordering};
use std::sync::{Barrier, Mutex, Once};
use std::thread;
use std::time::Duration;

use core_rules::map::{BlockId, Slot, SlotEntry, SlotTable};
use core_rules::model::{
    BlobId, CommitId, ErrorCount, IndexerTag, PackageRoot, ParsedFile, PullRequestId, RepoPath,
    Side, StepContents, StepFile, StepKey,
};
use core_rules::walk::{
    Annotation, AnnotationDraft, Event, EventKind, EventTime, FunctionExplanation, LitUp, MapPlace,
    Narration, OpenedStep, OpenedSteps, Tour, View, Walkthrough,
};
use proptest::prelude::*;
use rusqlite::Connection;
use store::cache::{Cache, CacheKey};
use store::state::{ExplanationNotKept, Opened, Recent, State, StateError, StoredEvents};

const FILE: &str = "state.sqlite";
const JOURNAL: &str = "state.sqlite-journal";

/// A folder of the test's own, removed with it. Its name is short, because a socket's path has to
/// be.
struct Folder(PathBuf);

impl Folder {
    fn new() -> Self {
        static NEXT: AtomicU64 = AtomicU64::new(0);
        // On macOS it is behind a link, and the state file names real paths.
        let temporary = fs::canonicalize(std::env::temp_dir()).unwrap();
        loop {
            let name = format!("orrery-s{}", NEXT.fetch_add(1, Ordering::Relaxed));
            let path = temporary.join(name);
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

    /// Nothing may be set aside in it.
    fn open(&self) -> State {
        let opened = open(&self.0).unwrap();
        assert_eq!(opened.set_aside, [""; 0].map(PathBuf::from));
        opened.state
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

fn open(folder: &Path) -> Result<Opened, StateError> {
    State::open(folder, Path::new("/repo"))
}

/// All of them have to be readable.
fn events_of(state: &State, id: &PullRequestId) -> Vec<Event> {
    let stored = state.events(id).unwrap();
    assert_eq!((stored.unreadable_opened, stored.unreadable_others), (0, 0));
    stored.events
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

/// The same with these Annotations.
fn annotated(at: &str, text: &str, annotations: Vec<AnnotationDraft>, by: &str) -> EventKind {
    EventKind::NarrationSet {
        key: key(at),
        narration: Narration::with_annotations(text.to_owned(), annotations, by).unwrap(),
    }
}

fn about(
    (side, path): (Side, &str),
    (first, last): (u32, u32),
    part: Option<&str>,
    words: &str,
) -> AnnotationDraft {
    AnnotationDraft {
        side,
        path: path.to_owned(),
        first,
        last,
        part: part.map(str::to_owned),
        words: words.to_owned(),
    }
}

/// As many as a Narration can have, and not in the order of their lines. Two are the same.
fn eight(words: &str) -> Vec<AnnotationDraft> {
    let (head, base) = ((Side::Head, "src/a.rs"), (Side::Base, "src/a.rs"));
    vec![
        about(head, (148, 148), None, words),
        about(head, (139, 142), None, "It asks."),
        about(head, (139, 139), Some("if a"), "If a."),
        about(head, (139, 139), Some("return b"), "Then b."),
        about(base, (118, 118), None, "Before."),
        about((Side::Head, "tests/b c.rs"), (1, 20), None, "Tried."),
        about(
            (Side::Base, "old.rs"),
            (u32::MAX, u32::MAX),
            None,
            "The end.",
        ),
        about(head, (148, 148), None, words),
    ]
}

fn view(place: &str, side: Side, lit: &[(&str, Option<&str>)], words: &str) -> View {
    let parse = |text: &str| MapPlace::parse(text).unwrap();
    let lit = lit
        .iter()
        .map(|(thing, label)| LitUp::new(parse(thing), label.map(str::to_owned)).unwrap());
    View::new(parse(place), side, lit.collect(), words.to_owned()).unwrap()
}

/// A Tour with a View at each sort of place.
fn toured(words: &str, by: &str) -> EventKind {
    let function = "function:src/a.rs//a::b";
    let step = "step:3.1:function:src/a.rs//a::b";
    let views = vec![
        view("system:", Side::Base, &[("group:shared", None)], words),
        view("group:named:cadence", Side::Head, &[], "Next."),
        view(
            "file:src/a.rs",
            Side::Base,
            &[(function, None)],
            "The File.",
        ),
        view(
            function,
            Side::Head,
            &[(step, Some("keep it")), (function, None)],
            "It.",
        ),
        view(step, Side::Head, &[], "In it."),
    ];
    EventKind::TourSet(Tour::new(views, by).unwrap())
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

/// The id of the group with this text after `group:`.
fn group(text: &str) -> BlockId {
    BlockId::parse(&format!("group:{text}")).unwrap()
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
        assert_eq!(events_of(&state, &pull_request('a', 'b')), []);
    }

    #[test]
    fn given_a_group_and_a_tour_that_read_like_sql_when_stored_then_they_come_back() {
        let folder = Folder::new();
        let mut state = folder.open();
        let odd = "'); DELETE FROM events; DROP TABLE slots;--\n\"";
        let slots = [
            entry(Some(&BlockId::system()), &group(&format!("named:{odd}")), 0),
            entry(Some(&BlockId::system()), &group(&format!("alone:{odd}")), 1),
        ];
        state.keep_slots(&table(&slots)).unwrap();
        let place = format!("function:{odd}//{odd}");
        let lit = [(place.as_str(), Some("'; --\""))];
        let views = vec![view(&place, Side::Base, &lit, odd)];
        let events = [
            at(1, narrated("tests", "other", "n")),
            at(2, EventKind::TourSet(Tour::new(views, "'; --\"").unwrap())),
        ];
        let id = pull_request('a', 'b');
        state.add(&id, &events).unwrap();
        let state = folder.open();
        assert_eq!(events_of(&state, &id), events);
        assert_eq!(state.slots().unwrap(), table(&slots));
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
        assert_eq!(events_of(&state, &one), odd);
        assert_eq!(events_of(&state, &two), [other]);
    }

    #[test]
    fn given_annotations_that_read_like_sql_when_stored_then_they_come_back() {
        let folder = Folder::new();
        let mut state = folder.open();
        let id = pull_request('a', 'b');
        let sql = "x'); DROP TABLE events; --";
        let all = vec![about((Side::Base, sql), (1, 1), Some(sql), sql)];
        let events = [
            at(1, EventKind::UnderstoodSet(key("tests"))),
            at(2, annotated("tests", "Why.", all, "n")),
        ];
        state.add(&id, &events).unwrap();
        assert_eq!(events_of(&folder.open(), &id), events);
    }

    #[test]
    fn annotations_with_odd_characters_come_back_as_they_were() {
        let folder = Folder::new();
        let mut state = folder.open();
        let odd = " a\r\n\0\u{202e}\u{1b}[31m\\u0000\u{feff}𝄞\" ";
        let all = vec![about((Side::Head, "ü 𝄞\".rs"), (3, 3), Some(odd), odd)];
        let events = [at(1, annotated("tests", "Why.", all, "n"))];
        state.add(&pull_request('a', 'b'), &events).unwrap();
        assert_eq!(events_of(&folder.open(), &pull_request('a', 'b')), events);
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
        assert_eq!(events_of(&state, &pull_request('a', 'b')), odd);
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
            assert_eq!(unavailable(open(&folder.0)), folder.0);
            assert_eq!(fs::read(&target).unwrap(), before);
            assert_eq!(elsewhere.files(), [(FILE.to_owned(), 0o644)]);
        }
    }

    #[test]
    fn given_a_link_to_nothing_a_folder_or_a_socket_in_place_of_a_file_then_it_is_left_alone() {
        for name in [FILE, JOURNAL] {
            let folder = Folder::new();
            symlink(folder.at("nothing"), folder.at(name)).unwrap();
            assert_eq!(unavailable(open(&folder.0)), folder.0);
            assert_eq!(fs::read_dir(&folder.0).unwrap().count(), 1);

            let folder = Folder::new();
            fs::create_dir(folder.at(name)).unwrap();
            assert_eq!(unavailable(open(&folder.0)), folder.0);
            assert_eq!(folder.files().len(), 1);

            let folder = Folder::new();
            let _socket = UnixListener::bind(folder.at(name)).unwrap();
            let before = folder.files();
            assert_eq!(unavailable(open(&folder.0)), folder.0);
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
            at(-5, annotated("tests", "Why.", eight("Here."), "n")),
            at(4, toured("Here.", "n")),
            at(i64::MIN, opened(&KEYS, "y")),
        ]
    }

    #[test]
    fn a_new_file_has_no_events() {
        let folder = Folder::new();
        let state = folder.open();
        assert_eq!(events_of(&state, &pull_request('a', 'b')), []);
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
        assert_eq!(events_of(&state, &pull_request('a', 'b')), events);
        for (millis, (base, head)) in (1..).zip(others) {
            let given = events_of(&state, &pull_request(base, head));
            assert_eq!(given, [at(millis, EventKind::MarkerMoved(key("tests")))]);
        }
        assert_eq!(events_of(&state, &pull_request('c', 'a')), []);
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
            (6, annotated("tests", "New.", eight("New."), "n")),
            (1, toured("New.", "")),
        ] {
            let new = at(1, new);
            state.add(&id, [&new]).unwrap();
            assert_eq!(events.remove(old).subject(), new.subject());
            events.push(new);
            assert_eq!(events_of(&state, &id), events);
        }
        // The same Opened once more is one more event.
        let again = events[0].clone();
        state.add(&id, [&again]).unwrap();
        events.push(again);
        assert_eq!(events_of(&state, &id), events);
    }

    #[test]
    fn steps_whose_keys_differ_only_in_case_are_two() {
        let folder = Folder::new();
        let mut state = folder.open();
        let id = pull_request('a', 'b');
        let events = ["code:a", "code:A"].map(|of| at(0, EventKind::UnderstoodSet(key(of))));
        state.add(&id, &events).unwrap();
        assert_eq!(events_of(&state, &id), events);
    }

    #[test]
    fn a_new_tour_leaves_the_tour_of_another_pull_request_alone() {
        let folder = Folder::new();
        let mut state = folder.open();
        let (one, two) = (pull_request('a', 'b'), pull_request('a', 'c'));
        let tours = ["First.", "Second.", "Third."].map(|words| at(1, toured(words, "n")));
        state.add(&one, [&tours[0]]).unwrap();
        state.add(&two, [&tours[1]]).unwrap();
        state.add(&one, [&tours[2]]).unwrap();
        let state = folder.open();
        assert_eq!(events_of(&state, &one), tours[2..]);
        assert_eq!(events_of(&state, &two), tours[1..2]);
    }

    #[test]
    fn a_narration_with_eight_annotations_comes_back_after_a_restart_until_a_new_one_is_there() {
        let folder = Folder::new();
        let id = pull_request('a', 'b');
        let mut events = vec![
            at(1, annotated("code:a", "One.", eight("One."), "n")),
            at(2, annotated("tests", "Two.", eight("Two."), "n")),
        ];
        folder.open().add(&id, &events).unwrap();
        let stored = events_of(&folder.open(), &id);
        assert_eq!(stored, events);
        let EventKind::NarrationSet { narration, .. } = &stored[1].kind else {
            panic!("no Narration came back");
        };
        assert_eq!(narration.annotations().len(), Narration::MOST_ANNOTATIONS);
        let drafts = narration
            .annotations()
            .iter()
            .cloned()
            .map(AnnotationDraft::from);
        assert_eq!(drafts.collect::<Vec<_>>(), eight("Two."));

        // One without any leaves none, and those of the other Step stay.
        let new = at(3, narrated("tests", "Three.", "n"));
        folder.open().add(&id, [&new]).unwrap();
        events[1] = new;
        assert_eq!(events_of(&folder.open(), &id), events);
    }

    #[test]
    fn a_flood_of_the_longest_annotations_leaves_one_narration_a_step_and_every_mark() {
        let folder = Folder::new();
        let mut state = folder.open();
        let id = pull_request('a', 'b');
        let marked = at(1, EventKind::UnderstoodSet(key("tests")));
        state.add(&id, [&marked]).unwrap();
        let (words, part) = (
            "𝄞".repeat(Annotation::LIMIT),
            "𝄞".repeat(Annotation::PART_LIMIT),
        );
        let longest = about((Side::Head, "a"), (1, 1), Some(&part), &words);
        let all = vec![longest; Narration::MOST_ANNOTATIONS];
        let text = "𝄞".repeat(Narration::LIMIT);
        let flood: Vec<_> = (0..100)
            .map(|n| at(n, annotated("tests", &text, all.clone(), &format!("n{n}"))))
            .collect();
        for event in &flood {
            state.add(&id, [event]).unwrap();
        }
        assert_eq!(events_of(&state, &id), [marked, flood[99].clone()]);
        assert!(fs::metadata(folder.at(FILE)).unwrap().len() < 1_000_000);
    }

    #[test]
    fn a_flood_of_the_largest_tours_leaves_the_last_and_every_mark() {
        let folder = Folder::new();
        let mut state = folder.open();
        let id = pull_request('a', 'b');
        let marked = at(1, EventKind::UnderstoodSet(key("tests")));
        state.add(&id, [&marked]).unwrap();
        let label = "𝄞".repeat(LitUp::LIMIT);
        let things: Vec<_> = (0..View::MOST_LIT).map(|n| format!("file:{n}")).collect();
        let lit: Vec<_> = things
            .iter()
            .map(|thing| (thing.as_str(), Some(label.as_str())))
            .collect();
        let one = view("system:", Side::Head, &lit, &"𝄞".repeat(View::LIMIT));
        let views = vec![one; Tour::MOST_VIEWS];
        let flood: Vec<_> = (0..100)
            .map(|n| {
                let tour = Tour::new(views.clone(), &format!("n{n}")).unwrap();
                at(n, EventKind::TourSet(tour))
            })
            .collect();
        for event in &flood {
            state.add(&id, [event]).unwrap();
        }
        assert_eq!(events_of(&state, &id), [marked, flood[99].clone()]);
        assert!(fs::metadata(folder.at(FILE)).unwrap().len() < 1_000_000);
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
        let left = events_of(&state, &id);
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
        assert_eq!(events_of(&state, &id), before);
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

    fn any_annotation() -> impl Strategy<Value = AnnotationDraft> {
        let side = prop::sample::select(vec![Side::Base, Side::Head]);
        let part = prop::option::of("\\PC{0,9}x");
        (
            side,
            "[a-z' ]{1,9}",
            1..u32::MAX - 19,
            0..20_u32,
            part,
            "\\PC{0,9}x",
        )
            .prop_map(|(side, path, first, more, part, words)| {
                // Only an Annotation of one line has a part.
                let last = first + if part.is_some() { 0 } else { more };
                about((side, &path), (first, last), part.as_deref(), &words)
            })
    }

    fn any_events() -> impl Strategy<Value = Vec<Event>> {
        let step = || prop::sample::select(KEYS.to_vec());
        let kind = prop_oneof![
            (1..=3_usize, "[xy]").prop_map(|(count, file)| opened(&KEYS[..count], &file)),
            step().prop_map(|at| EventKind::MarkerMoved(key(at))),
            step().prop_map(|at| EventKind::UnderstoodSet(key(at))),
            step().prop_map(|at| EventKind::UnderstoodCleared(key(at))),
            (
                step(),
                "\\PC{0,9}x",
                prop::collection::vec(any_annotation(), 0..=Narration::MOST_ANNOTATIONS),
                ".{0,9}",
            )
                .prop_map(|(at, text, all, by)| annotated(at, &text, all, &by)),
            ("\\PC{0,9}x", ".{0,9}").prop_map(|(text, by)| toured(&text, &by)),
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
            let left = events_of(&state, &id);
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
    fn slots_of_groups_come_back_after_a_restart_beside_those_of_packages() {
        let folder = Folder::new();
        let (system, a) = (BlockId::system(), package("a"));
        let groups = ["named:fugue", "alone:tools/x", "shared", "root"].map(group);
        // The same slots as the Packages have, which stand under no parent or another.
        let stored = table(&[
            entry(None, &a, 0),
            entry(None, &package(""), 1),
            entry(Some(&a), &package("b"), 0),
            entry(Some(&system), &groups[0], 1),
            entry(Some(&system), &groups[1], 0),
            entry(Some(&system), &groups[2], u32::MAX),
            entry(Some(&system), &groups[3], 2),
        ]);
        folder.open().keep_slots(&stored).unwrap();
        assert_eq!(folder.open().slots().unwrap(), stored);

        let more = stored.with(
            Some(system.clone()),
            [groups[1].clone(), group("named:canon")],
        );
        assert_eq!(
            more.slot(Some(&system), &group("named:canon")),
            Some(Slot::new(3))
        );
        folder.open().keep_slots(&more).unwrap();
        assert_eq!(folder.open().slots().unwrap(), more);

        // A group that has another slot by now, or whose slot has another group.
        for other in [(&groups[0], 5), (&group("named:round"), 1)] {
            let disagrees = [
                entry(Some(&system), &group("named:new"), 9),
                entry(Some(&system), other.0, other.1),
            ];
            let given = folder.open().keep_slots(&table(&disagrees));
            assert_eq!(given, Err(StateError::SlotsChanged));
            assert_eq!(folder.open().slots().unwrap(), more);
        }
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
        // Opened out here, since a thread that fails before the barrier leaves the others waiting.
        let writers = ["a", "b", "c", "d"].map(|writer| (writer, folder.open()));
        thread::scope(|scope| {
            for (writer, mut state) in writers {
                let start = &start;
                scope.spawn(move || {
                    start.wait();
                    for n in 0..15 {
                        let child = package(&format!("{writer}/{n}"));
                        // Each refusal takes a slot of another writer, and those have 45.
                        let kept = (0..46).any(|_| {
                            let table = state.slots().unwrap().with(None, [child.clone()]);
                            match state.keep_slots(&table) {
                                Err(StateError::SlotsChanged) => false,
                                kept => kept.map(|()| true).unwrap(),
                            }
                        });
                        assert!(kept, "{writer}/{n} never fits");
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
            assert_eq!(events_of(&state, &id), std::slice::from_ref(&event));
        }
    }

    #[test]
    fn given_a_folder_behind_a_link_when_opened_then_the_file_is_in_that_folder() {
        let (folder, elsewhere) = (Folder::new(), Folder::new());
        let link = elsewhere.at("link");
        symlink(&folder.0, &link).unwrap();
        drop(open(&link).unwrap());
        assert_eq!(folder.files(), [(FILE.to_owned(), 0o600)]);
    }

    #[test]
    fn given_a_folder_behind_a_link_then_each_file_that_is_named_is_named_by_its_real_path() {
        let (folder, elsewhere) = (filled(), Folder::new());
        let link = elsewhere.at("link");
        symlink(&folder.0, &link).unwrap();
        let (id, events) = marked();
        assert_eq!(events_of(&open(&link).unwrap().state, &id), events);

        folder
            .sqlite()
            .execute_batch("PRAGMA user_version = 6")
            .unwrap();
        let file = folder.at(FILE);
        let newer = StateError::NewerSchema { file, version: 6 };
        assert_eq!(open(&link).err(), Some(newer));

        fs::write(folder.at(FILE), "no database").unwrap();
        let opened = open(&link).unwrap();
        assert_eq!(opened.set_aside, [folder.at(ASIDE)]);
        // An error about the folder has the path that was given.
        fs::remove_file(folder.at(FILE)).unwrap();
        assert_eq!(unavailable(opened.state.events(&id)), link);
    }

    #[test]
    fn given_no_folder_when_opened_then_the_error_names_it_and_none_is_made() {
        let folder = Folder::new();
        let missing = folder.at("missing");
        let given = open(&missing).err().unwrap();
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
        assert_eq!(events_of(&folder.open(), &id), [event]);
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
        // SQLite can't roll it back before the owner may write.
        fs::set_permissions(copy.at(FILE), Permissions::from_mode(0o400)).unwrap();
        assert_eq!(events_of(&copy.open(), &id), events);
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
            assert_eq!(events_of(&state, &pull_request('a', head)).len(), 20);
        }
    }
}

/// What the stored files of older versions hold, each written by the code that had its version.
mod older_versions {
    use super::*;

    /// Whether that version can hold a group and a Tour.
    fn has_groups(version: u32) -> bool {
        version >= 3
    }

    /// Whether that version can hold Annotations.
    fn has_annotations(version: u32) -> bool {
        version >= 4
    }

    pub(super) fn events(version: u32) -> [(PullRequestId, Vec<Event>); 2] {
        let first = [
            opened(&KEYS, "x"),
            EventKind::UnderstoodSet(key("code:a")),
            EventKind::UnderstoodSet(key("tests")),
            EventKind::UnderstoodCleared(key("tests")),
            narrated("code:a", "It's \"new\";\n𝄞", "Claude"),
            opened(&["code:a", "tests"], "y"),
            EventKind::MarkerMoved(key("tests")),
        ];
        let first = (-3..).zip(first).map(|(n, kind)| at(n, kind));
        // The third is replaced by the fourth.
        let first = first.enumerate().filter(|(n, _)| *n != 2);
        let mut second = vec![at(9, opened(&["tests"], "x"))];
        if has_groups(version) {
            second.push(at(10, toured("Here.", "n")));
        }
        if has_annotations(version) {
            second.push(at(11, annotated("tests", "Why.", eight("Here."), "n")));
        }
        [
            (
                pull_request('a', 'b'),
                first.map(|(_, event)| event).collect(),
            ),
            (pull_request('a', 'c'), second),
        ]
    }

    pub(super) fn slots(version: u32) -> SlotTable {
        let (root, a) = (package(""), package("crates/a"));
        let mut slots = vec![
            entry(None, &root, 1),
            entry(None, &a, 0),
            entry(Some(&root), &a, 4),
        ];
        if has_groups(version) {
            slots.push(entry(Some(&BlockId::system()), &group("shared"), 2));
        }
        table(&slots)
    }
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

/// Has to be called before the state file is opened.
fn listen() {
    static ONCE: Once = Once::new();
    ONCE.call_once(|| {
        log::set_logger(&LINES).unwrap();
        log::set_max_level(log::LevelFilter::Trace);
    });
}

/// The lines about this folder. Each has it in quotes, so one name can't be the start of another.
fn lines_about(folder: &Path) -> Vec<String> {
    let named = format!("folder={folder:?}");
    let lines = LINES.0.lock().unwrap();
    let about = lines.iter().filter(|line| line.contains(&named));
    about.cloned().collect()
}

const ASIDE: &str = "state.damaged-1.sqlite";
const ASIDE_JOURNAL: &str = "state.damaged-1.sqlite-journal";

/// What the filled folders hold.
fn marked() -> (PullRequestId, Vec<Event>) {
    let marked = EventKind::UnderstoodSet(key("tests"));
    let events = vec![at(1, opened(&KEYS, "x")), at(2, marked)];
    (pull_request('a', 'b'), events)
}

fn filled() -> Folder {
    let folder = Folder::new();
    let mut state = folder.open();
    let (id, events) = marked();
    state.add(&id, &events).unwrap();
    let slots = [entry(None, &package("a"), 0), entry(None, &package("b"), 1)];
    state.keep_slots(&table(&slots)).unwrap();
    folder
}

/// The filled file and its journal, copied in the middle of a big write.
fn torn() -> [Vec<u8>; 2] {
    let folder = filled();
    let mut sqlite = folder.sqlite();
    let more = "INSERT INTO events (base, head, event) VALUES (hex(randomblob(20)), 'x', 'y')";
    // With room for one page, SQLite writes into the file long before the end.
    sqlite.execute_batch("PRAGMA cache_size = 1").unwrap();
    let cut_off = sqlite.transaction().unwrap();
    cut_off
        .execute("UPDATE events SET event = 'cut off'", [])
        .unwrap();
    cut_off.execute("DELETE FROM slots", []).unwrap();
    for _ in 0..200 {
        cut_off.execute(more, []).unwrap();
    }
    [FILE, JOURNAL].map(|name| fs::read(folder.at(name)).unwrap())
}

mod damaged {
    use super::*;

    /// Opens the folder, where a new file takes the place of a damaged one. These are then the
    /// ones that are set aside.
    fn starts_again(folder: &Folder, set_aside: &[&str]) -> State {
        let opened = open(&folder.0).unwrap();
        let expected: Vec<_> = set_aside.iter().map(|name| folder.at(name)).collect();
        assert_eq!(opened.set_aside, expected);
        assert_eq!(events_of(&opened.state, &marked().0), []);
        assert_eq!(opened.state.slots().unwrap(), SlotTable::default());
        opened.state
    }

    /// The file is set aside, named by every later `open`, and the new one can be used.
    fn is_set_aside_unchanged(folder: &Folder, case: &str) {
        let before = fs::read(folder.at(FILE)).unwrap();
        let (id, events) = marked();
        starts_again(folder, &[ASIDE]).add(&id, &events).unwrap();
        assert!(fs::read(folder.at(ASIDE)).unwrap() == before, "{case}");
        let again = open(&folder.0).unwrap();
        assert_eq!(again.set_aside, [folder.at(ASIDE)], "{case}");
        assert_eq!(events_of(&again.state, &id), events, "{case}");
        let names: Vec<_> = folder.files().into_iter().map(|(name, _)| name).collect();
        assert_eq!(names, [ASIDE, FILE], "{case}");
    }

    #[test]
    fn given_a_file_that_is_cut_or_no_state_file_when_opened_then_it_is_set_aside_unchanged() {
        let sound = fs::read(filled().at(FILE)).unwrap();
        let mut unversioned = sound.clone();
        unversioned[63] = 0;
        let mut negative = sound.clone();
        negative[60..64].fill(0xff);
        let elsewhere = Folder::new();
        elsewhere
            .sqlite()
            .execute_batch("CREATE TABLE x (y)")
            .unwrap();
        let other = fs::read(elsewhere.at(FILE)).unwrap();
        let cases = [
            ("empty", &[][..]),
            ("text", b"no database"),
            ("in the header", &sound[..50]),
            ("in the first page", &sound[..1000]),
            ("one page", &sound[..4096]),
            ("a byte less", &sound[..sound.len() - 1]),
            ("version 0", &unversioned),
            ("version -1", &negative),
            ("another program's", &other),
        ];
        for (case, bytes) in cases {
            let folder = Folder::new();
            fs::write(folder.at(FILE), bytes).unwrap();
            is_set_aside_unchanged(&folder, case);
        }
    }

    #[test]
    fn given_a_table_an_index_or_a_slot_that_isnt_right_when_opened_then_the_file_is_set_aside() {
        for change in [
            "DROP INDEX events_by_subject",
            "CREATE TABLE more (x)",
            "INSERT INTO slots VALUES ('', 'no id', 7)",
            "UPDATE slots SET slot = slot - 1",
        ] {
            let folder = filled();
            folder.sqlite().execute_batch(change).unwrap();
            is_set_aside_unchanged(&folder, change);
        }
    }

    /// Without this, the events of that Pull request would be gone and nobody told.
    #[test]
    fn given_a_letter_of_a_commit_that_changed_in_a_table_or_an_index_then_the_file_is_set_aside() {
        let folder = filled();
        let sound = fs::read(folder.at(FILE)).unwrap();
        let ids = format!("{}{}", "a".repeat(40), "b".repeat(40)).into_bytes();
        let found: Vec<_> = (0..sound.len())
            .filter(|&n| sound[n..].starts_with(&ids))
            .collect();
        // Two events, each in the table and one index; one has a subject and is in the other too.
        assert_eq!(found.len(), 5);
        for letter in found.into_iter().flat_map(|start| [start, start + 79]) {
            let folder = Folder::new();
            let mut bytes = sound.clone();
            bytes[letter] = b'0';
            fs::write(folder.at(FILE), bytes).unwrap();
            is_set_aside_unchanged(&folder, &letter.to_string());
        }
    }

    #[test]
    fn given_any_flipped_bit_in_the_header_when_opened_then_nothing_is_lost() {
        let sound = fs::read(filled().at(FILE)).unwrap();
        let (id, events) = marked();
        let mut seen = [0; 3];
        for bit in 0..800 {
            let folder = Folder::new();
            let mut bytes = sound.clone();
            bytes[bit / 8] ^= 1 << (bit % 8);
            fs::write(folder.at(FILE), &bytes).unwrap();
            let end = match open(&folder.0) {
                Ok(opened) if opened.set_aside.is_empty() => {
                    assert_eq!(events_of(&opened.state, &id), events, "bit {bit}");
                    0
                }
                Ok(opened) => {
                    assert_eq!(opened.set_aside, [folder.at(ASIDE)], "bit {bit}");
                    assert!(fs::read(folder.at(ASIDE)).unwrap() == bytes, "bit {bit}");
                    1
                }
                Err(StateError::NewerSchema { file, .. }) => {
                    assert_eq!(file, folder.at(FILE), "bit {bit}");
                    assert!(fs::read(file).unwrap() == bytes, "bit {bit}");
                    2
                }
                Err(error) => panic!("bit {bit}: {error}"),
            };
            seen[end] += 1;
        }
        assert!(seen.iter().all(|&count| count > 0), "{seen:?}");
    }

    #[test]
    fn any_bytes_in_place_of_the_file_are_set_aside() {
        let bytes = prop::collection::vec(any::<u8>(), 0..2000);
        proptest!(ProptestConfig::with_cases(64), |(bytes in bytes, header in any::<bool>())| {
            let start = if header { &b"SQLite format 3\0"[..] } else { b"" };
            let folder = Folder::new();
            fs::write(folder.at(FILE), [start, &bytes].concat()).unwrap();
            starts_again(&folder, &[ASIDE]);
            prop_assert!(fs::read(folder.at(ASIDE)).unwrap() == [start, &bytes].concat());
        });
    }

    #[test]
    fn given_an_empty_file_beside_a_journal_when_opened_then_both_are_set_aside_unchanged() {
        let folder = Folder::new();
        let [_, journal] = torn();
        fs::write(folder.at(FILE), "").unwrap();
        fs::write(folder.at(JOURNAL), &journal).unwrap();
        starts_again(&folder, &[ASIDE]);
        assert_eq!(fs::read(folder.at(ASIDE)).unwrap(), b"");
        assert!(fs::read(folder.at(ASIDE_JOURNAL)).unwrap() == journal);
        assert!(!folder.at(JOURNAL).exists());
    }

    #[test]
    fn given_names_that_are_taken_when_set_aside_then_none_is_replaced_and_all_are_named() {
        let folder = Folder::new();
        fs::write(folder.at(ASIDE), "first").unwrap();
        fs::write(folder.at("state.damaged-2.sqlite-journal"), "alone").unwrap();
        symlink("nowhere", folder.at("state.damaged-3.sqlite")).unwrap();
        fs::write(folder.at("state.damaged-10.sqlite"), "tenth").unwrap();
        for other in ["state.damaged-07.sqlite", "state.damaged-x.sqlite", "x"] {
            fs::write(folder.at(other), "").unwrap();
        }
        fs::write(folder.at(FILE), "no database").unwrap();
        let (fourth, tenth) = ("state.damaged-4.sqlite", "state.damaged-10.sqlite");
        starts_again(&folder, &[ASIDE, fourth, tenth]);
        fs::write(folder.at(FILE), "again").unwrap();
        starts_again(&folder, &[ASIDE, fourth, "state.damaged-5.sqlite", tenth]);
        for (name, text) in [
            (ASIDE, "first"),
            ("state.damaged-2.sqlite-journal", "alone"),
            (fourth, "no database"),
            ("state.damaged-5.sqlite", "again"),
            (tenth, "tenth"),
        ] {
            assert_eq!(fs::read_to_string(folder.at(name)).unwrap(), text);
        }
    }

    /// The folder as each step leaves it, if the app stops there.
    #[test]
    fn given_a_stop_at_any_step_of_setting_aside_when_opened_again_then_the_pair_is_whole() {
        let [torn, journal] = torn();
        let links = [(ASIDE_JOURNAL, &journal), (ASIDE, &vec![])];
        for step in 1..=3 {
            let folder = Folder::new();
            for (name, bytes) in &links[..step.min(2)] {
                fs::write(folder.at(name), bytes).unwrap();
            }
            fs::write(folder.at(JOURNAL), &journal).unwrap();
            if step < 3 {
                fs::write(folder.at(FILE), "").unwrap();
            }
            let second = "state.damaged-2.sqlite";
            let after: [&[&str]; 3] = [&[second], &[ASIDE, second], &[ASIDE]];
            let expected = after[step - 1];
            starts_again(&folder, expected);
            let whole = folder.at(&format!("{}-journal", expected[expected.len() - 1]));
            assert!(fs::read(whole).unwrap() == journal, "step {step}");
            assert!(!folder.at(JOURNAL).exists());
        }
        // The last step again, with half a write in the file. The journal that is left over
        // isn't played into the new file, and the pair still holds what was there before.
        let folder = Folder::new();
        for (name, bytes) in [
            (ASIDE, &torn),
            (ASIDE_JOURNAL, &journal),
            (JOURNAL, &journal),
        ] {
            fs::write(folder.at(name), bytes).unwrap();
        }
        starts_again(&folder, &[ASIDE]);
        let copy = Folder::new();
        fs::rename(folder.at(ASIDE), copy.at(FILE)).unwrap();
        fs::rename(folder.at(ASIDE_JOURNAL), copy.at(JOURNAL)).unwrap();
        let (id, events) = marked();
        assert_eq!(events_of(&copy.open(), &id), events);
    }

    #[test]
    fn given_another_that_still_has_it_open_when_set_aside_then_that_one_changes_nothing_more() {
        let folder = filled();
        let mut old = folder.open();
        folder
            .sqlite()
            .execute_batch("CREATE TABLE more (x)")
            .unwrap();
        let before = fs::read(folder.at(FILE)).unwrap();
        let new = starts_again(&folder, &[ASIDE]);
        let (id, events) = marked();
        assert_eq!(unavailable(old.add(&id, &events)), folder.0);
        assert!(fs::read(folder.at(ASIDE)).unwrap() == before);
        assert_eq!(events_of(&new, &id), []);
    }

    type Call = fn(&mut State) -> Result<(), StateError>;

    fn one() -> FunctionExplanation {
        explanations::explained("a.rs", "f", "It.")
    }

    const CALLS: [(&str, Call); 7] = [
        ("events", |state| state.events(&marked().0).map(drop)),
        ("slots", |state| state.slots().map(drop)),
        ("add", |state| state.add(&marked().0, &marked().1)),
        ("keep_slots", |state| {
            state.keep_slots(&SlotTable::default())
        }),
        ("explanation", |state| {
            state.explanation(&marked().0, one().function()).map(drop)
        }),
        ("count_explanations", |state| {
            state.count_explanations(&marked().0).map(drop)
        }),
        ("keep_explanation", |state| {
            match state.keep_explanation(&marked().0, &one()) {
                Err(ExplanationNotKept::State(error)) => Err(error),
                Err(ExplanationNotKept::TooMany) => panic!("there is room"),
                Ok(()) => Ok(()),
            }
        }),
    ];

    /// SQLite looks for a journal by its name, and that is now the new file's.
    #[test]
    fn given_a_cut_off_write_in_the_new_file_then_one_that_has_the_old_file_open_touches_neither() {
        let folder = filled();
        let mut old = folder.open();
        folder
            .sqlite()
            .execute_batch("CREATE TABLE more (x)")
            .unwrap();
        let before = fs::read(folder.at(FILE)).unwrap();
        drop(starts_again(&folder, &[ASIDE]));
        let [torn, journal] = torn();
        fs::write(folder.at(FILE), &torn).unwrap();
        fs::write(folder.at(JOURNAL), &journal).unwrap();

        for (name, call) in CALLS {
            assert_eq!(unavailable(call(&mut old)), folder.0, "{name}");
            assert!(fs::read(folder.at(ASIDE)).unwrap() == before, "{name}");
            assert!(fs::read(folder.at(FILE)).unwrap() == torn, "{name}");
            assert!(fs::read(folder.at(JOURNAL)).unwrap() == journal, "{name}");
        }
        let new = open(&folder.0).unwrap();
        let (id, events) = marked();
        assert_eq!(events_of(&new.state, &id), events);
    }

    #[test]
    fn given_another_that_sets_the_file_aside_then_a_call_waits_and_finds_it_gone() {
        for (name, call) in CALLS {
            let folder = filled();
            let mut state = folder.open();
            let other = fs::File::open(&folder.0).unwrap();
            other.lock().unwrap();
            thread::scope(|scope| {
                let call = scope.spawn(move || call(&mut state));
                thread::sleep(Duration::from_millis(100));
                assert!(!call.is_finished(), "{name}");
                fs::rename(folder.at(FILE), folder.at(ASIDE)).unwrap();
                drop(other);
                assert_eq!(unavailable(call.join().unwrap()), folder.0, "{name}");
            });
        }
    }

    #[test]
    fn given_a_call_that_waits_for_the_file_then_nobody_can_set_it_aside_until_it_is_done() {
        for (name, call) in CALLS {
            let folder = filled();
            let mut state = folder.open();
            let sqlite = folder.sqlite();
            sqlite.execute_batch("BEGIN EXCLUSIVE").unwrap();
            let other = fs::File::open(&folder.0).unwrap();
            thread::scope(|scope| {
                let call = scope.spawn(move || call(&mut state));
                thread::sleep(Duration::from_millis(100));
                assert!(other.try_lock().is_err(), "{name}");
                sqlite.execute_batch("COMMIT").unwrap();
                assert_eq!(call.join().unwrap(), Ok(()), "{name}");
            });
            other.try_lock().unwrap();
        }
    }

    #[test]
    fn given_events_that_open_the_same_folder_when_they_are_added_then_nobody_waits_for_itself() {
        let folder = Folder::new();
        let (id, events) = marked();
        let opens = events.iter().inspect(|_| drop(folder.open()));
        folder.open().add(&id, opens).unwrap();
        assert_eq!(events_of(&folder.open(), &id), events);
    }

    #[test]
    fn given_many_that_open_a_damaged_file_at_once_then_it_is_set_aside_once_and_all_can_add() {
        let folder = Folder::new();
        fs::write(folder.at(FILE), "no database").unwrap();
        let start = Barrier::new(4);
        thread::scope(|scope| {
            for head in ['b', 'c', 'd', 'e'] {
                let (folder, start) = (&folder, &start);
                scope.spawn(move || {
                    start.wait();
                    let mut given = open(&folder.0).unwrap();
                    assert_eq!(given.set_aside, [folder.at(ASIDE)]);
                    let event = at(1, opened(&KEYS, "x"));
                    given.state.add(&pull_request('a', head), [&event]).unwrap();
                });
            }
        });
        let opened = open(&folder.0).unwrap();
        assert_eq!(opened.set_aside, [folder.at(ASIDE)]);
        for head in ['b', 'c', 'd', 'e'] {
            assert_eq!(events_of(&opened.state, &pull_request('a', head)).len(), 1);
        }
    }

    #[test]
    fn given_a_file_that_is_in_use_when_opened_then_it_stays_and_can_be_used_later() {
        let folder = filled();
        let sqlite = folder.sqlite();
        sqlite.execute_batch("BEGIN IMMEDIATE").unwrap();
        assert_eq!(unavailable(open(&folder.0)), folder.0);
        drop(sqlite);
        let (id, events) = marked();
        assert_eq!(events_of(&folder.open(), &id), events);
    }

    #[test]
    fn given_a_file_that_is_set_aside_then_one_line_is_logged_with_nothing_of_what_was_in_it() {
        listen();
        let folder = Folder::new();
        fs::write(folder.at(FILE), "secret").unwrap();
        for _ in 0..2 {
            drop(open(&folder.0).unwrap());
        }
        let lines = lines_about(&folder.0);
        assert_eq!(lines.len(), 1, "{lines:?}");
        assert!(
            lines[0].starts_with("WARN the state file is damaged"),
            "{lines:?}"
        );
        assert!(lines[0].contains(ASIDE), "{lines:?}");
        assert!(!lines[0].contains("secret"), "{lines:?}");
    }
}

mod another_version {
    use super::*;

    fn is_newer(folder: &Folder, version: i64) {
        let file = folder.at(FILE);
        let given = open(&folder.0).err().unwrap();
        let text = given.to_string();
        assert!(text.contains(file.to_str().unwrap()), "{text}");
        assert!(text.contains(&version.to_string()), "{text}");
        assert_eq!(given, StateError::NewerSchema { file, version });
    }

    #[test]
    fn given_a_newer_file_when_opened_then_it_is_refused_and_unchanged() {
        let folder = filled();
        // Another program's file is one too, and so is one that only a later SQLite can write.
        let changes = "CREATE TABLE more (x); PRAGMA user_version = 6";
        folder.sqlite().execute_batch(changes).unwrap();
        let mut unwritable = fs::read(folder.at(FILE)).unwrap();
        unwritable[18] = 3;
        for bytes in [fs::read(folder.at(FILE)).unwrap(), unwritable] {
            fs::write(folder.at(FILE), &bytes).unwrap();
            fs::set_permissions(folder.at(FILE), Permissions::from_mode(0o644)).unwrap();
            is_newer(&folder, 6);
            assert!(fs::read(folder.at(FILE)).unwrap() == bytes);
            assert_eq!(folder.files(), [(FILE.to_owned(), 0o644)]);
        }
    }

    #[test]
    fn given_a_newer_file_with_a_write_that_was_cut_off_then_it_stays_with_what_was_there() {
        let folder = Folder::new();
        let newer = filled();
        newer
            .sqlite()
            .execute_batch("PRAGMA user_version = 9")
            .unwrap();
        let before = fs::read(newer.at(FILE)).unwrap();
        let sqlite = newer.sqlite();
        let cut_off = "PRAGMA cache_size = 1; BEGIN; DELETE FROM slots;
            UPDATE events SET event = hex(zeroblob(9000))";
        sqlite.execute_batch(cut_off).unwrap();
        for name in [FILE, JOURNAL] {
            fs::copy(newer.at(name), folder.at(name)).unwrap();
        }
        assert!(fs::read(folder.at(FILE)).unwrap() != before);
        fs::set_permissions(folder.at(FILE), Permissions::from_mode(0o400)).unwrap();
        is_newer(&folder, 9);
        assert!(fs::read(folder.at(FILE)).unwrap() == before);
    }

    #[test]
    fn given_a_newer_file_that_is_cut_short_when_opened_then_it_is_set_aside() {
        let folder = filled();
        folder
            .sqlite()
            .execute_batch("PRAGMA user_version = 9")
            .unwrap();
        let bytes = &fs::read(folder.at(FILE)).unwrap()[..5000];
        fs::write(folder.at(FILE), bytes).unwrap();
        assert_eq!(open(&folder.0).unwrap().set_aside, [folder.at(ASIDE)]);
        assert_eq!(fs::read(folder.at(ASIDE)).unwrap(), bytes);
    }

    struct Older {
        version: u32,
        /// Written by the code of that version.
        bytes: &'static [u8],
        /// The first thing that its migration does.
        first_step: &'static str,
        /// Gives it the tables of another version.
        other_tables: &'static str,
    }

    const ADD_REPOSITORY: &str = "CREATE TABLE repository (path TEXT NOT NULL) STRICT";
    const RENAME: &str = "UPDATE repository SET path = '/repo'";

    /// What every migration ends with, before the number, to the letter.
    const EXPLANATIONS: &str = "CREATE TABLE explanations (
    base TEXT NOT NULL,
    head TEXT NOT NULL,
    path TEXT NOT NULL,
    name TEXT NOT NULL,
    explanation TEXT NOT NULL,
    PRIMARY KEY (base, head, path, name)
) STRICT";

    /// All but the first were opened for `/before`.
    const OLDER: [Older; 4] = [
        Older {
            version: 1,
            bytes: include_bytes!("data/state-1.sqlite"),
            first_step: ADD_REPOSITORY,
            other_tables: ADD_REPOSITORY,
        },
        Older {
            version: 2,
            bytes: include_bytes!("data/state-2.sqlite"),
            first_step: RENAME,
            other_tables: "DROP TABLE repository",
        },
        Older {
            version: 3,
            bytes: include_bytes!("data/state-3.sqlite"),
            first_step: RENAME,
            other_tables: "DROP TABLE repository",
        },
        Older {
            version: 4,
            bytes: include_bytes!("data/state-4.sqlite"),
            first_step: RENAME,
            other_tables: "DROP TABLE repository",
        },
    ];

    fn with_file(bytes: &[u8]) -> Folder {
        let folder = Folder::new();
        fs::write(folder.at(FILE), bytes).unwrap();
        folder
    }

    fn holds_all_of(older: &Older, state: &State) {
        for (id, events) in older_versions::events(older.version) {
            assert_eq!(events_of(state, &id), events);
            assert_eq!(state.count_explanations(&id), Ok(0));
        }
        assert_eq!(state.slots().unwrap(), older_versions::slots(older.version));
    }

    fn version_and_paths(folder: &Folder) -> (u32, Vec<String>) {
        let sqlite = folder.sqlite();
        let mut select = sqlite.prepare("SELECT path FROM repository").unwrap();
        let paths = select.query_map([], |row| row.get(0)).unwrap();
        (version(folder), paths.map(Result::unwrap).collect())
    }

    fn version(folder: &Folder) -> u32 {
        let version = "PRAGMA user_version";
        folder
            .sqlite()
            .query_row(version, [], |row| row.get(0))
            .unwrap()
    }

    #[test]
    fn a_file_of_an_older_version_is_migrated_and_keeps_every_event_and_slot() {
        for older in OLDER {
            let folder = with_file(older.bytes);
            assert_eq!(version(&folder), older.version);
            // The second time it is there already.
            for _ in 0..2 {
                holds_all_of(&older, &folder.open());
                assert_eq!(version_and_paths(&folder), (5, vec!["/repo".to_owned()]));
                assert_eq!(folder.files(), [(FILE.to_owned(), 0o600)]);
            }
            let (id, mut events) = older_versions::events(older.version)[0].clone();
            let mut state = folder.open();
            let new = [
                at(9, toured("Here.", "n")),
                at(
                    9,
                    annotated("code:a", "It's new.", eight("Here."), "Claude"),
                ),
            ];
            state.add(&id, &new).unwrap();
            // The Narration takes the place of the one that was there.
            events.retain(|event| event.subject() != new[1].subject());
            events.extend(new);
            let slots = older_versions::slots(older.version)
                .with(Some(BlockId::system()), [group("named:cadence")]);
            state.keep_slots(&slots).unwrap();
            let one = explanations::explained("src/a.rs", "a::b", "It.");
            state.keep_explanation(&id, &one).unwrap();
            let state = folder.open();
            assert_eq!(events_of(&state, &id), events);
            assert_eq!(state.slots().unwrap(), slots);
            explanations::has(&state, &id, &one);
        }
    }

    /// A stop between two would leave a file that has the tables of one version and the number of
    /// another. SQLite counts in the header how often it has changed the file, once for each
    /// transaction.
    #[test]
    fn a_file_of_an_older_version_is_migrated_in_one_transaction() {
        let changes = |folder: &Folder| {
            let bytes = fs::read(folder.at(FILE)).unwrap();
            u32::from_be_bytes(bytes[24..28].try_into().unwrap())
        };
        for older in OLDER {
            let folder = with_file(older.bytes);
            let before = changes(&folder);
            drop(folder.open());
            assert_eq!(version(&folder), 5);
            assert_eq!(changes(&folder), before + 1, "{}", older.version);
        }
    }

    /// Opening compares the text of each table to the letter. Another one in a later Orrery would
    /// set every file of this version aside, so a change to it is a new version.
    #[test]
    fn the_table_of_explanations_never_changes_its_text() {
        let migrated = OLDER.map(|older| with_file(older.bytes));
        for folder in [Folder::new()].into_iter().chain(migrated) {
            drop(folder.open());
            let text = "SELECT sql FROM sqlite_schema WHERE name = 'explanations'";
            let text: String = folder
                .sqlite()
                .query_row(text, [], |row| row.get(0))
                .unwrap();
            assert_eq!(text, EXPLANATIONS);
        }
    }

    #[test]
    fn given_a_migration_that_was_cut_off_when_opened_then_it_is_done_again_and_nothing_is_lost() {
        for older in OLDER {
            let (folder, copy) = (with_file(older.bytes), Folder::new());
            let sqlite = folder.sqlite();
            let migrate = format!(
                "PRAGMA cache_size = 1; BEGIN; {}; {EXPLANATIONS}; PRAGMA user_version = 5;
                UPDATE events SET event = hex(zeroblob(9000))",
                older.first_step
            );
            sqlite.execute_batch(&migrate).unwrap();
            for name in [FILE, JOURNAL] {
                fs::copy(folder.at(name), copy.at(name)).unwrap();
            }
            assert!(fs::read(copy.at(FILE)).unwrap() != older.bytes);
            holds_all_of(&older, &copy.open());
            assert_eq!(version_and_paths(&copy), (5, vec!["/repo".to_owned()]));
        }
    }

    #[test]
    fn given_a_damaged_file_of_an_older_version_when_opened_then_it_is_set_aside_as_it_was() {
        let more = "CREATE TABLE more (x)";
        let unreadable = "INSERT INTO slots VALUES ('', 'no id', 7)";
        for older in OLDER {
            for change in [more, unreadable, older.other_tables, EXPLANATIONS] {
                let folder = with_file(older.bytes);
                folder.sqlite().execute_batch(change).unwrap();
                let before = fs::read(folder.at(FILE)).unwrap();
                assert_eq!(open(&folder.0).unwrap().set_aside, [folder.at(ASIDE)]);
                assert!(
                    fs::read(folder.at(ASIDE)).unwrap() == before,
                    "{} {change}",
                    older.version
                );
            }
        }
    }

    /// Every version of Orrery refuses a file whose number is above its own, and
    /// asks for that before anything else.
    #[test]
    fn a_file_with_annotations_is_newer_to_an_orrery_of_the_version_before() {
        let folder = Folder::new();
        let mut state = folder.open();
        let narration = at(1, annotated("tests", "Why.", eight("Here."), "n"));
        state.add(&marked().0, [&narration]).unwrap();
        assert!(version(&folder) > 3);
    }

    /// The same for one with an explanation of a Function and version 4.
    #[test]
    fn a_file_with_an_explanation_is_newer_to_an_orrery_of_the_version_before() {
        let folder = Folder::new();
        let one = explanations::explained("a.rs", "f", "It.");
        folder.open().keep_explanation(&marked().0, &one).unwrap();
        let version_before = OLDER.map(|older| older.version)[OLDER.len() - 1];
        assert_eq!(version_before, 4);
        assert!(version(&folder) > version_before);
    }

    #[test]
    fn the_file_names_the_repository_it_was_last_opened_for() {
        let folder = filled();
        assert_eq!(version_and_paths(&folder), (5, vec!["/repo".to_owned()]));
        let before = fs::read(folder.at(FILE)).unwrap();
        drop(folder.open());
        assert!(fs::read(folder.at(FILE)).unwrap() == before);
        let odd = Path::new(OsStr::from_bytes(b"/a'\xff"));
        drop(State::open(&folder.0, odd).unwrap());
        assert_eq!(
            version_and_paths(&folder),
            (5, vec!["/a'\u{fffd}".to_owned()])
        );
    }
}

mod unreadable_events {
    use super::*;

    /// What is left after this change to the file.
    fn after(change: &str) -> StoredEvents {
        let folder = Folder::new();
        let mut state = folder.open();
        let id = marked().0;
        state.add(&id, &all()).unwrap();
        assert_eq!(folder.sqlite().execute(change, []).unwrap(), 1, "{change}");
        // It is there after a restart too, and in no other Pull request.
        let stored = folder.open().events(&id).unwrap();
        assert_eq!(state.events(&id).unwrap(), stored);
        assert_eq!(events_of(&state, &pull_request('a', 'c')), []);
        stored
    }

    fn all() -> Vec<Event> {
        vec![
            at(1, opened(&KEYS, "x")),
            at(2, EventKind::UnderstoodSet(key("tests"))),
            at(3, EventKind::MarkerMoved(key("tests"))),
            at(4, opened(&KEYS, "y")),
        ]
    }

    #[test]
    fn given_an_event_that_cant_be_read_then_it_is_counted_and_the_others_come_back() {
        let spoil = "UPDATE events SET event = 'x' WHERE id =";
        let cases = [
            (format!("{spoil} 1"), 0, (1, 0)),
            (format!("{spoil} 2"), 1, (0, 1)),
            (format!("{spoil} 3"), 2, (0, 1)),
            (format!("{spoil} 4"), 3, (1, 0)),
            // No text at all, which SQLite doesn't look at.
            (
                "UPDATE events SET event = CAST(x'ff' AS TEXT) WHERE id = 2".to_owned(),
                1,
                (0, 1),
            ),
            // The row and its event disagree on the subject.
            (
                "UPDATE events SET subject = 'understood:code:a' WHERE id = 2".to_owned(),
                1,
                (0, 1),
            ),
            (
                "UPDATE events SET subject = CAST(x'ff' AS TEXT) WHERE id = 2".to_owned(),
                1,
                (0, 1),
            ),
            (
                "UPDATE events SET subject = NULL WHERE id = 2".to_owned(),
                1,
                (1, 0),
            ),
            (
                "UPDATE events SET subject = 'understood:code:a' WHERE id = 1".to_owned(),
                0,
                (0, 1),
            ),
        ];
        for (change, missing, counts) in cases {
            let stored = after(&change);
            let mut events = all();
            events.remove(missing);
            assert_eq!(stored.events, events, "{change}");
            let given = (stored.unreadable_opened, stored.unreadable_others);
            assert_eq!(given, counts, "{change}");
        }
    }

    #[test]
    fn given_no_event_that_can_be_read_then_each_is_counted() {
        let folder = Folder::new();
        let mut state = folder.open();
        let id = marked().0;
        state.add(&id, &all()).unwrap();
        folder
            .sqlite()
            .execute("UPDATE events SET event = 'x'", [])
            .unwrap();
        let expected = StoredEvents {
            events: vec![],
            unreadable_opened: 2,
            unreadable_others: 2,
        };
        assert_eq!(state.events(&id), Ok(expected));
    }

    #[test]
    fn given_a_mark_that_cant_be_read_when_it_is_made_again_then_all_can_be_read() {
        let folder = filled();
        let mut state = folder.open();
        let (id, events) = marked();
        let spoil = "UPDATE events SET event = 'x' WHERE id = 2";
        folder.sqlite().execute(spoil, []).unwrap();
        assert_eq!(state.events(&id).unwrap().unreadable_others, 1);
        state.add(&id, &events[1..]).unwrap();
        assert_eq!(events_of(&state, &id), events);
    }

    #[test]
    fn given_narration_that_cant_be_read_then_no_log_line_holds_a_word_of_it() {
        listen();
        let folder = Folder::new();
        let mut state = folder.open();
        let id = pull_request('a', 'b');
        let events = [
            at(1, narrated("tests", "secret", "n")),
            at(2, opened(&KEYS, "x")),
        ];
        state.add(&id, &events).unwrap();
        assert_eq!(events_of(&state, &id), events);
        let spoil = "UPDATE events SET event = replace(event, '{\"key\"', '\"secret\", {\"key\"')
            WHERE id = 1";
        assert_eq!(folder.sqlite().execute(spoil, []).unwrap(), 1);
        let stored = state.events(&id).unwrap();
        assert_eq!((stored.unreadable_opened, stored.unreadable_others), (0, 1));
        assert_eq!(stored.events, events[1..]);
        let line = format!(
            "WARN events can't be read folder={:?} opened=0 others=1",
            folder.0
        );
        assert_eq!(lines_about(&folder.0), [line]);
    }

    #[test]
    fn given_an_annotation_that_breaks_a_rule_then_its_narration_is_counted_and_nothing_logged() {
        listen();
        for (from, to) in [
            // What serde says of this one has the text in it.
            ("\"first\":7", "\"first\":\"secret\""),
            ("\"first\":7", "\"first\":0"),
            ("\"first\":7", "\"first\":8"),
            ("\"part\":null,", ""),
            ("secret.rs", "../secret.rs"),
            ("\"secret words\"", "\"\""),
            ("\"head\"", "\"secret\""),
        ] {
            let folder = Folder::new();
            let mut state = folder.open();
            let id = pull_request('a', 'b');
            let one = about((Side::Head, "secret.rs"), (7, 7), None, "secret words");
            let events = [
                at(1, annotated("tests", "secret", vec![one], "secret")),
                at(2, EventKind::UnderstoodSet(key("tests"))),
            ];
            state.add(&id, &events).unwrap();
            let spoil = "UPDATE events SET event = replace(event, ?1, ?2)
                WHERE instr(event, ?1) > 0";
            assert_eq!(folder.sqlite().execute(spoil, [from, to]).unwrap(), 1);
            let stored = state.events(&id).unwrap();
            assert_eq!((stored.unreadable_opened, stored.unreadable_others), (0, 1));
            assert_eq!(stored.events, events[1..], "{from}");
            let line = format!(
                "WARN events can't be read folder={:?} opened=0 others=1",
                folder.0
            );
            assert_eq!(lines_about(&folder.0), [line]);
        }
    }

    #[test]
    fn given_a_tour_that_breaks_a_rule_then_it_is_counted_and_no_log_line_holds_a_word_of_it() {
        listen();
        for (from, to) in [
            ("\"generated\":true", "\"generated\":false"),
            ("system:", "secret:"),
            ("\"by\":\"secret\",", ""),
        ] {
            let folder = Folder::new();
            let mut state = folder.open();
            let id = pull_request('a', 'b');
            let events = [
                at(1, toured("secret", "secret")),
                at(2, EventKind::UnderstoodSet(key("tests"))),
            ];
            state.add(&id, &events).unwrap();
            let spoil = "UPDATE events SET event = replace(event, ?1, ?2)
                WHERE instr(event, ?1) > 0";
            assert_eq!(folder.sqlite().execute(spoil, [from, to]).unwrap(), 1);
            let stored = state.events(&id).unwrap();
            assert_eq!((stored.unreadable_opened, stored.unreadable_others), (0, 1));
            assert_eq!(stored.events, events[1..], "{from}");
            let line = format!(
                "WARN events can't be read folder={:?} opened=0 others=1",
                folder.0
            );
            assert_eq!(lines_about(&folder.0), [line]);
        }
    }
}
