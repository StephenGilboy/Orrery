//! What a program says about the steps of a Function goes to its place or is refused (D-201,
//! D-210).

use super::*;
use service::api::inside::Explaining;
use service::socket::Entry;

/// `f` has a decision that ends the call and gives a name, then a call that Orrery doesn't know,
/// one that it does, and a loop. A call gets to it from `into` through `g`.
const FILE: &str = "\
fn f(a: u8, b: u8) -> u8 {
    let kept = if a > 3 { return 0; } else { a };
    b.into(kept);
    last();
    for one in all { }
    loop { }
}
/// Not `into`, which stands here only.
fn g() { f(1, 2); }
fn into() { g(); }
fn last() {}
";

fn world() -> World {
    World::change(&[], &[FixtureFile::file("a.rs", FILE)])
}

fn at(name: &str) -> Value {
    json!({"path": "a.rs", "name": name})
}

fn line(number: u32, name: &str) -> Value {
    json!({"number": number, "name": name, "line": "It.", "ends": null, "holds": null,
        "calls": null})
}

/// All that can be said of `f`.
fn whole(world: &World) -> Value {
    json!({"message": "explain_function", "pull_request": world.id(), "function": at("f"),
        "steps": [
            {"number": 2, "name": "into", "line": "Adds it.", "ends": null, "holds": null,
                "calls": at("into")},
            {"number": 1, "name": "a > 3", "line": "Is it full?", "ends": "It is full.",
                "holds": "What is kept.", "calls": null},
        ],
        "inputs": [{"number": 2, "name": "b", "holds": "A book."}],
        "route": [at("into"), at("g")], "by": "Claude"})
}

fn set(message: &Value, place: &str, value: Value) -> Value {
    let mut message = message.clone();
    *message.pointer_mut(place).unwrap() = value;
    message
}

impl World {
    fn said_of(&self, name: &str) -> Value {
        let asked = json!({"message": "function_steps", "function": at(name)});
        self.ask(&asked)["answer"]["function_steps"]["explanation"].clone()
    }

    /// The same Repository, as another Orrery finds it.
    fn restarted(&self) -> Service {
        let service = Service::new(DataFolder::at(&self.folder.0).unwrap(), || ());
        service.open_repository(self.repository.folder()).unwrap();
        service.open_pull_request(&self.id.head).unwrap();
        service
    }
}

#[test]
fn it_is_taken_told_shown_and_there_after_a_restart() {
    let world = world();
    let message = whole(&world);
    let explained = json!({"pull_request": world.id(), "steps": 2, "inputs": 1, "route": 2});
    assert_eq!(
        world.ask(&message)["answer"],
        json!({"explained": explained})
    );
    assert_eq!(world.told.load(Ordering::SeqCst), 3);
    let said = world.said_of("f");
    assert_eq!(said["whole"]["steps"][1]["ends"], "It is full.");
    assert_eq!(said["whole"]["route"], json!([1, 2]));
    assert_eq!(said["whole"]["by"], "Claude");
    // The window asks the state for it.
    let f = serde_json::from_value::<NamedFunction>(at("f"))
        .unwrap()
        .into();
    let steps = world.service.steps_of(&f).unwrap();
    let state = world.service.pull_request().unwrap();
    let shown = state.explanation_of(&steps.explained().unwrap());
    assert!(matches!(&shown, Explaining::Fits(_)), "{shown:?}");
    assert_eq!(shown, steps.explanation);

    let again = world.restarted();
    assert_eq!(again.steps_of(&f).unwrap().explanation, shown);
}

