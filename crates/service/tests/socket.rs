//! What a program can do through the socket for the Narrator, and what it can't.
#![cfg(test)]
#![cfg(feature = "fixtures")]

#[path = "socket/annotations.rs"]
mod annotations;
#[path = "socket/explain.rs"]
mod explain;
#[path = "socket/function_steps.rs"]
mod function_steps;
#[path = "socket/open_map.rs"]
mod open_map;

use std::fs::{self, Permissions};
use std::io::{BufRead, BufReader, ErrorKind, Read, Write};
use std::net::Shutdown;
use std::os::unix::ffi::OsStrExt;
use std::os::unix::fs::{MetadataExt, PermissionsExt, symlink};
use std::os::unix::net::{UnixListener, UnixStream};
use std::path::{Path, PathBuf};
use std::sync::atomic::{AtomicU64, AtomicUsize, Ordering};
use std::sync::{Arc, Barrier, Mutex, Once};
use std::thread::{self, ThreadId};
use std::time::{Duration, Instant};

use core_rules::walk::Event;
use git::fixtures::{Fixture, FixtureFile, ObjectKind};
use serde_json::{Value, json};
use service::api::queries::Side;
use service::api::{
    Command, CommitId, PullRequestId, PullRequestState, QualifiedName, RepoPath, Service,
    StepNumber,
};
use service::fixtures::PullRequestFixture;
use service::folder::{DataFolder, FolderError};
use service::socket::{
    CONNECTIONS, LINE_LIMIT, Message, NamedFunction, NewAnnotation, NewInputLine, Reason, Refusal,
    Reply, Serving, Socket, SocketError, path_in, reply_to,
};
use store::state::{KeptExplanations, State};

/// A folder of the test's own, removed with it. Its path has no link in it.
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
                    return Self(path.canonicalize().unwrap());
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

/// What the state file has of the Pull request.
#[derive(PartialEq)]
struct Stored {
    events: Vec<Event>,
    explanations: KeptExplanations,
}

/// A Repository with a Pull request, and a service with a data folder of its own.
struct World {
    repository: Fixture,
    id: PullRequestId,
    folder: Folder,
    service: Service,
    /// How often the listener was told.
    told: Arc<AtomicUsize>,
}

impl World {
    /// The Pull request of the fixture, with nothing open.
    fn closed() -> Self {
        let fixture = PullRequestFixture::new().unwrap();
        let (base, head) = (fixture.base, fixture.head);
        Self::of(fixture.repository, PullRequestId { base, head })
    }

    fn of(repository: Fixture, id: PullRequestId) -> Self {
        let (folder, told) = (Folder::new(), Arc::<AtomicUsize>::default());
        let count = told.clone();
        let data = DataFolder::at(&folder.0).unwrap();
        let service = Service::new(data, move || {
            count.fetch_add(1, Ordering::SeqCst);
        });
        Self {
            repository,
            id,
            folder,
            service,
            told,
        }
    }

    /// The Pull request of the fixture, opened.
    fn new() -> Self {
        Self::closed().opened()
    }

    /// One that turns the one list of Files into the other, opened.
    fn change(base: &[FixtureFile], head: &[FixtureFile]) -> Self {
        let mut repository = Fixture::new().unwrap();
        let base = repository.commit(&[], "base", base).unwrap();
        let head = repository.commit(&[&base], "head", head).unwrap();
        Self::of(repository, PullRequestId { base, head }).opened()
    }

    fn opened(self) -> Self {
        let checkout = self.repository.folder();
        self.service.open_repository(checkout).unwrap();
        self.service.open_pull_request(&self.id.head).unwrap();
        self
    }

    /// The answer to a message, and how it is written.
    fn ask(&self, message: &Value) -> Value {
        self.line(message.to_string().as_bytes())
    }

    fn line(&self, line: &[u8]) -> Value {
        let reply = reply_to(&self.service, line);
        let written = serde_json::to_string(&reply).unwrap();
        assert!(!written.contains('\n'), "{written}");
        // The client reads it with the same types.
        assert_eq!(serde_json::from_str::<Reply>(&written).unwrap(), reply);
        serde_json::from_str(&written).unwrap()
    }

    /// Why this line is refused, after which everything has to be as it was before.
    fn refused(&self, line: &[u8]) -> Refusal {
        let before = self.all();
        let Reply::Refused(refusal) = reply_to(&self.service, line) else {
            unreachable!("{}", String::from_utf8_lossy(line));
        };
        assert!(self.all() == before, "{}", String::from_utf8_lossy(line));
        if refusal.reason == Reason::NotAMessage {
            assert_eq!(refusal, Refusal::new(Reason::NotAMessage, NOT_A_MESSAGE));
        }
        refusal
    }

    /// All that a message could change: what is open and marked, what is stored, how often the
    /// listener was told, and the Repository.
    fn all(&self) -> (Option<PullRequestState>, Stored, usize, impl PartialEq) {
        let data = DataFolder::at(&self.folder.0).unwrap();
        let checkout = self.repository.folder();
        let files = data.of_repository(checkout).unwrap();
        let state = State::open(&files, checkout).unwrap().state;
        (
            self.service.pull_request(),
            Stored {
                events: state.events(&self.id).unwrap().events,
                explanations: state.explanations(&self.id).unwrap(),
            },
            self.told.load(Ordering::SeqCst),
            self.repository.contents().unwrap(),
        )
    }

    fn id(&self) -> Value {
        id(&self.id)
    }

    /// One of each message, all of them accepted if the Pull request of the fixture is open.
    fn each_message(&self) -> [Value; 8] {
        [
            json!({"message": "pull_request"}),
            json!({"message": "steps"}),
            json!({"message": "step", "step": 1}),
            json!({"message": "function_source", "side": "head", "path": LOANS, "name": "fee"}),
            json!({"message": "set_narration", "pull_request": self.id(), "step": 1,
                "text": "Weeks count from their start.", "by": "Claude", "annotations": []}),
            json!({"message": "move_marker", "pull_request": self.id(), "step": 2}),
            json!({"message": "function_steps", "function": {"path": LOANS, "name": "fee"}}),
            json!({"message": "explain_function", "pull_request": self.id(),
                "function": {"path": LOANS, "name": "fee"}, "steps": [], "by": "Claude",
                "inputs": [{"number": 1, "name": "days_late", "holds": "how late it is"}],
                "route": []}),
        ]
    }
}

/// The words for every line that is no message, so that they never have any of it.
const NOT_A_MESSAGE: &str = "this is none of the messages that Orrery takes, or something in it is \
    missing, unknown or of another form";

/// The File of code that the fixture changes.
const LOANS: &str = "crates/lending/src/loans.rs";

fn id(id: &PullRequestId) -> Value {
    json!({"base": id.base.as_str(), "head": id.head.as_str()})
}

/// The message with this field put in, or put in place of the one of that name.
fn with(message: &Value, field: &str, value: Value) -> Value {
    let mut message = message.clone();
    message[field] = value;
    message
}

fn without(message: &Value, field: &str) -> Value {
    let mut message = message.clone();
    message.as_object_mut().unwrap().remove(field).unwrap();
    message
}

fn bytes(message: &Value) -> Vec<u8> {
    message.to_string().into_bytes()
}

fn step(number: u32) -> StepNumber {
    StepNumber::new(number).unwrap()
}

/// A Step as nobody has marked or explained it.
fn untouched(number: u32, title: &str, package: &Value, marker: bool) -> Value {
    json!({"number": number, "title": title, "package": package, "marker": marker,
        "understood": false, "narration": null, "annotations": 0})
}

fn lending() -> Value {
    json!({"root": "crates/lending", "name": "lending", "kind": "Crate"})
}

mod security {
    use super::*;

    #[test]
    fn given_a_message_outside_the_list_then_it_is_refused_and_nothing_changes() {
        let world = World::new();
        let checkout = world.repository.folder().to_str().unwrap();
        for name in [
            "set_understood",
            "clear_understood",
            "SetUnderstood",
            "open_repository",
            "open_pull_request",
            "call_off",
            "scene",
            "history",
            "find_commit",
            "last_run",
            "diff",
            "",
            "Step",
            "step ",
        ] {
            let message = json!({"message": name, "pull_request": world.id(), "step": 1});
            let refusal = world.refused(&bytes(&message));
            assert_eq!(refusal.reason, Reason::NotAMessage, "{name}");
            // Alone, with a field of its own and in serde's other form of an enum.
            for message in [
                json!({"message": name}),
                json!({"message": name, "checkout": checkout}),
                json!({name: {"pull_request": world.id(), "step": 1}}),
            ] {
                let refusal = world.refused(&bytes(&message));
                assert_eq!(refusal.reason, Reason::NotAMessage, "{message}");
            }
        }
    }

