//! `function_steps` with `null` is about the Function whose map is open in the window (D-211).

use super::*;
use service::map::BlockId;

const NONE_OPEN: &str = "the map of no Function is open in the window";

fn open_one() -> Value {
    json!({"message": "function_steps", "function": null})
}

fn asking(path: &str, name: &str) -> Value {
    json!({"message": "function_steps", "function": {"path": path, "name": name}})
}

fn on_map(path: &str, name: &str) -> BlockId {
    let (path, name) = (RepoPath::new(path), QualifiedName::new(name));
    BlockId::function(&path.unwrap(), &name.unwrap())
}

impl World {
    /// The window opens the map of the Function that is there under this path and name.
    fn open_map(&self, path: &str, name: &str) {
        let function = on_map(path, name);
        self.service.show_map(Some((&self.id, &function)));
    }

    fn assert_no_map(&self, when: &str) {
        let refusal = self.refused(&bytes(&open_one()));
        assert_eq!(
            refusal,
            Refusal::new(Reason::NoOpenMap, NONE_OPEN),
            "{when}"
        );
    }

    fn assert_map_is_of(&self, path: &str, name: &str) {
        let answer = self.ask(&open_one());
        assert!(answer["answer"]["function_steps"]["function"].is_object());
        assert_eq!(answer, self.ask(&asking(path, name)), "{path} {name}");
    }
}

fn of(text: &str) -> World {
    World::change(&[], &[FixtureFile::file("a.rs", text)])
}

#[test]
fn it_is_the_one_that_was_opened_last_with_its_path_and_its_name() {
    let world = of("fn f() { g(); }\nfn g() {}\n");
    world.assert_no_map("at first");
    let told = world.told.load(Ordering::SeqCst);
    for name in ["f", "g"] {
        world.open_map("a.rs", name);
        world.assert_map_is_of("a.rs", name);
        let answer = &world.ask(&open_one())["answer"]["function_steps"];
        assert_eq!(answer["function"], json!({"path": "a.rs", "name": name}));
    }
    world.service.show_map(None);
    world.assert_no_map("after it was closed");
    // The window needs no state for what it said itself.
    assert_eq!(world.told.load(Ordering::SeqCst), told);
}

/// After a start you are at no map, whatever was open when Orrery ended.
#[test]
fn it_is_not_kept_for_the_next_start() {
    let world = of("fn f() {}\n");
    world.open_map("a.rs", "f");
    let service = Service::new(DataFolder::at(&world.folder.0).unwrap(), || ());
    service.open_repository(world.repository.folder()).unwrap();
    service.open_pull_request(&world.id.head).unwrap();
    let refused = Reply::Refused(Refusal::new(Reason::NoOpenMap, NONE_OPEN));
    assert_eq!(reply_to(&service, &bytes(&open_one())), refused);
    world.assert_map_is_of("a.rs", "f");
}

/// The name on the map isn't always the one that an explanation goes by.
#[test]
fn a_function_that_is_gone_or_was_renamed_or_moved_has_the_path_and_name_to_ask_for() {
    let many: String = (0..20).map(|n| format!("    step{n}();\n")).collect();
    let was = format!("fn was() {{\n{many}}}\n");
    let gone = "fn gone() { a(); }\n";
    let base = [
        FixtureFile::file("old.rs", format!("{gone}{was}fn stays() {{}}\n")),
        FixtureFile::file("dead.rs", "fn dead() { b(); }\n"),
    ];
    let moved = format!("fn moved() {{\n{many}}}\n");
    let head = [FixtureFile::file(
        "new.rs",
        format!("fn was() {{ moved(); }}\n{moved}fn stays() {{}}\n"),
    )];
    let world = World::change(&base, &head);
    for (on_map, path, name) in [
        ("new.rs", "old.rs", "gone"),
        ("new.rs", "new.rs", "was"),
        ("new.rs", "new.rs", "moved"),
        ("dead.rs", "dead.rs", "dead"),
    ] {
        world.open_map(on_map, name);
        world.assert_map_is_of(path, name);
        let answer = &world.ask(&open_one())["answer"]["function_steps"];
        assert_eq!(answer["function"], json!({"path": path, "name": name}));
    }
}