#[test]
fn the_next_one_takes_its_place_and_what_was_marked_and_said_of_steps_stays() {
    let world = world();
    let mark = Command::SetUnderstood(step(1));
    world.service.walk(&world.id, mark).unwrap();
    world.ask(&whole(&world));
    world.ask(
        &json!({"message": "set_narration", "pull_request": world.id(), "step": 1,
        "text": "A file.", "by": "Claude", "annotations": []}),
    );
    let second = json!({"message": "explain_function", "pull_request": world.id(),
        "function": at("f"), "steps": [], "inputs": [], "route": [at("g")], "by": " "});
    let counts = json!({"pull_request": world.id(), "steps": 0, "inputs": 0, "route": 1});
    assert_eq!(world.ask(&second)["answer"]["explained"], counts);
    let of_g = with(&whole(&world), "function", at("last"));
    let of_g = with(&with(&of_g, "steps", json!([])), "inputs", json!([]));
    let of_g = with(&of_g, "route", json!([at("f")]));
    assert!(world.ask(&of_g)["answer"].is_object());
    let whole = &world.said_of("f")["whole"];
    assert_eq!(whole["steps"], json!([]));
    assert_eq!(whole["by"], json!(null));
    assert_eq!(world.said_of("last")["whole"]["named"], json!([at("f")]));
    let state = world.service.pull_request().unwrap();
    assert_eq!(state.explanations.len(), 2);
    let step = &state.walkthrough.steps()[0];
    assert!(step.understood() && step.narration().is_some());
}

/// Each breaks one thing in what is taken otherwise.
#[test]
fn each_thing_that_is_wrong_is_told_with_its_number_and_nothing_changes() {
    let world = world();
    let good = whole(&world);
    let step = |number| Some(Entry::Step(number));
    let input = |number| Some(Entry::Input(number));
    let route = |place| Some(Entry::Route(place));
    let lines = |count: u32| (1..=count).map(|n| line(n, "x")).collect::<Vec<_>>();
    let inputs = |count: u32| -> Vec<Value> {
        (1..=count)
            .map(|n| json!({"number": n, "name": "x", "holds": "It."}))
            .collect()
    };
    let nothing = with(&with(&good, "steps", json!([])), "inputs", json!([]));
    let nothing = with(&nothing, "route", json!([]));
    let long = |count| json!("ä".repeat(count));
    let of_steps = |value| set(&good, "/steps", value);
    for (message, reason, entry, words) in [
        (
            nothing.clone(),
            Reason::ExplanationEmpty,
            None,
            "there is nothing in it",
        ),
        (
            of_steps(json!(lines(41))),
            Reason::TooManySteps,
            None,
            "it has lines for 41 steps, and 40 is the most",
        ),
        (
            set(&good, "/inputs", json!(inputs(21))),
            Reason::TooManyInputs,
            None,
            "it is about 21 inputs, and 20 is the most",
        ),
        (
            set(&good, "/route", json!(vec![at("g"); 9])),
            Reason::RouteTooLong,
            None,
            "its route has 9 Functions, and 8 is the most",
        ),
        (
            of_steps(json!([line(2, "into"), line(2, "into")])),
            Reason::GivenTwice,
            step(2),
            "step 2: it is there twice",
        ),
        (
            set(&good, "/steps/0/line", json!(" \u{1}")),
            Reason::ExplanationWords,
            step(2),
            "step 2: `line` is empty",
        ),
        (
            set(&good, "/steps/1/ends", long(101)),
            Reason::ExplanationWords,
            step(1),
            "step 1: `ends` has 101 characters, and 100 is the most",
        ),
        (
            set(&good, "/inputs/0/holds", long(61)),
            Reason::ExplanationWords,
            input(2),
            "input 2: `holds` has 61 characters, and 60 is the most",
        ),
        (
            set(&good, "/steps/0/number", json!(u32::MAX)),
            Reason::UnknownNumber,
            step(u32::MAX),
            "step 4294967295: there is no such number",
        ),
        (
            set(&good, "/inputs/0/number", json!(0)),
            Reason::UnknownNumber,
            input(0),
            "input 0: there is no such number",
        ),
        (
            set(&good, "/steps/0/name", json!("inte")),
            Reason::AnotherName,
            step(2),
            "step 2: its name is not the one that was given",
        ),
        (
            set(&good, "/steps/0/ends", json!("It ends.")),
            Reason::NothingEnds,
            step(2),
            "step 2: it has `ends`, and no way of it ends the call",
        ),
        (
            set(&good, "/steps/0/holds", json!("It.")),
            Reason::NothingNamed,
            step(2),
            "step 2: it has `holds`, and its value has no name",
        ),
        (
            of_steps(json!([with(&line(5, "loop"), "calls", at("g"))])),
            Reason::CallsNothing,
            step(5),
            "step 5: it has `calls`, and it calls nothing",
        ),
        (
            of_steps(json!([with(&line(3, "last"), "calls", at("g"))])),
            Reason::CallIsKnown,
            step(3),
            "step 3: it has `calls`, and Orrery knows what it calls",
        ),
        (
            set(&good, "/steps/0/calls", at("onto")),
            Reason::NamesNoFunction,
            step(2),
            "step 2: the Function that `calls` names is not there",
        ),
        (
            set(&good, "/steps/0/calls/path", json!("../a.rs")),
            Reason::NamesNoFunction,
            step(2),
            "step 2: what `calls` names can't be a Function",
        ),
        (
            set(&good, "/route/1", at("h")),
            Reason::NamesNoFunction,
            route(2),
            "place 2 of the route: there is no such Function",
        ),
        (
            set(&good, "/route/0/name", json!("")),
            Reason::NamesNoFunction,
            route(1),
            "place 1 of the route: it can't be a Function",
        ),
        (
            set(&good, "/route/1", at("f")),
            Reason::RouteThroughItself,
            route(2),
            "place 2 of the route: it is the explained Function",
        ),
        (
            set(&good, "/route/1", at("into")),
            Reason::GivenTwice,
            route(2),
            "place 2 of the route: it is in the route already",
        ),
        // Its doc comment has the name, and doesn't count.
        (
            set(&good, "/route", json!([at("g"), at("into")])),
            Reason::NotNamedBefore,
            route(2),
            "place 2 of the route: no Function before it in the route has its name in its text",
        ),
        (
            set(&good, "/route", json!([at("last")])),
            Reason::NotNamedBefore,
            route(2),
            "place 2 of the route: no Function before it in the route has its name in its text",
        ),
        (
            set(&good, "/function", at("h")),
            Reason::UnknownFunction,
            None,
            "neither Commit has a Function with this name in a File at this path",
        ),
        // The Function is looked for before anything is said about the rest.
        (
            set(&nothing, "/function", at("h")),
            Reason::UnknownFunction,
            None,
            "neither Commit has a Function with this name in a File at this path",
        ),
    ] {
        let refusal = world.refused(&bytes(&message));
        let expected = Refusal {
            entry,
            ..Refusal::new(reason, words)
        };
        assert_eq!(refusal, expected, "{message}");
    }
    assert!(world.ask(&good)["answer"]["explained"].is_object());
}