    #[test]
    fn given_an_unknown_field_in_any_message_then_it_is_refused_and_nothing_changes() {
        let world = World::new();
        for message in world.each_message() {
            for field in ["understood", "hidden", "extent", "Step", "generated"] {
                let more = with(&message, field, json!(true));
                let refusal = world.refused(&bytes(&more));
                assert_eq!(refusal.reason, Reason::NotAMessage, "{more}");
            }
            if message.get("pull_request").is_some() {
                let more = with(&world.id(), "understood", json!(true));
                let more = with(&message, "pull_request", more);
                let refusal = world.refused(&bytes(&more));
                assert_eq!(refusal.reason, Reason::NotAMessage, "{more}");
            }
        }
    }

    #[test]
    fn given_a_field_that_is_missing_or_there_twice_then_it_is_refused_and_nothing_changes() {
        let world = World::new();
        for message in world.each_message() {
            for (field, value) in message.as_object().unwrap() {
                let refusal = world.refused(&bytes(&without(&message, field)));
                assert_eq!(refusal.reason, Reason::NotAMessage, "{message} {field}");
                let line = message.to_string();
                let twice = format!("{{\"{field}\":{value},{}", &line[1..]);
                let refusal = world.refused(twice.as_bytes());
                assert_eq!(refusal.reason, Reason::NotAMessage, "{twice}");
            }
        }
    }

    #[test]
    fn given_a_line_that_does_not_parse_then_it_is_refused_and_nothing_changes() {
        let world = World::new();
        let marker = world.each_message()[5].to_string();
        let deep = "[".repeat(60_000);
        let hidden = format!(r#"{{"message":"steps","x":{deep}"#);
        for line in [
            "",
            " ",
            "null",
            "6",
            "{}",
            "[]",
            "\"steps\"",
            "step 1",
            &marker[..marker.len() - 1],
            &format!("{marker}{marker}"),
            &format!("{marker} x"),
            &format!("\u{feff}{marker}"),
            &deep,
            &hidden,
        ] {
            let refusal = world.refused(line.as_bytes());
            assert_eq!(refusal.reason, Reason::NotAMessage, "{line}");
        }
        let odd = [marker.as_bytes(), b"\xff"].concat();
        assert_eq!(world.refused(&odd).reason, Reason::NotAMessage);
        // Bytes that are no UTF-8 inside a text, where a careless reader would replace them.
        for (at, text) in [(3, "fee"), (4, "Weeks"), (4, "Claude")] {
            let line = world.each_message()[at].to_string();
            let (before, after) = line.split_once(text).unwrap();
            for odd in [&b"\xff"[..], b"\xed\xa0\x80", b"\xc0\x80"] {
                let line = [before.as_bytes(), odd, after.as_bytes()].concat();
                assert_eq!(world.refused(&line).reason, Reason::NotAMessage);
            }
        }
    }

    #[test]
    fn given_a_step_that_does_not_exist_then_it_is_refused_and_nothing_changes() {
        let world = World::new();
        let each = world.each_message();
        for message in [&each[2], &each[4], &each[5]] {
            for number in [4, u32::MAX] {
                let refusal = world.refused(&bytes(&with(message, "step", json!(number))));
                let expected =
                    Refusal::new(Reason::UnknownStep, format!("there is no Step {number}"));
                assert_eq!(refusal, expected);
            }
            for odd in [
                json!(0),
                json!(-1),
                json!(1.0),
                json!("1"),
                json!(4_294_967_297_u64),
                json!(null),
                json!([1]),
            ] {
                let refusal = world.refused(&bytes(&with(message, "step", odd)));
                assert_eq!(refusal.reason, Reason::NotAMessage);
            }
        }
    }

    #[test]
    fn given_another_pull_request_than_the_open_one_then_it_is_refused_and_nothing_changes() {
        let world = World::new();
        let each = world.each_message();
        let nobody = CommitId::new(&"a".repeat(40)).unwrap();
        let (base, head) = (&world.id.base, &world.id.head);
        for (base, head) in [(base, &nobody), (&nobody, head), (head, base)] {
            let (base, head) = (base.clone(), head.clone());
            let other = id(&PullRequestId { base, head });
            for message in [&each[4], &each[5], &each[7]] {
                let other = with(message, "pull_request", other.clone());
                let words = "that Pull request is not the open one";
                let expected = Refusal::new(Reason::NotTheOpenOne, words);
                assert_eq!(world.refused(&bytes(&other)), expected);
            }
        }
        // A short id names no Pull request here.
        let short = json!({"base": base.as_str(), "head": &head.as_str()[..7]});
        let short = with(&each[5], "pull_request", short);
        assert_eq!(world.refused(&bytes(&short)).reason, Reason::NotAMessage);
    }

    #[test]
    fn given_narration_of_the_wrong_length_then_it_is_refused_and_nothing_changes() {
        let world = World::new();
        let narration = &world.each_message()[4];
        let refused = |text: &str| world.refused(&bytes(&with(narration, "text", json!(text))));
        assert_eq!(refused("").reason, Reason::NarrationEmpty);
        assert_eq!(refused(" \n\u{7}").words, "the Narration is empty");
        let long = refused(&"ä".repeat(4001));
        let words = "the Narration has 4001 characters, and 4000 is the most";
        assert_eq!(long, Refusal::new(Reason::NarrationTooLong, words));
        let most = with(narration, "text", json!("ä".repeat(4000)));
        assert!(world.ask(&most)["answer"]["changed"].is_object());
    }

    #[test]
    fn given_a_function_or_a_path_outside_both_commits_then_its_source_is_refused() {
        let world = World::new();
        fs::write(world.repository.folder().join("own.rs"), "fn own() {}\n").unwrap();
        let source = &world.each_message()[3];
        let of = |path: &str, name: &str| {
            let message = with(&with(source, "path", json!(path)), "name", json!(name));
            world.refused(&bytes(&message)).reason
        };
        assert_eq!(of("own.rs", "own"), Reason::UnknownFunction);
        assert_eq!(of(LOANS, "tax"), Reason::UnknownFunction);
        for path in ["/etc/passwd", "../own.rs", "crates/../own.rs", "", "a//b"] {
            assert_eq!(of(path, "own"), Reason::NotAMessage, "{path}");
        }
        let side = |side: Value| world.refused(&bytes(&with(source, "side", side))).reason;
        assert_eq!(side(json!("checkout")), Reason::NotAMessage);
        assert_eq!(side(json!("Head")), Reason::NotAMessage);
        // Only the head has it.
        let new = "a_week_that_has_started_counts_in_full";
        let message = json!({"message": "function_source", "side": "base",
            "path": "crates/lending/tests/loans_behaviour.rs", "name": new});
        let refusal = world.refused(&bytes(&message));
        assert_eq!(refusal.reason, Reason::UnknownFunction);
    }

    #[test]
    fn given_words_in_narration_a_title_and_source_then_no_line_of_the_log_holds_one_of_them() {
        listen();
        let files = [FixtureFile::file("one.rs", "fn one() { secret() }\n")];
        let mut repository = Fixture::new().unwrap();
        let base = repository.commit(&[], "base", &[]).unwrap();
        let head = repository.commit(&[&base], "secret", &files).unwrap();
        let world = World::of(repository, PullRequestId { base, head }).opened();
        let source = json!({"message": "function_source", "side": "head", "path": "one.rs",
            "name": "one"});
        let narration = json!({"message": "set_narration", "pull_request": world.id(),
            "step": 1, "text": "secret", "by": "secret", "annotations": [{"side": "head",
            "path": "one.rs", "first": 1, "last": 1, "part": "secret", "words": "secret"}]});
        let mut messages = world.each_message();
        messages[6] = json!({"message": "function_steps",
            "function": {"path": "one.rs", "name": "one"}});
        messages[3] = source;
        world.ask(&narration);
        messages[4] = narration.clone();
        let from = lines().len();
        for at in [0, 2, 3, 4, 1, 6] {
            let message = &messages[at];
            let answer = world.ask(message);
            assert!(answer["answer"].is_object(), "{answer}");
            let told = answer.to_string().contains("secret");
            assert!(told, "{answer}");
        }
        world.refused(&bytes(&with(&narration, "secret", json!(1))));
        world.refused(&bytes(&with(&narration, "step", json!(9))));
        world.refused(&bytes(&json!({"message": "secret"})));
        let lines = lines();
        assert!(lines.len() > from);
        for line in lines {
            assert!(!line.contains("secret"), "{line}");
        }
    }
}

/// One at a time in all of the places that a line has: this in the place of what stands there, and
/// this as a field that nobody knows.
fn everywhere(message: &Value, secret: &Value) -> Vec<Value> {
    let mut lines = vec![secret.clone()];
    match message {
        Value::Object(fields) => {
            lines.push(with(message, "secret", secret.clone()));
            for (field, value) in fields {
                let inner = everywhere(value, secret);
                lines.extend(inner.into_iter().map(|it| with(message, field, it)));
            }
        }
        Value::Array(all) => {
            for (at, value) in all.iter().enumerate() {
                let inner = everywhere(value, secret).into_iter().map(|it| {
                    let mut all = all.clone();
                    all[at] = it;
                    Value::Array(all)
                });
                lines.extend(inner);
            }
        }
        _ => {}
    }
    lines
}

/// What isn't a message is refused with the same words always, and `refused` looks at them.
#[test]
fn given_a_text_anywhere_in_a_line_that_is_no_message_then_no_answer_and_no_log_has_it() {
    listen();
    let world = World::new();
    let mut messages = world.each_message();
    let annotation = json!({"side": "head", "path": LOANS, "first": 1, "last": 1, "part": "a",
        "words": "Why."});
    messages[4]["annotations"] = json!([annotation]);
    let start = lines().len();
    let mut refused = 0;
    for message in messages {
        for secret in [
            json!("secret"),
            json!(["secret"]),
            json!({"secret": "secret"}),
            json!(-7777),
        ] {
            for line in everywhere(&message, &secret) {
                // Words in the place of words, a path or a name are no mistake of the form. If they
                // are refused for something else, that doesn't repeat them either.
                if serde_json::from_value::<Message>(line.clone()).is_ok() {
                    let answer = world.ask(&line).to_string();
                    assert!(!answer.contains("secret"), "{answer}");
                    continue;
                }
                refused += 1;
                let refusal = world.refused(&bytes(&line));
                assert_eq!(refusal.reason, Reason::NotAMessage, "{line}");
            }
        }
    }
    assert!(refused > 100, "{refused}");
    for line in lines().split_off(start) {
        assert!(!line.contains("secret") && !line.contains("7777"), "{line}");
    }
}

mod messages {
    use super::*;