/// `null` is asked for on purpose, and a field that was forgotten isn't.
#[test]
fn a_message_that_leaves_the_function_out_or_explains_the_open_one_is_none() {
    let world = of("fn f() { g(); }\n");
    world.open_map("a.rs", "f");
    let explaining = json!({"message": "explain_function", "pull_request": world.id(),
        "function": null, "steps": [{"number": 1, "name": "g", "line": "It.", "ends": null,
        "holds": null, "calls": null}], "inputs": [], "route": [], "by": "Claude"});
    for message in [without(&open_one(), "function"), explaining.clone()] {
        let refusal = world.refused(&bytes(&message));
        assert_eq!(refusal.reason, Reason::NotAMessage, "{message}");
    }
    let named = with(
        &explaining,
        "function",
        json!({"path": "a.rs", "name": "f"}),
    );
    assert!(world.ask(&named)["answer"]["explained"].is_object());
}

mod security {
    use super::*;

    #[test]
    fn given_a_program_that_sends_anything_then_which_map_is_open_does_not_change() {
        let world = World::new();
        world.open_map(LOANS, "fee");
        world.assert_map_is_of(LOANS, "fee");
        let function = json!({"path": LOANS, "name": "fee"});
        let mut lines = world.each_message().to_vec();
        for name in ["show_map", "open_map", "close_map", "map"] {
            lines.push(json!({"message": name}));
            lines.push(json!({"message": name, "function": null}));
            lines.push(json!({"message": name, "function": function}));
        }
        for field in ["map", "open_map", "show"] {
            lines.push(with(&open_one(), field, json!(null)));
            lines.push(with(&open_one(), field, function.clone()));
        }
        for line in lines {
            world.ask(&line);
            world.assert_map_is_of(LOANS, "fee");
        }
    }

    #[test]
    fn given_an_open_map_when_another_pull_request_is_opened_then_nothing_of_the_first_is_given() {
        let mut repository = Fixture::new().unwrap();
        let file = |text| [FixtureFile::file("a.rs", text)];
        let base = repository.commit(&[], "base", &[]).unwrap();
        let text = "fn f() {}\n";
        let head = repository.commit(&[&base], "head", &file(text)).unwrap();
        // One on the first and one beside it. Both have the Function.
        let more = file("fn f() { g(); }\n");
        let next = repository.commit(&[&head], "next", &more).unwrap();
        let beside = repository.commit(&[&base], "beside", &more).unwrap();
        let first = PullRequestId { base, head };
        let world = World::of(repository, first).opened();
        world.open_map("a.rs", "f");
        for other in [&next, &beside] {
            world.service.open_pull_request(other).unwrap();
            let refusal = world.ask(&open_one());
            assert_eq!(refusal["refused"]["reason"], "no_open_map", "{other}");
            // The first again is the one that you saw last.
            world.service.open_pull_request(&world.id.head).unwrap();
            world.assert_map_is_of("a.rs", "f");
        }
        let checkout = world.repository.folder();
        world.service.open_repository(checkout).unwrap();
        let refusal = world.ask(&open_one());
        assert_eq!(refusal["refused"]["reason"], "nothing_open");
    }

    /// The window never opens such a one, and if it does its path is told to nobody.
    #[test]
    fn given_the_map_of_what_no_commit_has_then_it_is_refused_in_words_of_ours() {
        let world = of("fn f() {}\n");
        let checkout = world.repository.folder();
        fs::write(checkout.join("left.rs"), "fn secret() {}\n").unwrap();
        world.open_map("left.rs", "secret");
        let words = "neither Commit has a Function with this name in a File at this path";
        let expected = Refusal::new(Reason::UnknownFunction, words);
        assert_eq!(world.refused(&bytes(&open_one())), expected);
        let folder = BlockId::system();
        world.service.show_map(Some((&world.id, &folder)));
        assert_eq!(world.refused(&bytes(&open_one())), expected);
    }
}