/// Those of the Core pass a foreign field over, so these are types of the socket's own.
#[test]
fn a_field_that_is_missing_or_foreign_at_any_level_makes_it_no_message() {
    let world = world();
    let good = whole(&world);
    for place in [
        "/function",
        "/steps/0",
        "/steps/0/calls",
        "/steps/1",
        "/inputs/0",
        "/route/1",
    ] {
        let part = good.pointer(place).unwrap();
        for field in part.as_object().unwrap().keys() {
            let refusal = world.refused(&bytes(&set(&good, place, without(part, field))));
            assert_eq!(refusal.reason, Reason::NotAMessage, "{place} {field}");
        }
        for field in ["generated", "side", "Name", "hidden"] {
            let more = with(part, field, json!(true));
            let refusal = world.refused(&bytes(&set(&good, place, more)));
            assert_eq!(refusal.reason, Reason::NotAMessage, "{place} {field}");
        }
    }
    for list in ["/steps", "/inputs", "/route"] {
        let refusal = world.refused(&bytes(&set(&good, list, json!(null))));
        assert_eq!(refusal.reason, Reason::NotAMessage, "{list}");
    }
}

#[test]
fn an_entry_is_written_with_its_kind() {
    for (entry, written) in [
        (Entry::Step(7), json!({"step": 7})),
        (Entry::Input(1), json!({"input": 1})),
        (Entry::Route(9), json!({"route": 9})),
    ] {
        assert_eq!(serde_json::to_value(entry).unwrap(), written);
    }
    let world = world();
    let wrong = set(&whole(&world), "/steps/0/name", json!("inte"));
    let refused = json!({"reason": "another_name", "entry": {"step": 2},
        "words": "step 2: its name is not the one that was given"});
    assert_eq!(world.ask(&wrong)["refused"], refused);
}