    /// The client makes them with the same types.
    #[test]
    fn each_is_written_as_it_is_read() {
        let world = World::closed();
        let function = |side| Message::FunctionSource {
            side,
            path: RepoPath::new(LOANS).unwrap(),
            name: QualifiedName::new("fee").unwrap(),
        };
        let (one, two) = (step(1), step(2));
        let messages = [
            Message::PullRequest {},
            Message::Steps {},
            Message::Step { step: one },
            function(Side::Head),
            Message::SetNarration {
                pull_request: world.id.clone(),
                step: one,
                text: "Weeks count from their start.".to_owned(),
                annotations: vec![],
                by: "Claude".to_owned(),
            },
            Message::MoveMarker {
                pull_request: world.id.clone(),
                step: two,
            },
            Message::FunctionSteps {
                function: Some(NamedFunction {
                    path: RepoPath::new(LOANS).unwrap(),
                    name: QualifiedName::new("fee").unwrap(),
                }),
            },
            Message::ExplainFunction {
                pull_request: world.id.clone(),
                function: NamedFunction {
                    path: RepoPath::new(LOANS).unwrap(),
                    name: QualifiedName::new("fee").unwrap(),
                },
                steps: vec![],
                inputs: vec![NewInputLine {
                    number: 1,
                    name: "days_late".to_owned(),
                    holds: "how late it is".to_owned(),
                }],
                route: vec![],
                by: "Claude".to_owned(),
            },
        ];
        assert_eq!(messages.len(), world.each_message().len());
        for (message, written) in messages.iter().zip(world.each_message()) {
            assert_eq!(serde_json::to_value(message).unwrap(), written);
            let read: Message = serde_json::from_value(written).unwrap();
            assert_eq!(read, *message);
        }
        let annotation = NewAnnotation {
            side: Side::Base,
            path: LOANS.to_owned(),
            first: 1,
            last: 2,
            part: None,
            words: "Why.".to_owned(),
        };
        let written = json!({"side": "base", "path": LOANS, "first": 1, "last": 2, "part": null,
            "words": "Why."});
        assert_eq!(serde_json::to_value(annotation).unwrap(), written);
        let base = serde_json::to_value(function(Side::Base)).unwrap();
        assert_eq!(base["side"], "base");
        assert_eq!(
            serde_json::from_value::<Message>(base).unwrap(),
            function(Side::Base)
        );
    }

    #[test]
    fn with_no_pull_request_open_each_message_is_refused_with_nothing_open() {
        let world = World::closed();
        let ask = |when: &str| {
            for message in world.each_message() {
                let nothing = json!({"refused": {"reason": "nothing_open",
                    "words": "no Pull request is open"}});
                assert_eq!(world.ask(&message), nothing, "{when}: {message}");
            }
        };
        ask("nothing is open");
        let checkout = world.repository.folder();
        world.service.open_repository(checkout).unwrap();
        ask("a Repository is open");
        world.service.open_pull_request(&world.id.head).unwrap();
        for message in world.each_message() {
            assert!(world.ask(&message)["answer"].is_object(), "{message}");
        }
        world.service.open_repository(checkout).unwrap();
        ask("the Pull request was closed");
    }

    /// What it changes is the Marker and Narration, and then only for the Step it names.
    #[test]
    fn those_that_only_read_change_nothing_and_those_that_write_change_what_they_say() {
        let world = World::new();
        let before = world.all();
        let each = world.each_message();
        for message in each[..4].iter().chain([&each[6]]) {
            assert!(world.ask(message)["answer"].is_object(), "{message}");
        }
        assert!(world.all() == before);

        let narration = json!({"text": "Weeks count from their start.", "by": "Claude",
            "generated": true});
        let first = untouched(1, "What changed", &lending(), true);
        let first = with(&first, "narration", narration);
        let answer = world.ask(&each[4]);
        let changed = |step: &Value| json!({"answer": {"changed": {"pull_request": world.id(), "step": step}}});
        assert_eq!(answer, changed(&first));
        let second = untouched(2, "The proof", &Value::Null, true);
        assert_eq!(world.ask(&each[5]), changed(&second));

        let state = world.service.pull_request().unwrap();
        let walk = &state.walkthrough;
        assert_eq!(walk.marker(), step(2));
        assert_eq!(walk.progress().understood, 0);
        let told = walk.steps().iter().map(|step| step.narration().is_some());
        assert_eq!(told.collect::<Vec<_>>(), [true, false, false]);
        assert_eq!(world.told.load(Ordering::SeqCst), before.2 + 2);
        let events = world.all().1.events;
        assert_eq!(events.len(), before.1.events.len() + 2);
    }

    #[test]
    fn a_write_answers_with_the_step_it_names_and_not_with_the_one_that_has_the_marker() {
        let world = World::new();
        let message = json!({"message": "set_narration", "pull_request": world.id(), "step": 2,
            "text": "The tests.", "by": "Claude", "annotations": []});
        let answer = world.ask(&message);
        let changed = &answer["answer"]["changed"]["step"];
        assert_eq!(changed["number"], 2, "{answer}");
        assert_eq!(changed["marker"], false);
        assert_eq!(changed["narration"]["text"], "The tests.");
        let state = world.service.pull_request().unwrap();
        assert_eq!(state.walkthrough.marker(), step(1));
        // Nor does a read take the one for the other.
        let given = world.ask(&json!({"message": "step", "step": 2}));
        assert_eq!(&given["answer"]["step"]["step"], changed);
        assert_eq!(
            given["answer"]["step"]["files"].as_array().unwrap().len(),
            5
        );
    }

    #[test]
    fn narration_is_kept_and_given_as_it_was_sent_and_a_later_one_takes_its_place() {
        let world = World::new();
        let understood = Command::SetUnderstood(step(1));
        world.service.walk(&world.id, understood).unwrap();
        for text in [
            "First.",
            " \t<b>\"Weeks\"</b>\n\n\u{202e}count \u{1b}[31m\u{e9}\u{1f4da} \n",
        ] {
            let by = " Claude \"3\" ";
            let message = with(
                &with(&world.each_message()[4], "text", json!(text)),
                "by",
                json!(by),
            );
            let changed = world.ask(&message)["answer"]["changed"]["step"].clone();
            let mut expected = untouched(1, "What changed", &lending(), true);
            expected["understood"] = json!(true);
            expected["narration"] = json!({"text": text, "by": by, "generated": true});
            assert_eq!(changed, expected);
            let steps = world.ask(&json!({"message": "steps"}));
            assert_eq!(steps["answer"]["steps"]["steps"][0]["step"], expected);
            let one = world.ask(&json!({"message": "step", "step": 1}));
            assert_eq!(one["answer"]["step"]["step"], expected);
        }
    }
}

mod answers {
    use super::*;