#[test]
fn one_of_a_function_without_steps_is_refused_with_the_reason() {
    let world = World::change(&[], &[FixtureFile::file("a.rs", "trait T { fn f(); }\n")]);
    let message = with(&whole(&world), "function", at("T::f"));
    let words = "the Function has no body";
    let refusal = world.refused(&bytes(&message));
    assert_eq!(refusal, Refusal::new(Reason::NoSteps, words));
}

/// The base is what the removed Function has its steps, its route and its texts from.
#[test]
fn one_of_a_removed_function_goes_by_the_base() {
    let base = [FixtureFile::file("a.rs", FILE)];
    let head = [FixtureFile::file("b.rs", "fn other() {}\n")];
    let world = World::change(&base, &head);
    assert!(world.ask(&whole(&world))["answer"]["explained"].is_object());
    assert_eq!(world.said_of("f")["whole"]["route"], json!([1, 2]));
}

/// Each File has a `g`, and only that of `c.rs` has the name of the next one in its text.
#[test]
fn what_it_names_can_stand_in_other_files_and_is_read_there() {
    let world = World::change(
        &[],
        &[
            FixtureFile::file("a.rs", FILE),
            FixtureFile::file("b.rs", "fn first() {\n    f(1, 2)\n}\nfn g() {}\n"),
            FixtureFile::file("c.rs", "\n\n\nfn g() {\n    first();\n}\n"),
        ],
    );
    let there = |path: &str, name: &str| json!({"path": path, "name": name});
    let good = set(&whole(&world), "/steps/0/calls", there("b.rs", "g"));
    let route = |start: &str| {
        set(
            &good,
            "/route",
            json!([there(start, "g"), there("b.rs", "first")]),
        )
    };
    for start in ["a.rs", "b.rs"] {
        let refusal = world.refused(&bytes(&route(start)));
        assert_eq!(refusal.reason, Reason::NotNamedBefore, "{start}");
        assert_eq!(refusal.entry, Some(Entry::Route(2)));
    }
    assert!(world.ask(&route("c.rs"))["answer"].is_object());
    let whole = &world.said_of("f")["whole"];
    let named = json!([
        there("b.rs", "g"),
        there("c.rs", "g"),
        there("b.rs", "first")
    ]);
    assert_eq!(whole["named"], named);
    assert_eq!(whole["route"], json!([2, 3]));
    // One of a File that has none of that name is none.
    let refusal = world.refused(&bytes(&set(
        &good,
        "/steps/0/calls",
        there("c.rs", "first"),
    )));
    assert_eq!(refusal.reason, Reason::NamesNoFunction);
}

/// It is prose, and can say anything.
#[test]
fn a_name_in_the_doc_comment_above_a_signature_does_not_count() {
    let text = |g: &str| format!("function f(a) {{\n  a.go();\n}}\n{g}  b,\n) {{\n  b.go();\n}}\n");
    for (g, is_taken) in [
        ("/** Calls f. */\nfunction g(\n", false),
        ("/** Calls it. */\nfunction g(\n  c = f(1),\n", true),
    ] {
        let world = World::change(&[], &[FixtureFile::file("a.ts", text(g))]);
        let there = |name: &str| json!({"path": "a.ts", "name": name});
        let message = json!({"message": "explain_function", "pull_request": world.id(),
            "function": there("f"), "steps": [], "inputs": [], "route": [there("g")],
            "by": "Claude"});
        if is_taken {
            assert!(world.ask(&message)["answer"].is_object(), "{g}");
        } else {
            let refusal = world.refused(&bytes(&message));
            assert_eq!(refusal.reason, Reason::NotNamedBefore, "{g}");
            assert_eq!(refusal.entry, Some(Entry::Route(2)));
        }
    }
}