    #[test]
    fn a_pull_request_comes_with_its_message_its_totals_and_its_problems() {
        let world = World::new();
        let given = &world.ask(&json!({"message": "pull_request"}))["answer"]["pull_request"];
        let total =
            |files, added, removed| json!({"files": files, "added": added, "removed": removed});
        let section = |heading, text| json!({"heading": heading, "text": text});
        let sections = [
            section(
                "Intent",
                "A book that is late costs something from the first day on.\n\n",
            ),
            section(
                "What changed",
                "- The fee counts a week as soon as it starts.\n\
                 - The library says how many books are allowed.\n\n",
            ),
            section("Why", "A fee that starts after a week reminds nobody.\n\n"),
            section("Tests", "A day, a week and a day more.\n"),
        ];
        let expected = json!({
            "pull_request": world.id(),
            "title": "Charge for a started week",
            "number": 12,
            "sections": sections,
            "code": total(1, 3, 6),
            "tests": total(5, 17, 6),
            "paper_trail": total(4, 9, 3),
            "problems": [],
        });
        assert_eq!(given, &expected);
    }

    #[test]
    fn a_message_with_no_number_and_no_heading_and_a_problem_are_told_too() {
        let odd = [
            FixtureFile::file("pnpm-workspace.yaml", "packages: {\n"),
            FixtureFile::file("a.md", "a\n"),
        ];
        let mut repository = Fixture::new().unwrap();
        let base = repository.commit(&[], "base", &[]).unwrap();
        // It goes through as it is, on one line.
        let message = "A \"title\"\u{202e}\n\nJust\u{1b} words.\n";
        let head = repository.commit(&[&base], message, &odd).unwrap();
        let world = World::of(repository, PullRequestId { base, head }).opened();
        let given = &world.ask(&json!({"message": "pull_request"}))["answer"]["pull_request"];
        assert_eq!(given["title"], "A \"title\"\u{202e}");
        assert_eq!(given["number"], Value::Null);
        let [section] = &given["sections"].as_array().unwrap()[..] else {
            unreachable!("{given}");
        };
        assert_eq!(section["heading"], Value::Null);
        assert!(
            section["text"]
                .as_str()
                .unwrap()
                .contains("Just\u{1b} words.")
        );
        let [problem] = &given["problems"].as_array().unwrap()[..] else {
            unreachable!("{given}");
        };
        assert_eq!(problem["place"], "pnpm-workspace.yaml");
        assert_eq!(problem["count"], 1);
    }

    #[test]
    fn the_steps_come_with_their_marks_and_the_status_and_counts_of_their_files() {
        let world = World::new();
        let understood = Command::SetUnderstood(step(3));
        world.service.walk(&world.id, understood).unwrap();
        let given = &world.ask(&json!({"message": "steps"}))["answer"]["steps"];
        let file = |path, status, added, removed| json!({"path": path, "status": status, "added": added, "removed": removed});
        let changed = |path, added, removed| file(path, "Modified", added, removed);
        let third = untouched(3, "The paper trail", &Value::Null, false);
        let expected = json!({"pull_request": world.id(), "steps": [
            {
                "step": untouched(1, "What changed", &lending(), true),
                "files": [changed(LOANS, 3, 6)],
            },
            {
                "step": untouched(2, "The proof", &Value::Null, false),
                "files": [
                    changed("crates/lending/tests/loans_behaviour.rs", 8, 2),
                    changed("crates/lending-wasm/tests/entry_points.rs", 2, 1),
                    changed("web/packages/lending/test/acceptance.test.ts", 2, 2),
                    changed("web/packages/lending/test/policy.test.ts", 1, 1),
                    changed("web/packages/lending/test/security.test.ts", 4, 0),
                ],
            },
            {
                "step": with(&third, "understood", json!(true)),
                "files": [
                    changed("GLOSSARY.md", 1, 1),
                    changed("docs/follow-ups/late-fee.md", 1, 1),
                    file("docs/notes/started-weeks.md", "Added", 5, 0),
                    changed("docs/risks.md", 2, 1),
                ],
            },
        ]});
        assert_eq!(given, &expected);
    }

    #[test]
    fn a_step_comes_with_its_changes_and_each_line_with_its_numbers_and_its_change() {
        let world = World::new();
        world.ask(&world.each_message()[4]);
        let given = &world.ask(&json!({"message": "step", "step": 1}))["answer"]["step"];
        let narration = json!({"text": "Weeks count from their start.", "by": "Claude",
            "generated": true});
        let state = untouched(1, "What changed", &lending(), true);
        assert_eq!(given["step"], with(&state, "narration", narration));
        assert_eq!(given["annotations"], json!([]));
        assert_eq!(given["pull_request"], world.id());
        let [file] = &given["files"].as_array().unwrap()[..] else {
            unreachable!("{given}");
        };
        assert_eq!(file["path"], LOANS);
        assert_eq!(file["status"], "Modified");
        let change = |name, edit, added, removed| {
            json!({"function": {"id": {"path": LOANS, "name": name}, "edit": edit,
                "is_test": false, "added": added, "removed": removed}})
        };
        let changes = json!([
            change("Loans::may_borrow", "DocOnly", 2, 1),
            change("fee", "Body", 1, 5),
        ]);
        assert_eq!(file["changes"], changes);
        let line = |mark, old: Value, new: Value, change: Value, text| {
            json!({"mark": mark, "old": old, "new": new, "change": change, "text": text,
                "has_newline": true})
        };
        let same =
            |old: u32, new: u32, text| line("context", json!(old), json!(new), Value::Null, text);
        let added = |new: u32, change: u32, text| {
            line("added", Value::Null, json!(new), json!(change), text)
        };
        let removed = |old: u32, change: u32, text| {
            line("removed", json!(old), Value::Null, json!(change), text)
        };
        let runs = json!([
            [
                same(12, 12, "    }"),
                same(13, 13, ""),
                same(14, 14, "    /// Whether the reader may take one more book."),
                removed(15, 0, "    /// Nobody may have more than a few."),
                added(15, 0, "    /// Nobody may have more than five,"),
                added(16, 0, "    /// whatever their age."),
                same(16, 17, "    pub fn may_borrow(&self) -> bool {"),
                same(17, 18, "        self.books.len() < 5"),
                same(18, 19, "    }"),
            ],
            [
                same(20, 21, ""),
                same(
                    21,
                    22,
                    "/// What a book costs that comes back late, in cents."
                ),
                same(22, 23, "pub fn fee(days_late: u32) -> u32 {"),
                removed(23, 1, "    if days_late < 7 {"),
                removed(24, 1, "        return 0;"),
                removed(25, 1, "    }"),
                removed(26, 1, "    let weeks = days_late / 7;"),
                removed(27, 1, "    weeks * 50"),
                added(24, 1, "    days_late.div_ceil(7) * 50"),
                same(28, 25, "}"),
            ],
        ]);
        assert_eq!(file["lines"], json!({"runs": runs}));
    }

    #[test]
    fn a_renamed_file_lines_outside_functions_and_a_last_line_without_a_newline_are_told() {
        let rest = "fn other() {\n    let a = 1;\n    let b = 2;\n    let c = a + b;\n}\n";
        let base = format!("{rest}\nfn gone() {{}}\n// one");
        let head = format!("{rest}\n// two");
        let world = World::change(
            &[FixtureFile::file("old.rs", base)],
            &[FixtureFile::file("new.rs", head)],
        );
        let given = &world.ask(&json!({"message": "step", "step": 1}))["answer"]["step"];
        let [file] = &given["files"].as_array().unwrap()[..] else {
            unreachable!("{given}");
        };
        assert_eq!(file["path"], "new.rs");
        assert_eq!(file["status"], json!({"Renamed": {"from": "old.rs"}}));
        let gone = json!({"function": {"id": {"path": "old.rs", "name": "gone"},
            "edit": "Removed", "is_test": false, "added": 0, "removed": 1}});
        let outside = json!({"outside_functions": {"added": 1, "removed": 1}});
        assert_eq!(file["changes"], json!([gone, outside]));
        let run = file["lines"]["runs"][0].as_array().unwrap();
        let ends: Vec<_> = run
            .iter()
            .map(|line| (&line["text"], &line["change"], &line["has_newline"]))
            .skip(3)
            .collect();
        let expected = [
            (json!("fn gone() {}"), json!(0), json!(true)),
            (json!("// one"), json!(1), json!(false)),
            (json!("// two"), json!(1), json!(false)),
        ];
        assert_eq!(ends, expected.each_ref().map(|(a, b, c)| (a, b, c)));
    }

    #[test]
    fn each_line_of_three_changes_names_its_own_and_blanks_and_odd_names_stay_as_they_are() {
        let path = "odd \"\u{202e}\tname\".rs";
        let text = |body: &str| {
            let one = |name| format!("fn {name}() {{\n{body}}}\n");
            ["a", "b", "c"].map(one).concat()
        };
        let head = text("\tlet a = 1; \t\r\n");
        let world = World::change(
            &[FixtureFile::file(path, text(""))],
            &[FixtureFile::file(path, head)],
        );
        let given = &world.ask(&json!({"message": "step", "step": 1}))["answer"]["step"];
        let file = &given["files"][0];
        assert_eq!(file["path"], path);
        let names = [0, 1, 2].map(|at| &file["changes"][at]["function"]["id"]["name"]);
        assert_eq!(names, ["a", "b", "c"]);
        let lines = file["lines"]["runs"][0].as_array().unwrap().iter();
        let added: Vec<_> = lines
            .filter(|line| line["mark"] == "added")
            .map(|line| (line["change"].clone(), line["text"].clone()))
            .collect();
        let text = json!("\tlet a = 1; \t\r");
        assert_eq!(added, [0, 1, 2].map(|at| (json!(at), text.clone())));
    }

    #[test]
    fn a_file_without_lines_comes_with_the_reason_that_the_query_gives() {
        let commit = |digit: &str| CommitId::new(&digit.repeat(40)).unwrap();
        let large = "a".repeat(2_000_001);
        let world = World::change(
            &[
                FixtureFile::file("binary.md", b"\0"),
                FixtureFile::file("large.md", &large),
                FixtureFile::link("link.md", "a"),
                FixtureFile::file("mode.md", "a mode\n"),
                FixtureFile::file("moved.md", "is moved\nas it is\n"),
                FixtureFile::submodule("sub.md", &commit("1")),
            ],
            &[
                FixtureFile::file("binary.md", b"\0\0"),
                FixtureFile::file("empty.md", ""),
                FixtureFile::file("large.md", format!("{large}b")),
                FixtureFile::link("link.md", "b"),
                FixtureFile::executable("mode.md", "a mode\n"),
                FixtureFile::file("new.md", "is moved\nas it is\n"),
                FixtureFile::submodule("sub.md", &commit("2")),
            ],
        );
        let given = &world.ask(&json!({"message": "step", "step": 1}))["answer"]["step"];
        let files = given["files"].as_array().unwrap();
        let reasons: Vec<_> = files
            .iter()
            .map(|file| &file["lines"]["no_hunks"])
            .collect();
        let expected = [
            "binary",
            "empty",
            "too_large",
            "link",
            "mode",
            "renamed",
            "submodule",
        ];
        assert_eq!(reasons, expected);
        assert!(files.iter().all(|file| file["changes"] == json!([])));
    }

    /// A line costs 48 bytes and its text, so the first two take all but 13 of the bytes. With the
    /// limit of the window all would fit.
    #[test]
    fn past_twenty_megabytes_of_lines_the_files_come_with_their_changes_and_too_much() {
        let world = World::change(
            &[],
            &[
                FixtureFile::file("a.md", "a\n".repeat(200_000)),
                FixtureFile::file("b.md", "b\n".repeat(208_163)),
                FixtureFile::file("c.md", "c\n"),
                FixtureFile::file("d.md", ""),
            ],
        );
        let given = &world.ask(&json!({"message": "step", "step": 1}))["answer"]["step"];
        let files = given["files"].as_array().unwrap();
        let told: Vec<_> = files
            .iter()
            .map(|file| {
                let runs = file["lines"]["runs"][0].as_array().map(Vec::len);
                let added = &file["changes"][0]["outside_functions"]["added"];
                (runs, added.as_u64(), file["lines"] == "too_much")
            })
            .collect();
        let expected = [
            (Some(200_000), Some(200_000), false),
            (Some(208_163), Some(208_163), false),
            (None, Some(1), true),
            (None, None, false),
        ];
        assert_eq!(told, expected);
    }

    #[test]
    fn a_function_comes_with_its_text_and_its_lines_from_the_side_that_was_asked_for() {
        let world = World::new();
        let ask = |side| {
            let message = with(&world.each_message()[3], "side", json!(side));
            world.ask(&message)["answer"]["function_source"].clone()
        };
        let range = |first, last| json!({"first": first, "last": last});
        let expected = json!({
            "pull_request": world.id(),
            "side": "head",
            "function": {
                "id": {"path": LOANS, "name": "fee"},
                "lines": {"doc": range(22, 22), "signature": range(23, 23), "body": range(24, 25)},
                "is_test": false,
            },
            "text": "/// What a book costs that comes back late, in cents.\n\
                pub fn fee(days_late: u32) -> u32 {\n    days_late.div_ceil(7) * 50\n}\n",
        });
        assert_eq!(ask("head"), expected);
        let base = ask("base");
        assert_eq!(base["side"], "base");
        assert!(base["text"].as_str().unwrap().contains("days_late / 7"));
    }
}

mod failing {
    use super::*;

    #[test]
    fn what_has_gone_from_the_repository_is_refused_as_failed_in_the_words_of_git() {
        let text = "fn one() {}\n";
        let world = World::change(&[], &[FixtureFile::file("one.rs", text)]);
        let blob = world.repository.object(ObjectKind::Blob, text.as_bytes());
        let blob = blob.unwrap();
        world.repository.remove(&blob).unwrap();
        for message in [
            json!({"message": "step", "step": 1}),
            json!({"message": "function_source", "side": "head", "path": "one.rs", "name": "one"}),
        ] {
            let refusal = world.refused(&bytes(&message));
            assert_eq!(refusal.reason, Reason::Failed);
            assert!(refusal.words.contains(blob.as_str()), "{}", refusal.words);
        }
        // The rest can still be read.
        assert!(world.ask(&json!({"message": "steps"}))["answer"].is_object());
    }

    #[test]
    fn narration_that_cant_be_stored_is_refused_as_not_kept() {
        let world = World::closed();
        let data = DataFolder::at(&world.folder.0).unwrap();
        let checkout = world.repository.folder();
        let files = data.of_repository(checkout).unwrap();
        // One that a newer Orrery wrote is neither used nor set aside.
        let state = files.join("state.sqlite");
        drop(State::open(&files, checkout).unwrap());
        let sqlite = rusqlite::Connection::open(&state).unwrap();
        sqlite.pragma_update(None, "user_version", 99).unwrap();
        drop(sqlite);
        let world = world.opened();
        let answer = world.ask(&world.each_message()[4]);
        assert_eq!(answer["refused"]["reason"], "not_kept", "{answer}");
        let state = world.service.pull_request().unwrap();
        assert!(state.walkthrough.steps()[0].narration().is_none());
        // The Marker moves all the same (D-92).
        let answer = world.ask(&world.each_message()[5]);
        assert_eq!(answer["answer"]["changed"]["step"]["marker"], true);
    }
}

/// Keeps every log line of this run with the thread that wrote it.
struct Lines(Mutex<Vec<(ThreadId, String)>>);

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
        let line = (thread::current().id(), line.0);
        self.0.lock().unwrap().push(line);
    }

    fn flush(&self) {}
}

/// Has to be called before the first command.
fn listen() {
    static ONCE: Once = Once::new();
    ONCE.call_once(|| {
        log::set_logger(&LINES).unwrap();
        log::set_max_level(log::LevelFilter::Trace);
    });
}

/// What this very test has written. Each test has a thread of its own.
fn lines() -> Vec<String> {
    let (all, own) = (LINES.0.lock().unwrap(), thread::current().id());
    let own = all.iter().filter(|(thread, _)| *thread == own);
    own.map(|(_, line)| line.clone()).collect()
}

/// Where the socket is, and who may have it.
mod place {
    use super::*;

    const SOCKET: &str = "narrator.sock";
    const LOCK: &str = "narrator.lock";

    /// What stands at a path: its inode, its mode with its type, and its size.
    fn stands(path: &Path) -> (u64, u32, u64) {
        let found = path.symlink_metadata().unwrap();
        (found.ino(), found.mode(), found.size())
    }

    fn mode(path: &Path) -> u32 {
        path.symlink_metadata().unwrap().mode() & 0o7777
    }

    fn names(folder: &Path) -> Vec<String> {
        let entries = fs::read_dir(folder).unwrap();
        let mut names: Vec<_> = entries
            .map(|entry| entry.unwrap().file_name().into_string().unwrap())
            .collect();
        names.sort();
        names
    }

    /// What isn't Orrery's and can stand at a path.
    const KINDS: [&str; 5] = [
        "file",
        "folder",
        "dangling link",
        "link",
        "link to a socket",
    ];

    /// Puts one there. A link leads to `behind`.
    fn plant(kind: &str, at: &Path, behind: &Path) {
        match kind {
            "file" => fs::write(at, "mine").unwrap(),
            "folder" => fs::create_dir(at).unwrap(),
            "link" => fs::write(behind, "mine").unwrap(),
            "link to a socket" => drop(UnixListener::bind(behind).unwrap()),
            _ => {}
        }
        if kind.contains("link") {
            symlink(behind, at).unwrap();
        }
    }