/// The text of a Function starts with its signature, which can stand on several lines and have a
/// call in it. Bytes that are no text are none of its name.
#[test]
fn a_name_in_a_signature_and_one_beside_bytes_that_are_no_text_count() {
    let odd = b"function h() {\n  return '\xff\xfe' + f();\n}\n".to_vec();
    let world = World::change(
        &[],
        &[
            FixtureFile::file("a.ts", "function f() {\n  return 1;\n}\n"),
            FixtureFile::file("b.ts", "function g(a = f(),\n  b = 1) {\n  return 1;\n}\n"),
            FixtureFile::file("c.ts", odd),
        ],
    );
    for (path, name) in [("b.ts", "g"), ("c.ts", "h")] {
        let message = json!({"message": "explain_function", "pull_request": world.id(),
            "function": {"path": "a.ts", "name": "f"}, "steps": [], "inputs": [],
            "route": [{"path": path, "name": name}], "by": "Claude"});
        let answer = world.ask(&message);
        assert_eq!(answer["answer"]["explained"]["route"], 1, "{answer}");
    }
}

#[test]
fn it_takes_the_place_of_one_that_cannot_be_read_any_more() {
    let world = world();
    world.ask(&whole(&world));
    let data = DataFolder::at(&world.folder.0).unwrap();
    let files = data.of_repository(world.repository.folder()).unwrap();
    let sqlite = rusqlite::Connection::open(files.join("state.sqlite")).unwrap();
    let sql = "UPDATE explanations SET explanation = 'x'";
    assert_eq!(sqlite.execute(sql, []).unwrap(), 1);
    drop(sqlite);
    let world = world.opened();
    assert_eq!(world.said_of("f"), "unreadable");
    assert!(world.ask(&whole(&world))["answer"].is_object());
    assert!(world.said_of("f")["whole"].is_object());
    let after = world.opened();
    assert!(after.said_of("f")["whole"].is_object());
}

/// The numbers are those of the head, and it is stored for the place that the Function has there.
#[test]
fn one_of_a_function_whose_file_was_renamed_goes_by_the_head() {
    let old = FILE.replace("    b.into(kept);\n", "");
    let base = [FixtureFile::file("old.rs", old)];
    let world = World::change(&base, &[FixtureFile::file("a.rs", FILE)]);
    let of_old = |place: &str| {
        let there = json!({"path": "old.rs", "name": "into"});
        world.refused(&bytes(&set(&whole(&world), place, there)))
    };
    assert_eq!(of_old("/function").reason, Reason::UnknownFunction);
    assert_eq!(of_old("/steps/0/calls").entry, Some(Entry::Step(2)));
    assert_eq!(of_old("/route/0").entry, Some(Entry::Route(1)));
    assert!(world.ask(&whole(&world))["answer"]["explained"].is_object());
    assert_eq!(world.said_of("f")["whole"]["steps"][0]["number"], 2);
}

/// Its old one, which is gone, has another call in the place of the first.
#[test]
fn one_of_a_moved_function_goes_by_the_file_that_it_is_in_now() {
    let (before, after) = FILE.split_at(FILE.find("/// Not").unwrap());
    let moved = before.replace("b.into(kept)", "b.onto(kept)");
    let base = [FixtureFile::file("old.rs", format!("{moved}{after}"))];
    let head = [
        FixtureFile::file("old.rs", after),
        FixtureFile::file("a.rs", format!("{before}fn g() {{ f(1, 2); }}\n")),
    ];
    let world = World::change(&base, &head);
    let message = set(&whole(&world), "/steps/0/calls", at("g"));
    let message = set(&message, "/route", json!([at("g")]));
    assert!(world.ask(&message)["answer"]["explained"].is_object());
    let whole = &world.said_of("f")["whole"];
    assert_eq!(whole["named"], json!([at("g")]));
    assert_eq!(whole["steps"][0]["calls"], 1);
}

#[test]
fn it_is_only_taken_for_the_pull_request_that_is_open() {
    let world = world();
    let head = world.id.head.as_str();
    let other = json!({"base": head, "head": head});
    let foreign = with(&whole(&world), "pull_request", other);
    let refusal = world.refused(&bytes(&foreign));
    let words = "that Pull request is not the open one";
    assert_eq!(refusal, Refusal::new(Reason::NotTheOpenOne, words));
    // That comes before what else is wrong.
    let refusal = world.refused(&bytes(&with(&foreign, "function", at("h"))));
    assert_eq!(refusal, Refusal::new(Reason::NotTheOpenOne, words));
    let message = whole(&world);
    world
        .service
        .open_repository(world.repository.folder())
        .unwrap();
    let refusal = world.refused(&bytes(&message));
    assert_eq!(
        refusal,
        Refusal::new(Reason::NothingOpen, "no Pull request is open")
    );
}

#[test]
fn one_that_cannot_be_stored_is_refused_and_not_shown() {
    let world = world();
    let data = DataFolder::at(&world.folder.0).unwrap();
    let files = data.of_repository(world.repository.folder()).unwrap();
    fs::rename(files.join("state.sqlite"), files.join("aside")).unwrap();
    let Reply::Refused(refusal) = reply_to(&world.service, &bytes(&whole(&world))) else {
        panic!("it was taken");
    };
    assert_eq!(refusal.reason, Reason::NotKept);
    assert_eq!(world.said_of("f"), "none");
    assert_eq!(world.told.load(Ordering::SeqCst), 2);
}

/// Its Pull request was opened without the file, so there is nowhere to put it.
#[test]
fn with_a_state_file_of_a_newer_orrery_it_is_refused_and_the_file_stays_as_it_was() {
    let world = world();
    let data = DataFolder::at(&world.folder.0).unwrap();
    let files = data.of_repository(world.repository.folder()).unwrap();
    let file = files.join("state.sqlite");
    let mut newer = fs::read(&file).unwrap();
    // Where SQLite keeps the version that its user gives.
    newer[60..64].copy_from_slice(&99_u32.to_be_bytes());
    fs::write(&file, &newer).unwrap();
    world.service.open_pull_request(&world.id.head).unwrap();
    let Reply::Refused(refusal) = reply_to(&world.service, &bytes(&whole(&world))) else {
        panic!("it was taken");
    };
    assert_eq!(refusal.reason, Reason::NotKept);
    assert_eq!(refusal.entry, None);
    assert_eq!(world.said_of("f"), "none");
    assert!(fs::read(&file).unwrap() == newer);
}

mod limits {
    use super::*;

    /// 40 steps that can have every text, and 20 inputs. Each name is as long as it is given back,
    /// in letters of four bytes.
    fn largest() -> (World, Value) {
        let letter = |n: usize| format!("{}{n:02}", "𠀀".repeat(98));
        let inputs: Vec<_> = (0..20).map(letter).collect();
        let steps: String = (0..40)
            .map(|n| format!("let v = if {} {{ return; }} else {{ 1 }};\n", letter(n)))
            .collect();
        let text = format!("fn f({}: u8) {{\n{steps}}}\n", inputs.join(": u8, "));
        let world = World::change(&[], &[FixtureFile::file("a.rs", text)]);
        let text = |count: usize| format!("{}x", "\u{1}".repeat(count - 1));
        let steps: Vec<_> = (0..40)
            .map(|n| {
                json!({"number": n + 1, "name": letter(n), "line": text(160), "ends": text(100),
                    "holds": text(60), "calls": null})
            })
            .collect();
        let inputs: Vec<_> = (0..20)
            .map(|n| json!({"number": n + 1, "name": letter(n), "holds": text(60)}))
            .collect();
        let message = json!({"message": "explain_function", "pull_request": world.id(),
            "function": at("f"), "steps": steps, "inputs": inputs, "route": [],
            "by": "\u{1}".repeat(99) + "x"});
        (world, message)
    }