    #[test]
    fn it_is_in_the_data_folder_and_its_owner_only_can_use_it() {
        let folder = Folder::new();
        let data = DataFolder::at(&folder.0).unwrap();
        assert_eq!(path_in(&data), folder.0.join(SOCKET));
        assert_eq!(names(&folder.0), [""; 0]);
        let socket = Socket::bind(&data).unwrap();
        assert_eq!(names(&folder.0), [LOCK, SOCKET]);
        assert_eq!(mode(&folder.0.join(SOCKET)), 0o600);
        assert_eq!(mode(&folder.0.join(LOCK)), 0o600);
        UnixStream::connect(path_in(&data)).unwrap();
        drop(socket);
        // The lock's file stays, or two could each hold one of that name.
        assert_eq!(names(&folder.0), [LOCK]);
        Socket::bind(&data).unwrap();
    }

    #[test]
    fn a_path_of_103_bytes_is_taken_and_one_more_is_refused_with_the_path_and_the_limit() {
        let folder = Folder::new();
        let room = 103 - folder.0.as_os_str().len() - "//narrator.sock".len();
        let fits = DataFolder::at(&folder.0.join("d".repeat(room))).unwrap();
        assert_eq!(path_in(&fits).as_os_str().as_bytes().len(), 103);
        let socket = Socket::bind(&fits).unwrap();
        UnixStream::connect(path_in(&fits)).unwrap();
        drop(socket);

        // Bytes count, and not letters.
        let longer = format!("{}\u{e9}", "d".repeat(room - 1));
        let longer = DataFolder::at(&folder.0.join(longer)).unwrap();
        let (path, bytes) = (path_in(&longer), 104);
        let error = Socket::bind(&longer).unwrap_err();
        let words = format!(
            "the socket's path {} has 104 bytes, and 103 is the most",
            path.display()
        );
        assert_eq!(error.to_string(), words);
        assert_eq!(error, SocketError::PathTooLong { path, bytes });
        assert_eq!(names(longer.path()), [""; 0]);
        // The path can't be helped by closing the folder, so it comes first.
        fs::set_permissions(longer.path(), Permissions::from_mode(0o755)).unwrap();
        assert_eq!(Socket::bind(&longer).unwrap_err(), error);
    }

    #[test]
    fn a_socket_that_a_crash_left_is_replaced() {
        let folder = Folder::new();
        let data = DataFolder::at(&folder.0).unwrap();
        // Its listener is gone and its file isn't, as after a crash. The lock ended with it.
        drop(UnixListener::bind(path_in(&data)).unwrap());
        fs::write(folder.0.join(LOCK), "").unwrap();
        UnixStream::connect(path_in(&data)).unwrap_err();
        let _socket = Socket::bind(&data).unwrap();
        UnixStream::connect(path_in(&data)).unwrap();
    }

    #[test]
    fn of_two_started_together_exactly_one_listens() {
        let folder = Folder::new();
        let data = DataFolder::at(&folder.0).unwrap();
        for _ in 0..50 {
            let together = Barrier::new(2);
            let start = || {
                together.wait();
                Socket::bind(&data)
            };
            let both = thread::scope(|scope| {
                let (one, other) = (scope.spawn(start), scope.spawn(start));
                [one.join().unwrap(), other.join().unwrap()]
            });
            let refused: Vec<_> = both.iter().filter_map(|one| one.as_ref().err()).collect();
            assert_eq!(refused, [&SocketError::AlreadyListening]);
            UnixStream::connect(path_in(&data)).unwrap();
        }
    }

    #[test]
    fn the_one_that_is_too_late_says_why_and_leaves_the_first_undisturbed() {
        let folder = Folder::new();
        let data = DataFolder::at(&folder.0).unwrap();
        let first = Socket::bind(&data).unwrap();
        let before = stands(&path_in(&data));
        let error = Socket::bind(&data).unwrap_err();
        assert_eq!(error, SocketError::AlreadyListening);
        let words = "another Orrery is running, and Claude can only talk to that one";
        assert_eq!(error.to_string(), words);
        assert_eq!(stands(&path_in(&data)), before);
        UnixStream::connect(path_in(&data)).unwrap();
        // Whatever has taken the socket's place, it is the first one's to deal with.
        fs::remove_file(path_in(&data)).unwrap();
        fs::write(path_in(&data), "mine").unwrap();
        assert_eq!(Socket::bind(&data).unwrap_err(), error);
        fs::remove_file(path_in(&data)).unwrap();
        // Only until the first ends.
        drop(first);
        Socket::bind(&data).unwrap();
    }

    #[test]
    fn what_has_taken_its_place_is_left_alone_at_the_end() {
        for kind in KINDS.into_iter().chain(["socket"]) {
            let folder = Folder::new();
            let data = DataFolder::at(&folder.0).unwrap();
            let socket = Socket::bind(&data).unwrap();
            let path = path_in(&data);
            fs::remove_file(&path).unwrap();
            if kind == "socket" {
                drop(UnixListener::bind(&path).unwrap());
            } else {
                plant(kind, &path, &folder.0.join("behind"));
            }
            let before = stands(&path);
            drop(socket);
            assert_eq!(stands(&path), before, "{kind}");
        }
        // A link to the very socket that it made is not that socket.
        let folder = Folder::new();
        let data = DataFolder::at(&folder.0).unwrap();
        let socket = Socket::bind(&data).unwrap();
        fs::rename(path_in(&data), folder.0.join("moved")).unwrap();
        symlink(folder.0.join("moved"), path_in(&data)).unwrap();
        drop(socket);
        assert_eq!(names(&folder.0), ["moved", LOCK, SOCKET]);

        // Nor does it matter if nothing is there any more.
        let folder = Folder::new();
        let data = DataFolder::at(&folder.0).unwrap();
        let socket = Socket::bind(&data).unwrap();
        fs::remove_file(path_in(&data)).unwrap();
        drop(socket);
        assert_eq!(names(&folder.0), [LOCK]);
    }

    mod security {
        use super::*;

        #[test]
        fn given_something_else_at_the_path_of_the_socket_or_its_lock_then_it_is_left_as_it_was() {
            for (name, kind) in [SOCKET, LOCK]
                .iter()
                .flat_map(|name| KINDS.map(|k| (name, k)))
            {
                // A file is what a lock is.
                if (*name, kind) == (LOCK, "file") {
                    continue;
                }
                let folder = Folder::new();
                let data = DataFolder::at(&folder.0).unwrap();
                let (path, behind) = (folder.0.join(name), folder.0.join("behind"));
                plant(kind, &path, &behind);
                let look = || (stands(&path), behind.exists().then(|| stands(&behind)));
                let before = look();
                let error = Socket::bind(&data).unwrap_err();
                assert_eq!(error, SocketError::InTheWay(path.clone()), "{kind}");
                let words = format!(
                    "something else is at {}, and was left as it is",
                    path.display()
                );
                assert_eq!(error.to_string(), words);
                assert_eq!(look(), before, "{name}: {kind}");
                assert_eq!(
                    folder.0.join(SOCKET).exists(),
                    path.exists() && *name == SOCKET
                );
                // Once it is gone, nothing holds the next one up.
                match path.symlink_metadata().unwrap().is_dir() {
                    true => fs::remove_dir(&path).unwrap(),
                    false => fs::remove_file(&path).unwrap(),
                }
                Socket::bind(&data).unwrap();
            }
        }

        #[test]
        fn given_a_socket_at_the_path_of_the_lock_then_it_is_not_opened() {
            let folder = Folder::new();
            let data = DataFolder::at(&folder.0).unwrap();
            let path = folder.0.join(LOCK);
            let _other = UnixListener::bind(&path).unwrap();
            let error = Socket::bind(&data).unwrap_err();
            assert_eq!(error, SocketError::InTheWay(path));
        }

        #[test]
        fn given_what_a_lock_file_holds_then_it_is_kept() {
            let folder = Folder::new();
            let data = DataFolder::at(&folder.0).unwrap();
            fs::write(folder.0.join(LOCK), "mine").unwrap();
            Socket::bind(&data).unwrap();
            assert_eq!(fs::read(folder.0.join(LOCK)).unwrap(), b"mine");
        }

        /// Whoever can enter the folder could connect, on some systems whatever the socket's own mode.
        #[test]
        fn given_a_folder_that_was_opened_up_since_then_nothing_is_made_in_it() {
            let folder = Folder::new();
            let data = DataFolder::at(&folder.0).unwrap();
            fs::set_permissions(&folder.0, Permissions::from_mode(0o755)).unwrap();
            let error = Socket::bind(&data).unwrap_err();
            let open = FolderError::OpenToOthers(folder.0.clone());
            assert_eq!(error.to_string(), open.to_string());
            assert_eq!(error, SocketError::Folder(open));
            assert_eq!(names(&folder.0), [""; 0]);
            assert_eq!(mode(&folder.0), 0o755);
        }
    }
}