    #[test]
    fn one_with_every_text_at_its_limit_fits_on_a_line() {
        let (world, message) = largest();
        let line = message.to_string();
        assert!(
            (110_000..=LINE_LIMIT).contains(&line.len()),
            "{}",
            line.len()
        );
        let _serving = world.serve();
        let mut client = world.connect();
        client.send(format!("{line}\n").as_bytes());
        let answer = client.answer();
        assert_eq!(answer["answer"]["explained"]["steps"], 40, "{answer}");
        assert_eq!(answer["answer"]["explained"]["inputs"], 20);
        // And in characters of four bytes.
        let line = line.replace("\\u0001", "\u{1f4da}");
        assert!(line.len() <= LINE_LIMIT);
        client.send(format!("{line}\n").as_bytes());
        assert_eq!(client.answer()["answer"]["explained"]["steps"], 40);
        let said = &world.said_of("f")["whole"];
        assert_eq!(said["steps"][39]["line"], "\u{1f4da}".repeat(159) + "x");
    }

    #[test]
    fn one_in_emoji_written_as_two_escapes_each_is_too_long_and_changes_nothing() {
        let (world, message) = largest();
        let line = message.to_string().replace("\\u0001", "\\ud83d\\udcda");
        assert!(line.len() > LINE_LIMIT);
        let _serving = world.serve();
        let mut client = world.connect();
        client.send(format!("{line}\n").as_bytes());
        assert_eq!(client.reason(), "line_too_long");
        assert_eq!(world.said_of("f"), "none");
    }

    /// A path has no limit of its own.
    #[test]
    fn a_path_can_be_as_long_as_the_line_allows() {
        let world = world();
        let _serving = world.serve();
        let mut client = world.connect();
        for (letters, reason) in [(120_000, "names_no_function"), (132_000, "line_too_long")] {
            let there = json!({"path": "a".repeat(letters), "name": "g"});
            let message = set(&whole(&world), "/route/0", there);
            client.send(format!("{message}\n").as_bytes());
            assert_eq!(client.reason(), reason);
        }
        assert_eq!(world.said_of("f"), "none");
    }
}

mod security {
    use super::*;
    use std::sync::atomic::AtomicBool;

    /// Neither is the File on the disk looked for, nor one that Orrery didn't read.
    #[test]
    fn given_a_path_that_leads_out_or_to_a_file_that_was_never_read_then_no_file_is_opened() {
        let world = World::change(
            &[],
            &[
                FixtureFile::file("a.rs", FILE),
                FixtureFile::file("notes.md", "fn g() {}\n"),
            ],
        );
        world.said_of("f");
        let checkout = world.repository.folder();
        fs::write(checkout.join("left.rs"), "fn g() {}\n").unwrap();
        // Whatever is opened now fails, and would be told as `failed`.
        fs::rename(checkout.join(".git"), checkout.join("git")).unwrap();
        let ask = |message: Value| match reply_to(&world.service, &bytes(&message)) {
            Reply::Refused(refusal) => refusal.reason,
            Reply::Answer(answer) => panic!("{answer:?}"),
        };
        let good = whole(&world);
        assert_eq!(ask(good.clone()), Reason::Failed);
        // This one wasn't read before.
        assert_eq!(ask(set(&good, "/function", at("last"))), Reason::Failed);
        let absolute = checkout.join("left.rs");
        for path in [
            "left.rs",
            "notes.md",
            "../left.rs",
            "x/../a.rs",
            "/etc/passwd",
            "",
            "a.rs\0",
            absolute.to_str().unwrap(),
        ] {
            let there = json!({"path": path, "name": "g"});
            for place in ["/steps/0/calls", "/route/0"] {
                let given = ask(set(&good, place, there.clone()));
                assert_eq!(given, Reason::NamesNoFunction, "{path} {place}");
            }
        }
        fs::rename(checkout.join("git"), checkout.join(".git")).unwrap();
        fs::remove_file(absolute).unwrap();
        assert!(world.ask(&good)["answer"].is_object());
    }