/// The socket in use, with real connections.
mod serving {
    use super::*;

    /// Longer than anything here takes, so that a test fails instead of waiting for good.
    const PATIENCE: Duration = Duration::from_secs(20);

    impl World {
        pub(crate) fn serve(&self) -> Serving {
            let data = DataFolder::at(&self.folder.0).unwrap();
            let socket = Socket::bind(&data).unwrap();
            socket.serve(self.service.clone()).unwrap()
        }

        pub(crate) fn connect(&self) -> Client {
            let path = path_in(&DataFolder::at(&self.folder.0).unwrap());
            let stream = UnixStream::connect(path).unwrap();
            // macOS refuses it if the other side has closed already.
            let _ = stream.set_read_timeout(Some(PATIENCE));
            let _ = stream.set_write_timeout(Some(PATIENCE));
            Client(BufReader::new(stream))
        }

        /// One that has a place, for which it may have to wait until another has let go.
        fn seated(&self) -> Client {
            let start = Instant::now();
            loop {
                let mut client = self.connect();
                // A refused one may be closed before it has written.
                let _ = client.0.get_mut().write_all(b"{}\n");
                match client.reason().as_str() {
                    "not_a_message" => return client,
                    other => assert_eq!(other, "busy"),
                }
                assert!(start.elapsed() < PATIENCE);
                thread::sleep(Duration::from_millis(5));
            }
        }
    }

    pub(crate) struct Client(BufReader<UnixStream>);

    impl Client {
        pub(crate) fn send(&mut self, bytes: &[u8]) {
            self.0.get_mut().write_all(bytes).unwrap();
        }

        pub(crate) fn answer(&mut self) -> Value {
            let mut line = String::new();
            self.0.read_line(&mut line).unwrap();
            assert!(line.ends_with('\n'), "{line:?}");
            serde_json::from_str(&line).unwrap()
        }

        pub(crate) fn reason(&mut self) -> String {
            let answer = self.answer();
            answer["refused"]["reason"].as_str().unwrap().to_owned()
        }

        fn ask(&mut self, message: &Value) -> Value {
            self.send(format!("{message}\n").as_bytes());
            self.answer()
        }

        /// What still comes until the connection ends, which it has to.
        fn rest(&mut self) -> Vec<u8> {
            let mut rest = Vec::new();
            match self.0.read_to_end(&mut rest) {
                // As Linux tells it if something that was sent had not been read.
                Err(error) if error.kind() == ErrorKind::ConnectionReset => {}
                read => drop(read.unwrap()),
            }
            rest
        }
    }

    /// Of this length, and refused if it is read.
    fn line_of(length: usize) -> Vec<u8> {
        let mut line = vec![b'x'; length];
        line.push(b'\n');
        line
    }

    #[test]
    fn each_message_gets_over_the_socket_what_it_gets_without_one() {
        let (world, other) = (World::new(), World::new());
        let _serving = world.serve();
        let mut client = world.connect();
        for (message, same) in world.each_message().iter().zip(other.each_message()) {
            assert_eq!(client.ask(message), other.ask(&same), "{message}");
        }
        // The window sees it too.
        let state = world.service.pull_request().unwrap();
        assert_eq!(state.walkthrough.marker(), step(2));
        assert!(state.walkthrough.steps()[0].narration().is_some());
    }

    #[test]
    fn a_line_is_a_message_however_it_is_cut_when_it_comes() {
        let world = World::new();
        let _serving = world.serve();
        let mut client = world.connect();
        let [first, second] = [0, 1].map(|at| world.each_message()[at].to_string());
        client.send(format!("{first}\n{second}\n").as_bytes());
        assert!(client.answer()["answer"]["pull_request"].is_object());
        assert!(client.answer()["answer"]["steps"].is_object());
        let (start, end) = first.split_at(9);
        for part in [start, end, "\n"] {
            client.send(part.as_bytes());
            thread::sleep(Duration::from_millis(20));
        }
        assert!(client.answer()["answer"]["pull_request"].is_object());
        // An empty one is a line as well.
        client.send(b"\n");
        assert_eq!(client.reason(), "not_a_message");
    }

    #[test]
    fn five_at_once_are_one_too_many_and_a_place_that_is_let_go_can_be_taken_again() {
        assert_eq!(CONNECTIONS, 4);
        let world = World::new();
        let _serving = world.serve();
        let mut four = [(); CONNECTIONS].map(|()| world.seated());
        for _ in 0..3 {
            let mut fifth = world.connect();
            let words = "4 programs are connected already, and no more can be";
            let busy = json!({"refused": {"reason": "busy", "words": words}});
            assert_eq!(fifth.answer(), busy);
            assert_eq!(fifth.rest(), b"");
        }
        // The four are as they were, and each place can be had again, more than once.
        for at in [0, 3, 1, 2, 0] {
            for client in &mut four {
                assert!(client.ask(&world.each_message()[1])["answer"].is_object());
            }
            four[at].0.get_mut().shutdown(Shutdown::Both).unwrap();
            four[at] = world.seated();
            assert_eq!(world.connect().reason(), "busy");
        }
    }

    #[test]
    fn a_command_that_panics_ends_its_own_connection_and_gives_the_place_back() {
        let world = World::new();
        let data = DataFolder::at(&world.folder.0).unwrap();
        let checkout = world.repository.folder();
        let armed = Arc::<AtomicUsize>::default();
        let panics = armed.clone();
        let service = Service::new(data.clone(), move || {
            if panics.load(Ordering::SeqCst) > 0 {
                std::panic::resume_unwind(Box::new(()));
            }
        });
        service.open_repository(checkout).unwrap();
        service.open_pull_request(&world.id.head).unwrap();
        let _serving = Socket::bind(&data).unwrap().serve(service).unwrap();
        armed.store(1, Ordering::SeqCst);
        let mut others = [(); CONNECTIONS - 1].map(|()| world.seated());
        for _ in 0..5 {
            let mut client = world.seated();
            client.send(format!("{}\n", world.each_message()[5]).as_bytes());
            assert_eq!(client.rest(), b"");
            // Whoever sees the end finds the place free at once.
            let mut next = world.connect();
            assert!(next.ask(&world.each_message()[0])["answer"].is_object());
        }
        for client in &mut others {
            assert!(client.ask(&world.each_message()[0])["answer"].is_object());
        }
    }

    #[test]
    fn when_it_stops_those_who_wait_are_let_go_and_another_can_listen() {
        let world = World::new();
        for _ in 0..3 {
            let serving = world.serve();
            let mut four = [(); CONNECTIONS].map(|()| world.seated());
            let start = Instant::now();
            drop(serving);
            assert!(start.elapsed() < Duration::from_secs(5));
            let path = path_in(&DataFolder::at(&world.folder.0).unwrap());
            assert!(!path.exists());
            for client in &mut four {
                assert_eq!(client.rest(), b"");
            }
        }
    }

    /// Also if the other side keeps its end, and so do they all.
    #[test]
    fn when_it_stops_its_threads_end() {
        let world = World::new();
        let data = DataFolder::at(&world.folder.0).unwrap();
        // The service holds it, and each thread holds the service.
        let token = Arc::new(());
        let (left, held) = (Arc::downgrade(&token), token);
        let service = Service::new(data.clone(), move || {
            let _ = &held;
        });
        let serving = Socket::bind(&data).unwrap().serve(service).unwrap();
        let four = [(); CONNECTIONS].map(|()| world.seated());
        assert!(left.upgrade().is_some());
        let start = Instant::now();
        drop(serving);
        while left.upgrade().is_some() {
            assert!(start.elapsed() < PATIENCE);
            thread::sleep(Duration::from_millis(5));
        }
        drop(four);
    }

    /// Four that don't read hold nobody up but themselves.
    #[test]
    fn an_answer_that_nobody_reads_holds_up_neither_the_window_nor_the_end() {
        let text = "0123456789abcdef\n".repeat(110_000);
        let world = World::change(&[], &[FixtureFile::file("a.md", text)]);
        let serving = world.serve();
        let mut four = [(); CONNECTIONS].map(|()| world.seated());
        for client in &mut four {
            client.send(b"{\"message\":\"step\",\"step\":1}\n");
            // The rest is more than a connection holds, so its thread waits from here on.
            assert!(!client.0.fill_buf().unwrap().is_empty());
        }
        let start = Instant::now();
        let understood = Command::SetUnderstood(step(1));
        world.service.walk(&world.id, understood).unwrap();
        assert!(world.ask(&world.each_message()[0])["answer"].is_object());
        assert_eq!(world.connect().reason(), "busy");
        drop(serving);
        assert!(start.elapsed() < Duration::from_secs(10));
        for client in &mut four {
            let rest = client.rest();
            assert!(!rest.ends_with(b"\n"), "{}", rest.len());
        }
        drop(world.serve());
    }