    /// No refusal of one has a text of it, and neither has the log.
    #[test]
    fn given_one_full_of_secrets_when_it_is_refused_or_taken_then_neither_answer_nor_log_has_any() {
        listen();
        let world = world();
        world.said_of("f");
        let start = lines().len();
        let good = whole(&world);
        let secret = json!("unheard");
        for place in [
            "/function/path",
            "/function/name",
            "/steps/0/name",
            "/steps/0/ends",
            "/steps/0/holds",
            "/steps/0/calls/path",
            "/steps/0/calls/name",
            "/inputs/0/name",
            "/route/0/path",
            "/route/1/name",
        ] {
            let refusal = world.refused(&bytes(&set(&good, place, secret.clone())));
            let written = serde_json::to_string(&refusal).unwrap();
            assert!(!written.contains("unheard"), "{written}");
        }
        for place in ["/steps/0/line", "/inputs/0/holds", "/by"] {
            let answer = world.ask(&set(&good, place, secret.clone()));
            assert!(answer["answer"].is_object(), "{answer}");
            assert!(!answer.to_string().contains("unheard"));
        }
        let lines = lines().split_off(start);
        assert!(lines.iter().any(|line| line.contains("explain_function")));
        for line in lines {
            assert!(!line.contains("unheard"), "{line}");
        }
    }

    /// The window calls the same service, on a thread of its own.
    #[test]
    fn given_a_program_that_never_stops_then_your_marks_are_taken_and_200_functions_have_one() {
        let mut text = String::from(FILE);
        for n in 0..210 {
            text.push_str(&format!("fn n{n}(a: u8) {{ a.go(); }}\n"));
        }
        let world = World::change(&[], &[FixtureFile::file("a.rs", text)]);
        let id = world.id();
        let of = |n: usize| {
            json!({"message": "explain_function", "pull_request": id,
                "function": at(&format!("n{n}")), "steps": [line(1, "go")], "inputs": [],
                "route": [], "by": "Claude"})
        };
        let done = AtomicBool::new(false);
        let refused = AtomicUsize::new(0);
        thread::scope(|scope| {
            for start in 0..3 {
                let (service, of) = (&world.service, &of);
                let (done, refused) = (&done, &refused);
                scope.spawn(move || {
                    let mut at = start;
                    while !done.load(Ordering::SeqCst) || at < 420 {
                        match reply_to(service, &bytes(&of(at % 210))) {
                            Reply::Answer(_) => {}
                            Reply::Refused(refusal) => {
                                assert_eq!(refusal.reason, Reason::TooManyExplanations);
                                refused.fetch_add(1, Ordering::SeqCst);
                            }
                        }
                        at += 3;
                    }
                });
            }
            for turn in 0..40 {
                let since = Instant::now();
                let mark = if turn % 2 == 0 {
                    Command::SetUnderstood(step(1))
                } else {
                    Command::ClearUnderstood(step(1))
                };
                world.service.walk(&world.id, mark).unwrap();
                world.service.inside(&on_map("last")).unwrap();
                let took = since.elapsed();
                assert!(took < Duration::from_secs(5), "{took:?}");
                let state = world.service.pull_request().unwrap();
                let understood = state.walkthrough.steps()[0].understood();
                assert_eq!(understood, turn % 2 == 0);
                assert!(state.explanations.len() <= 200);
            }
            done.store(true, Ordering::SeqCst);
        });
        assert!(refused.load(Ordering::SeqCst) > 0);
        let state = world.service.pull_request().unwrap();
        assert_eq!(state.explanations.len(), 200);
        let words = "200 Functions of the Pull request have an explanation, and that is the most";
        let one_more = world.refused(&bytes(&whole(&world)));
        assert_eq!(one_more, Refusal::new(Reason::TooManyExplanations, words));
        let kept = world.restarted().pull_request().unwrap();
        assert_eq!(kept.explanations, state.explanations);
        let there = state.explanations.keys().next().unwrap().name.to_string();
        let number = there[1..].parse().unwrap();
        assert!(world.ask(&of(number))["answer"].is_object());
    }

    fn on_map(name: &str) -> service::map::BlockId {
        service::map::BlockId::function(
            &RepoPath::new("a.rs").unwrap(),
            &QualifiedName::new(name).unwrap(),
        )
    }
}