    /// One command is held in the middle of it, with others behind it on the same connection.
    #[test]
    fn what_is_still_waiting_when_it_stops_is_never_done() {
        let world = World::new();
        let data = DataFolder::at(&world.folder.0).unwrap();
        let (held, go) = (Arc::new(Barrier::new(2)), Arc::new(Barrier::new(2)));
        let armed = Arc::<AtomicUsize>::default();
        let told = Arc::<AtomicUsize>::default();
        let (count, arm, wait) = (told.clone(), armed.clone(), [held.clone(), go.clone()]);
        let service = Service::new(data.clone(), move || {
            if arm.load(Ordering::SeqCst) > 0 && count.fetch_add(1, Ordering::SeqCst) == 0 {
                for barrier in &wait {
                    barrier.wait();
                }
            }
        });
        service.open_repository(world.repository.folder()).unwrap();
        service.open_pull_request(&world.id.head).unwrap();
        armed.store(1, Ordering::SeqCst);
        let serving = Socket::bind(&data).unwrap();
        let serving = serving.serve(service.clone()).unwrap();
        let mut client = world.connect();
        let lines: String = (0..20)
            .map(|at| {
                format!(
                    "{}\n",
                    with(&world.each_message()[5], "step", json!((at + 1) % 3 + 1))
                )
            })
            .collect();
        client.send(lines.as_bytes());
        held.wait();
        // The others don't wait for the one that is held, nor does the end.
        let mut other = world.connect();
        for message in &world.each_message()[..4] {
            assert!(other.ask(message)["answer"].is_object());
        }
        drop(serving);
        assert_eq!(client.rest(), b"");
        go.wait();
        thread::sleep(Duration::from_millis(300));
        assert_eq!(told.load(Ordering::SeqCst), 1);
        let state = service.pull_request().unwrap();
        assert_eq!(state.walkthrough.marker(), step(2));
    }

    mod security {
        use super::*;

        #[test]
        fn given_a_line_over_the_limit_or_one_that_does_not_parse_then_the_connection_stays_open() {
            assert_eq!(LINE_LIMIT, 131_072);
            let world = World::new();
            let _serving = world.serve();
            let mut client = world.connect();
            let before = world.all();
            let words = "a line can have 131072 bytes, and this one has more";
            let too_long = json!({"refused": {"reason": "line_too_long", "words": words}});
            for length in [LINE_LIMIT - 1, LINE_LIMIT] {
                client.send(&line_of(length));
                assert_eq!(client.reason(), "not_a_message", "{length}");
            }
            for length in [LINE_LIMIT + 1, 2 * LINE_LIMIT + 1, 5_000_000] {
                client.send(&line_of(length));
                assert_eq!(client.answer(), too_long, "{length}");
                assert!(client.ask(&world.each_message()[0])["answer"].is_object());
            }
            // A whole message is refused for its length alone.
            let marker = world.each_message()[5].to_string();
            let room = " ".repeat(LINE_LIMIT - marker.len());
            client.send(format!("{marker} {room}\n").as_bytes());
            assert_eq!(client.answer(), too_long);
            client.send(b"{\"message\":\"understood\"}\n\xff\xfe\0\n");
            assert_eq!(client.reason(), "not_a_message");
            assert_eq!(client.reason(), "not_a_message");
            assert!(world.all() == before);
            client.send(format!("{marker}{room}\n").as_bytes());
            assert!(client.answer()["answer"]["changed"].is_object());
        }

        /// The same as without a socket, but for every thread that has written a line.
        #[test]
        fn given_words_that_come_and_go_over_the_socket_then_no_line_of_the_log_holds_them() {
            listen();
            let files = [FixtureFile::file("one.rs", "fn one() { overheard() }\n")];
            let mut repository = Fixture::new().unwrap();
            let base = repository.commit(&[], "base", &[]).unwrap();
            let head = repository.commit(&[&base], "overheard", &files).unwrap();
            let world = World::of(repository, PullRequestId { base, head }).opened();
            let serving = world.serve();
            let mut client = world.connect();
            let narration = with(&world.each_message()[4], "text", json!("overheard"));
            let narration = with(&narration, "by", json!("overheard"));
            for message in [
                &narration,
                &world.each_message()[0],
                &world.each_message()[1],
                &world.each_message()[2],
            ] {
                let answer = client.ask(message);
                assert!(answer["answer"].is_object(), "{answer}");
                assert!(answer.to_string().contains("overheard"), "{answer}");
            }
            client.send(b"overheard\n");
            assert_eq!(client.reason(), "not_a_message");
            client.send(&"overheard".repeat(20_000).into_bytes());
            client.send(b"\n");
            assert_eq!(client.reason(), "line_too_long");
            client.send(b"overheard");
            drop(serving);
            client.rest();
            let all = LINES.0.lock().unwrap().clone();
            for (_, line) in all.iter() {
                assert!(!line.contains("overheard"), "{line}");
            }
            for told in ["open", "closed"] {
                let told = format!("INFO the Narrator's socket is {told}");
                assert!(all.iter().any(|(_, line)| *line == told), "{told}");
            }
        }

        #[test]
        fn given_the_longest_narration_all_escaped_then_it_fits_on_a_line() {
            let world = World::new();
            let _serving = world.serve();
            let text = "\\ud83d\\udcda".repeat(4_000);
            let message = world.each_message()[4].to_string();
            let message = message.replace("Weeks count from their start.", &text);
            let mut client = world.connect();
            client.send(format!("{message}\n").as_bytes());
            let answer = client.answer();
            let narration = &answer["answer"]["changed"]["step"]["narration"]["text"];
            assert_eq!(narration, &json!("\u{1f4da}".repeat(4_000)));
        }

        /// Each character takes twelve bytes.
        #[test]
        fn given_the_longest_annotations_all_escaped_too_then_they_fit_on_a_line() {
            let book = "\u{1f4da}";
            let (path, part) = (book.repeat(200), book.repeat(200));
            let files = [FixtureFile::file(&path, format!("{part}\n"))];
            let world = World::change(&[], &files);
            let _serving = world.serve();
            let one = json!({"side": "head", "path": path, "first": 1, "last": 1, "part": part,
                "words": book.repeat(300)});
            let message = json!({"message": "set_narration", "pull_request": world.id(), "step": 1,
                "text": book.repeat(4_000), "by": book.repeat(100), "annotations": vec![one; 8]});
            let line = message.to_string().replace(book, "\\ud83d\\udcda");
            assert!(
                (116_400..=LINE_LIMIT).contains(&line.len()),
                "{}",
                line.len()
            );
            let mut client = world.connect();
            client.send(format!("{line}\n").as_bytes());
            let answer = client.answer();
            assert_eq!(answer["answer"]["changed"]["step"]["annotations"], 8);
            let given = client.ask(&json!({"message": "step", "step": 1}));
            let last = &given["answer"]["step"]["annotations"][7];
            assert_eq!(last["words"], book.repeat(300));
            assert_eq!(last["part"], json!({"first": 1, "last": 200}));
        }

        #[test]
        fn given_a_whole_message_without_its_newline_when_its_sender_is_gone_then_nothing_changes()
        {
            let world = World::new();
            let _serving = world.serve();
            let before = world.all();
            let mut client = world.connect();
            client.send(world.each_message()[5].to_string().as_bytes());
            client.0.get_mut().shutdown(Shutdown::Write).unwrap();
            // It ends once all that was sent has been read.
            assert_eq!(client.rest(), b"");
            assert!(world.all() == before);
        }

        #[test]
        fn given_each_message_and_a_thousand_narrations_then_the_repository_is_the_same_and_little_kept()
         {
            let world = World::new();
            let before = world.repository.contents().unwrap();
            let serving = world.serve();
            let mut client = world.connect();
            for message in world.each_message() {
                assert!(client.ask(&message)["answer"].is_object(), "{message}");
            }
            for at in 0..1_000 {
                let text = format!("{at} {}", "\u{1f4da}".repeat(3_900));
                let message = with(&world.each_message()[4], "text", json!(text));
                let one = json!({"side": "head", "path": LOANS, "first": at % 25 + 1,
                    "last": at % 25 + 1, "part": null, "words": "\u{1f4da}".repeat(300)});
                let message = with(&message, "annotations", json!(vec![one; 8]));
                assert!(client.ask(&message)["answer"].is_object(), "{at}");
            }
            drop(serving);
            assert!(world.repository.contents().unwrap() == before);
            let data = DataFolder::at(&world.folder.0).unwrap();
            let files = data.of_repository(world.repository.folder()).unwrap();
            let kept = fs::metadata(files.join("state.sqlite")).unwrap().len();
            assert!((1..1_000_000).contains(&kept), "{kept}");
        }
    }
}
