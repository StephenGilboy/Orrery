//! The steps of a Function go over the socket, with the numbers that an explanation has to give
//! (D-210).

use std::fmt::Write as _;

use super::*;

const SAVE: &str = "\
struct Row;
fn save(row: &Row, id: u32) -> Result<u32, String> {
    if row.old() {
        return Err(late(id));
    }
    let kept = rows(id).iter().filter(|one| one.fits(row)).count();
    for at in 0..kept {
        match look(at)? {
            Some(_) => continue,
            None => put(row),
        }
    }
    Ok(done(kept))
}
fn late(id: u32) -> String { id.to_string() }
";

fn asking(path: &str, name: &str) -> Value {
    json!({"message": "function_steps", "function": {"path": path, "name": name}})
}

fn whole(text: &str) -> Value {
    cut(text, 0)
}

fn cut(text: &str, left_out: usize) -> Value {
    json!({"text": text, "left_out": left_out})
}

/// A step that does something to a value on one line of the first level, and has nothing else.
fn action(number: u32, name: &str, line: u32) -> Value {
    json!({"number": number, "within": null, "does": "action", "name": whole(name), "first": line,
        "last": line, "bound_to": null, "may_leave": null, "uses": [], "uses_left_out": 0,
        "calls": "not_known", "ways": [], "ways_left_out": 0})
}

/// The step with these fields in the place of its own.
fn having(step: &Value, fields: Value) -> Value {
    let mut step = step.clone();
    for (field, value) in fields.as_object().unwrap() {
        assert!(step.get(field).is_some(), "{field}");
        step[field] = value.clone();
    }
    step
}

/// One new File with this name and text, in an open Pull request.
fn file(path: &str, text: &str) -> World {
    World::change(&[], &[FixtureFile::file(path, text)])
}

impl World {
    fn function(&self, path: &str, name: &str) -> Value {
        let answer = self.ask(&asking(path, name));
        let answer = &answer["answer"]["function_steps"];
        assert_eq!(answer["pull_request"], self.id(), "{path} {name}");
        assert_eq!(answer.as_object().unwrap().len(), 5);
        answer.clone()
    }

    /// What is in one that can be opened.
    fn inside_of(&self, path: &str, name: &str) -> Value {
        let answer = self.function(path, name);
        assert!(answer["inside"]["opened"].is_object(), "{answer}");
        answer["inside"]["opened"].clone()
    }

    fn steps(&self, path: &str, name: &str) -> Vec<Value> {
        let opened = self.inside_of(path, name);
        opened["steps"].as_array().unwrap().clone()
    }
}

/// What each step is called and what it uses, by number.
fn names(steps: &[Value]) -> Vec<(u64, &str)> {
    let names = steps.iter().map(|step| {
        let name = step["name"]["text"].as_str().unwrap();
        (step["number"].as_u64().unwrap(), name)
    });
    names.collect()
}

#[test]
fn each_step_has_its_number_place_name_lines_uses_ways_and_what_it_calls() {
    let world = file("a.rs", SAVE);
    let answer = world.function("a.rs", "save");
    assert_eq!(answer["function"], json!({"path": "a.rs", "name": "save"}));
    assert_eq!(answer["side"], "head");
    let opened = &answer["inside"]["opened"];
    let inputs = json!([
        {"number": 1, "name": whole("row"), "written_type": whole("&Row")},
        {"number": 2, "name": whole("id"), "written_type": whole("u32")},
    ]);
    assert_eq!(opened["inputs"], inputs);
    assert_eq!(opened["gives"], whole("Result<u32, String>"));
    let way = |answer: &str, leaves: Value| json!({"answer": whole(answer), "leaves": leaves});
    let expected = [
        having(
            &action(1, "row.old()", 3),
            json!({"does": "decision", "uses": [{"input": 1}],
                "ways": [way("yes", json!("call")), way("no", json!(null))]}),
        ),
        having(
            &action(2, "late", 4),
            json!({"within": {"step": 1, "way": 1}, "uses": [{"input": 2}],
                "calls": {"in_this_file": "late"}}),
        ),
        having(&action(3, "rows", 6), json!({"uses": [{"input": 2}]})),
        having(
            &action(4, "filter", 6),
            json!({"does": "filter", "uses": [{"input": 1}, {"step": 3}]}),
        ),
        having(
            &action(5, "fits", 6),
            json!({"within": {"step": 4, "way": null}, "uses": [{"input": 1}, {"step": 4}]}),
        ),
        having(
            &action(6, "count", 6),
            json!({"does": "reduce", "bound_to": whole("kept"), "uses": [{"step": 4}]}),
        ),
        having(
            &action(7, "for at in 0..kept", 7),
            json!({"does": "loop", "calls": null, "uses": [{"step": 6}]}),
        ),
        having(
            &action(8, "look(at)?", 8),
            json!({"within": {"step": 7, "way": null}, "does": "decision", "may_leave": "call",
                "uses": [{"step": 7}],
                "ways": [way("Some(_)", json!("round")), way("None", json!(null))]}),
        ),
        having(
            &action(9, "put", 10),
            json!({"within": {"step": 8, "way": 2}, "uses": [{"input": 1}]}),
        ),
        having(&action(10, "done", 13), json!({"uses": [{"step": 6}]})),
    ];
    let steps = opened["steps"].as_array().unwrap();
    assert_eq!(steps.len(), expected.len());
    for (step, expected) in steps.iter().zip(expected) {
        assert_eq!(*step, expected);
    }
}

#[test]
fn every_place_that_a_step_leaves_to_and_that_a_call_leads_to_has_a_word() {
    let text = "\
import { far } from './far';
function near() { return 1; }
function f(all) {
  const own = () => near();
  own();
  far();
  odd();
  all.map((one) => { if (one) { return near(); } return far(); });
  out: {
    if (all) { break out; }
  }
  while (all) {
    if (near()) { break; }
  }
  switch (all) {
    case 1: if (all) { break; } near();
    default: far();
  }
  try {
    if (all) { throw odd(); }
  } catch (error) { far(); }
}
";
    let steps = file("a.ts", text).steps("a.ts", "f");
    let all = |field: &str| -> Vec<String> {
        let mut all: Vec<_> = steps.iter().map(|step| step[field].to_string()).collect();
        all.sort();
        all.dedup();
        all
    };
    let calls = [
        "\"imported\"",
        "\"in_this_function\"",
        "\"not_known\"",
        "null",
        "{\"in_this_file\":\"near\"}",
    ];
    assert_eq!(all("calls"), calls);
    let does = ["\"action\"", "\"decision\"", "\"list_call\"", "\"loop\""];
    assert_eq!(all("does"), does);
    let ways = steps
        .iter()
        .flat_map(|step| step["ways"].as_array().unwrap());
    let mut leaves: Vec<_> = ways.map(|way| way["leaves"].to_string()).collect();
    leaves.sort();
    leaves.dedup();
    let expected = [
        "\"block\"",
        "\"callback\"",
        "\"catch\"",
        "\"loop\"",
        "\"switch\"",
        "null",
    ];
    assert_eq!(leaves, expected);
}

#[test]
fn a_step_over_several_lines_has_its_first_and_its_last() {
    let world = file("a.rs", "fn f(a: u8) {\n    keep(\n        a,\n    );\n}\n");
    let expected = having(
        &action(1, "keep", 2),
        json!({"last": 4, "uses": [{"input": 1}]}),
    );
    assert_eq!(world.steps("a.rs", "f"), [expected]);
}

/// The empty state: lists without anything, and nothing that has to be guessed.
#[test]
fn a_function_without_inputs_and_steps_has_empty_lists() {
    let world = file("a.rs", "fn f() {}\n");
    let expected = json!({"inputs": [], "inputs_left_out": 0, "gives": null, "steps": []});
    assert_eq!(world.inside_of("a.rs", "f"), expected);
}

/// What the state file has of explanations is given with the steps.
mod explained {
    use super::*;
    use core_rules::walk::FunctionExplanation;
    use service::api::inside::Explaining;

    const TWO: &str = "\
fn f(a: u8, b: u8) -> u8 {
    let kept = if a > 3 { return 0; } else { a };
    b.into(kept)
}
fn g() { f(1, 2); }
fn into() { g(); }
";

    /// All that one can say of `f`.
    fn said() -> Value {
        json!({
            "function": {"path": "a.rs", "name": "f"}, "side": "head",
            "steps": [
                {"number": 2, "name": "into", "line": "Adds it.", "ends": null, "holds": null,
                    "calls": {"path": "a.rs", "name": "into"}},
                {"number": 1, "name": "a > 3", "line": "Keeps it.", "ends": "It is full.",
                    "holds": "What is kept.", "calls": null},
            ],
            "inputs": [{"number": 2, "name": "b", "holds": "A \"book\"."}],
            "route": [{"path": "a.rs", "name": "into"}, {"path": "a.rs", "name": "g"}],
            "by": "Claude", "generated": true,
        })
    }

    fn one(explanation: Value) -> FunctionExplanation {
        serde_json::from_value(explanation).unwrap()
    }

    impl World {
        fn data(&self) -> PathBuf {
            let data = DataFolder::at(&self.folder.0).unwrap();
            data.of_repository(self.repository.folder()).unwrap()
        }

        /// Puts these into the state file, as an Orrery before this one did, and opens anew.
        fn with_kept(self, all: &[FunctionExplanation]) -> Self {
            let mut state = State::open(&self.data(), self.repository.folder())
                .unwrap()
                .state;
            for one in all {
                state.keep_explanation(&self.id, one).unwrap();
            }
            self.opened()
        }

        fn explanation(&self, path: &str, name: &str) -> Value {
            self.function(path, name)["explanation"].clone()
        }
    }

    #[test]
    fn all_that_it_says_comes_by_number_and_each_function_that_it_names_once() {
        let world = file("a.rs", TWO);
        assert_eq!(world.explanation("a.rs", "f"), "none");
        let world = world.with_kept(&[one(said())]);
        let expected = json!({"whole": {
            "steps": [
                {"number": 2, "line": "Adds it.", "ends": null, "holds": null, "calls": 1},
                {"number": 1, "line": "Keeps it.", "ends": "It is full.",
                    "holds": "What is kept.", "calls": null},
            ],
            "inputs": [{"number": 2, "holds": "A \"book\"."}],
            "route": [1, 2],
            "named": [{"path": "a.rs", "name": "into"}, {"path": "a.rs", "name": "g"}],
            "by": "Claude", "generated": true,
        }});
        assert_eq!(world.explanation("a.rs", "f"), expected);
        // The steps are as they were, and nothing is said of another Function.
        assert_eq!(world.steps("a.rs", "f").len(), 2);
        assert_eq!(world.explanation("a.rs", "g"), "none");
    }

    /// Claude says something of a Step and then asks for the steps of a Function.
    #[test]
    fn it_is_the_same_after_each_command_and_for_the_window() {
        let world = file("a.rs", TWO).with_kept(&[one(said())]);
        let before = world.explanation("a.rs", "f");
        assert!(before["whole"].is_object());
        let id = world.id();
        for command in [
            json!({"message": "set_narration", "pull_request": id, "step": 1, "text": "A file.",
                "by": "Claude", "annotations": []}),
            json!({"message": "move_marker", "pull_request": id, "step": 1}),
        ] {
            assert!(world.ask(&command)["answer"].is_object(), "{command}");
            assert_eq!(world.explanation("a.rs", "f"), before, "{command}");
        }
        let f = serde_json::from_value::<NamedFunction>(json!({"path": "a.rs", "name": "f"}));
        let steps = world.service.steps_of(&f.unwrap().into()).unwrap();
        let state = world.service.pull_request().unwrap();
        let shown = state.explanation_of(&steps.explained().unwrap());
        assert_eq!(shown, Explaining::Fits(Arc::new(one(said()))));
        assert_eq!(shown, steps.explanation);
    }

    #[test]
    fn one_whose_place_is_gone_is_told_as_that_with_none_of_its_lines() {
        let with = |place: &str, value: Value| {
            let mut changed = said();
            *changed.pointer_mut(place).unwrap() = value;
            changed
        };
        let fits = file("a.rs", TWO).with_kept(&[one(said())]);
        assert!(
            fits.explanation("a.rs", "f")["whole"].is_object(),
            "{:#?}",
            fits.steps("a.rs", "f")
        );
        for changed in [
            with("/side", json!("base")),
            with("/steps/0/number", json!(3)),
            with("/steps/0/name", json!("onto")),
            with("/steps/0/ends", json!("It ends.")),
            with("/steps/0/holds", json!("A value.")),
            with("/steps/0/calls/name", json!("onto")),
            with("/steps/0/calls/path", json!("b.rs")),
            with("/inputs/0/name", json!("a")),
            with("/inputs/0/number", json!(3)),
            with("/route/1/name", json!("h")),
        ] {
            let world = file("a.rs", TWO).with_kept(&[one(changed.clone())]);
            assert_eq!(world.explanation("a.rs", "f"), "does_not_fit", "{changed}");
        }
    }

    #[test]
    fn one_of_a_function_that_cannot_be_taken_apart_does_not_fit() {
        let world = file("a.rs", "trait T { fn f(); }\nfn g() {}\n");
        let mut of_none = said();
        of_none["function"]["name"] = json!("T::f");
        let world = world.with_kept(&[one(of_none)]);
        let answer = world.function("a.rs", "T::f");
        assert_eq!(answer["inside"], json!({"not_opened": "no_body"}));
        assert_eq!(answer["explanation"], "does_not_fit");
    }

    /// Many Files have a `new`, so a name alone says nothing.
    #[test]
    fn two_functions_of_one_name_in_two_files_are_two() {
        let head = [
            FixtureFile::file("a.rs", TWO),
            FixtureFile::file("b.rs", "fn g() {}\n"),
        ];
        let mut of_both = said();
        of_both["steps"][0]["calls"] = json!({"path": "b.rs", "name": "g"});
        of_both["route"] = json!([{"path": "a.rs", "name": "g"}]);
        let world = World::change(&[], &head).with_kept(&[one(of_both)]);
        let whole = &world.explanation("a.rs", "f")["whole"];
        let named = json!([{"path": "b.rs", "name": "g"}, {"path": "a.rs", "name": "g"}]);
        assert_eq!(whole["named"], named);
        assert_eq!(whole["steps"][0]["calls"], 1);
        assert_eq!(whole["route"], json!([2]));
    }

    /// It is stored for the path and the name that the Function has after the change.
    #[test]
    fn one_of_a_function_whose_file_was_renamed_is_there() {
        let base = [FixtureFile::file("old.rs", TWO)];
        let head = [FixtureFile::file("a.rs", TWO.replace("a > 3", "a > 4"))];
        let mut after = said();
        after["steps"][1]["name"] = json!("a > 4");
        let world = World::change(&base, &head).with_kept(&[one(after)]);
        let whole = &world.explanation("a.rs", "f")["whole"];
        assert_eq!(whole["steps"][1]["line"], "Keeps it.", "{whole}");
        // It is the same Function, or the old path would lead to the one of the base.
        let refusal = world.refused(&bytes(&asking("old.rs", "f")));
        assert_eq!(refusal.reason, Reason::UnknownFunction);
    }

    /// The names are looked up in the version that is explained.
    #[test]
    fn one_of_a_removed_function_names_those_of_the_base() {
        let base = [FixtureFile::file("a.rs", TWO)];
        let head = [FixtureFile::file("b.rs", "fn other() {}\n")];
        let mut of_base = said();
        of_base["side"] = json!("base");
        let world = World::change(&base, &head).with_kept(&[one(of_base.clone())]);
        let explanation = world.explanation("a.rs", "f");
        assert_eq!(explanation["whole"]["route"], json!([1, 2]));
        // One that only the head has is none of the base.
        of_base["route"][1] = json!({"path": "b.rs", "name": "other"});
        let world = World::change(&base, &head).with_kept(&[one(of_base)]);
        assert_eq!(world.explanation("a.rs", "f"), "does_not_fit");
    }

    #[test]
    fn one_that_cannot_be_read_any_more_is_told_apart_and_the_others_are_whole() {
        let mut of_g = said();
        of_g["function"]["name"] = json!("g");
        of_g["steps"] = json!([{"number": 1, "name": "f", "line": "Starts.", "ends": null,
            "holds": null, "calls": null}]);
        of_g["inputs"] = json!([]);
        of_g["route"] = json!([]);
        of_g["by"] = json!(null);
        let world = file("a.rs", TWO).with_kept(&[one(said()), one(of_g)]);
        let sqlite = rusqlite::Connection::open(world.data().join("state.sqlite")).unwrap();
        let sql = "UPDATE explanations SET explanation = 'x' WHERE name = 'f'";
        assert_eq!(sqlite.execute(sql, []).unwrap(), 1);
        drop(sqlite);
        // It was read once, when the Pull request was opened.
        assert!(world.explanation("a.rs", "f")["whole"].is_object());
        let world = world.opened();
        assert_eq!(world.explanation("a.rs", "f"), "unreadable");
        let whole = &world.explanation("a.rs", "g")["whole"];
        assert_eq!(whole["steps"][0]["line"], "Starts.");
        assert_eq!(whole["by"], json!(null));
        assert_eq!(whole["named"], json!([]));
    }

    #[test]
    fn one_of_another_pull_request_is_not_given() {
        let world = file("a.rs", TWO).with_kept(&[]);
        let mut state = State::open(&world.data(), world.repository.folder())
            .unwrap()
            .state;
        let other = PullRequestId {
            base: world.id.head.clone(),
            head: world.id.head.clone(),
        };
        state.keep_explanation(&other, &one(said())).unwrap();
        let world = world.opened();
        assert_eq!(world.explanation("a.rs", "f"), "none");
    }
}

mod which_version {
    use super::*;

    #[test]
    fn it_is_the_head_with_its_own_numbers_and_the_base_only_for_one_that_the_head_lacks() {
        let rest = "// A line that stays.\n".repeat(20);
        let base = format!(
            "fn f(a: u8, b: u8) {{ old(); keep(b); }}\nfn goes(c: u8) -> Gone {{ last(c); }}\n{rest}"
        );
        let head = format!("fn f(b: u8) {{ keep(b); }}\nfn comes() {{ new(); }}\n{rest}");
        let world = World::change(
            &[FixtureFile::file("old.rs", &base)],
            &[FixtureFile::file("new.rs", &head)],
        );
        let of_head = world.function("new.rs", "f");
        assert_eq!(of_head["side"], "head");
        let opened = &of_head["inside"]["opened"];
        assert_eq!(opened["inputs"].as_array().unwrap().len(), 1);
        let keep = having(&action(1, "keep", 1), json!({"uses": [{"input": 1}]}));
        assert_eq!(opened["steps"], json!([keep]));

        let gone = world.function("old.rs", "goes");
        assert_eq!(gone["side"], "base");
        assert_eq!(gone["function"], json!({"path": "old.rs", "name": "goes"}));
        let last = having(&action(1, "last", 2), json!({"uses": [{"input": 1}]}));
        assert_eq!(gone["inside"]["opened"]["steps"], json!([last]));
        assert_eq!(gone["inside"]["opened"]["gives"], whole("Gone"));
        assert_eq!(opened["gives"], json!(null));

        assert_eq!(world.function("new.rs", "comes")["side"], "head");
        for (path, name) in [("old.rs", "f"), ("new.rs", "goes"), ("old.rs", "comes")] {
            let refusal = world.refused(&bytes(&asking(path, name)));
            let words = "neither Commit has a Function with this name in a File at this path";
            assert_eq!(refusal, Refusal::new(Reason::UnknownFunction, words));
        }
    }

    /// Its opened steps have two sides, those of the Function that it came from too (D-206).
    #[test]
    fn a_moved_function_is_as_the_head_has_it() {
        let body = |more: &str| {
            let calls: String = (0..12).fold(String::new(), |mut all, at| {
                writeln!(all, "    step_{at}(b);").unwrap();
                all
            });
            format!("{{\n{more}{calls}    near(b);\n}}\n")
        };
        let near = "fn near(b: u8) {}\n";
        let base = format!("{near}fn was(a: u8, b: u8) {}", body("    first(a);\n"));
        let head = format!(
            "{near}fn was(b: u8) {{ now(b); }}\nfn now(b: u8) {}",
            body("")
        );
        let world = World::change(
            &[FixtureFile::file("a.rs", &base)],
            &[FixtureFile::file("a.rs", &head)],
        );
        let id = service::map::BlockId::function(
            &RepoPath::new("a.rs").unwrap(),
            &QualifiedName::new("now").unwrap(),
        );
        assert!(world.service.inside(&id).unwrap().compared_with.is_some());

        let answer = world.function("a.rs", "now");
        assert_eq!(answer["side"], "head");
        assert_eq!(answer["function"]["name"], "now");
        let opened = &answer["inside"]["opened"];
        assert_eq!(opened["inputs"][0]["name"], whole("b"));
        assert_eq!(opened["inputs"].as_array().unwrap().len(), 1);
        let steps = opened["steps"].as_array().unwrap();
        assert_eq!(steps.len(), 13);
        assert_eq!(steps[0]["name"], whole("step_0"));
        let last = having(
            &action(13, "near", 16),
            json!({"uses": [{"input": 1}], "calls": {"in_this_file": "near"}}),
        );
        assert_eq!(steps[12], last);
    }

    #[test]
    fn one_that_cannot_be_taken_apart_there_has_the_reason_and_not_the_other_version() {
        let many = format!("fn f() {{ {} }}\n", "a();".repeat(2_001));
        let deep = format!(
            "fn f() {{ {}a();{} }}\n",
            "if a {".repeat(32),
            "}".repeat(32)
        );
        let inputs: String = (0..1_001).map(|input| format!("a{input}, ")).collect();
        let much = format!(
            "fn f({}) {{ let all = ({inputs}); {} }}\n",
            inputs.replace(',', ": u8,"),
            "g(all);".repeat(100)
        );
        let small = "fn f() { a(); }\n";
        let none = "trait T { fn f(); }\n";
        let broken = "fn f() { a(; }\n";
        for (base, head, path, name, expected) in [
            (small, many.as_str(), "a.rs", "f", "too_many_steps"),
            (small, &deep, "a.rs", "f", "too_deep"),
            (small, &much, "a.rs", "f", "too_much_used"),
            (small, broken, "a.rs", "f", "not_understood"),
            (
                "trait T { fn f() { a(); } }\n",
                none,
                "a.rs",
                "T::f",
                "no_body",
            ),
            (&many, &deep, "a.rs", "f", "too_deep"),
            (&many, "// Nothing.\n", "a.rs", "f", "too_many_steps"),
        ] {
            let of = |text| [FixtureFile::file(path, text)];
            let world = World::change(&of(base), &of(head));
            let answer = world.function(path, name);
            assert_eq!(answer["inside"], json!({"not_opened": expected}));
        }
        // That the base can't be is nothing to an explanation of the head.
        let of = |text| [FixtureFile::file("a.rs", text)];
        let world = World::change(&of(many.as_str()), &of(small));
        assert_eq!(world.steps("a.rs", "f"), [action(1, "a", 1)]);
    }
}

mod limits {
    use super::*;

    /// A name of so many letters, each of two bytes.
    fn letters(count: usize) -> String {
        "é".repeat(count)
    }

    #[test]
    fn names_are_cut_at_100_and_other_texts_at_200_with_how_much_is_left_out() {
        for over in [0, 1, 7] {
            let (hundred, more) = (letters(100 + over), letters(200 + over));
            let text = format!(
                "fn f({hundred}: {more}) -> {more} {{\n\
                 let {more} = {hundred}();\n\
                 match x {{ {more} => a(), _ => b() }}\n\
                 }}\n"
            );
            let opened = file("a.rs", &text).inside_of("a.rs", "f");
            let (name, other) = (cut(&letters(100), over), cut(&letters(200), over));
            let input = json!({"number": 1, "name": name, "written_type": other});
            assert_eq!(opened["inputs"], json!([input]));
            assert_eq!(opened["gives"], other);
            assert_eq!(opened["steps"][0]["name"], name);
            assert_eq!(opened["steps"][0]["bound_to"], other);
            assert_eq!(opened["steps"][1]["ways"][0]["answer"], other);
        }
    }

    /// What an explanation has to give back has no white space where it was cut (D-201).
    #[test]
    fn a_name_that_is_cut_behind_a_space_ends_before_it() {
        let condition = format!("{} + b", letters(99));
        let text = format!("fn f() {{ if {condition} {{}} }}\n");
        let steps = file("a.rs", &text).steps("a.rs", "f");
        assert_eq!(steps[0]["name"], cut(&letters(99), 4));
    }

    #[test]
    fn the_name_of_a_function_is_never_cut() {
        let long = "n".repeat(700);
        let text = format!("fn f() {{ {long}(); }}\nfn {long}() {{ g(); }}\n");
        let world = file("a.rs", &text);
        let calls = json!({"in_this_file": long});
        assert_eq!(world.steps("a.rs", "f")[0]["calls"], calls);
        assert_eq!(world.function("a.rs", &long)["function"]["name"], long);
    }

    #[test]
    fn a_step_lists_100_things_that_it_uses_and_says_how_many_more_there_are() {
        for (inputs, left_out) in [(99, 0), (100, 1), (150, 51)] {
            let all: Vec<_> = (0..inputs).map(|at| format!("a{at}")).collect();
            let text = format!(
                "fn f({}: u8) {{ let own = g(); h(own, {}); }}\n",
                all.join(": u8, "),
                all.join(", ")
            );
            let steps = file("a.rs", &text).steps("a.rs", "f");
            let uses = steps[1]["uses"].as_array().unwrap();
            assert_eq!(uses.len(), 100);
            assert_eq!(uses[98], json!({"input": 99}));
            let last = if inputs == 99 {
                json!({"step": 1})
            } else {
                json!({"input": 100})
            };
            assert_eq!(uses[99], last);
            assert_eq!(steps[1]["uses_left_out"], left_out);
        }
    }

    #[test]
    fn a_function_lists_100_inputs_and_a_step_100_ways_and_both_say_how_many_more_there_are() {
        for (count, left_out) in [(99, 0), (100, 0), (101, 1), (250, 150)] {
            let list = |one: fn(usize) -> String| (0..count).map(one).collect::<String>();
            let text = format!(
                "fn f({}) {{ match a0 {{ {} }} last(a{}); }}\n",
                list(|at| format!("a{at}: u8,")),
                list(|at| format!("{at} => at({at}),")),
                count - 1,
            );
            let opened = file("a.rs", &text).inside_of("a.rs", "f");
            let inputs = opened["inputs"].as_array().unwrap();
            assert_eq!(inputs.len(), count - left_out);
            assert_eq!(opened["inputs_left_out"], left_out);
            let last = inputs.last().unwrap();
            assert_eq!(last["name"], whole(&format!("a{}", inputs.len() - 1)));
            let steps = opened["steps"].as_array().unwrap();
            assert_eq!(steps[0]["ways"].as_array().unwrap().len(), count - left_out);
            assert_eq!(steps[0]["ways_left_out"], left_out);
            // What stands in a way or uses an input that isn't listed is there with its number.
            assert_eq!(steps.len(), count + 2);
            assert_eq!(steps[count]["within"], json!({"step": 1, "way": count}));
            assert_eq!(steps[count + 1]["uses"], json!([{"input": count}]));
        }
    }

    /// As much as one answer can have of each: 2,000 steps with 100 uses, or with 100 ways.
    #[test]
    fn the_largest_answers_have_all_of_it() {
        let inputs: Vec<_> = (0..50).map(|at| format!("a{at}")).collect();
        let used = format!("g({});", inputs.join(","));
        let text = format!(
            "fn f({}: u8) {{ {} }}\n",
            inputs.join(": u8,"),
            used.repeat(2_000)
        );
        let steps = file("a.rs", &text).steps("a.rs", "f");
        assert_eq!(steps.len(), 2_000);
        let uses = steps
            .iter()
            .map(|step| step["uses"].as_array().unwrap().len());
        assert_eq!(uses.sum::<usize>(), 100_000);
        assert_eq!(steps[1_999]["number"], 2_000);

        // 1,990 decisions, each with as many ways as are listed.
        let ways = "1=>{} ".repeat(100);
        let text = format!(
            "fn f(a: u8) {{ {} }}\n",
            format!("match a {{ {ways} }}").repeat(1_990)
        );
        let world = file("a.rs", &text);
        let reply = reply_to(&world.service, &bytes(&asking("a.rs", "f")));
        let length = serde_json::to_string(&reply).unwrap().len();
        assert!((1_000_000..12_000_000).contains(&length), "{length}");
        for step in world.steps("a.rs", "f") {
            assert_eq!(step["ways"].as_array().unwrap().len(), 100);
        }
    }
}

mod security {
    use super::*;

    #[test]
    fn given_a_path_to_what_no_commit_has_then_it_is_refused_and_no_file_is_opened_for_it() {
        let world = World::change(
            &[FixtureFile::file("base.rs", "fn f() {}\n")],
            &[
                FixtureFile::file("a.rs", "fn f() { g(); }\n"),
                FixtureFile::file("notes.md", "fn f() {}\n"),
            ],
        );
        let checkout = world.repository.folder();
        fs::write(checkout.join("left.rs"), "fn f() { h(); }\n").unwrap();
        // Whatever is opened now fails, and would be told as `failed`.
        fs::rename(checkout.join(".git"), checkout.join("git")).unwrap();
        let ask = |path: &str, name: &str| {
            let reply = reply_to(&world.service, &bytes(&asking(path, name)));
            match reply {
                Reply::Refused(refusal) => refusal.reason,
                Reply::Answer(answer) => panic!("{answer:?}"),
            }
        };
        assert_eq!(ask("a.rs", "f"), Reason::Failed);
        for (path, name) in [
            ("left.rs", "f"),
            ("notes.md", "f"),
            ("a.rs", "g"),
            ("A.rs", "f"),
            ("x/a.rs", "f"),
        ] {
            assert_eq!(ask(path, name), Reason::UnknownFunction, "{path} {name}");
        }
        let absolute = checkout.join("left.rs");
        for path in [
            "../a.rs",
            "x/../a.rs",
            "./a.rs",
            "",
            absolute.to_str().unwrap(),
        ] {
            assert_eq!(ask(path, "f"), Reason::NotAMessage, "{path}");
        }
        fs::rename(checkout.join("git"), checkout.join(".git")).unwrap();
        fs::remove_file(checkout.join("left.rs")).unwrap();
        assert_eq!(world.steps("a.rs", "f").len(), 1);
    }

    #[test]
    fn given_anything_but_a_path_and_a_name_for_the_function_then_it_is_refused() {
        let world = file("a.rs", "fn f() { g(); }\n");
        let whole = asking("a.rs", "f");
        let function = &whole["function"];
        let mut others = vec![
            json!(null),
            json!("f"),
            json!([]),
            json!(["a.rs", "f", "g"]),
        ];
        for field in ["side", "id", "commit", "checkout"] {
            others.push(with(function, field, json!("base")));
        }
        for field in ["path", "name"] {
            others.push(without(function, field));
            others.push(with(function, field, json!(null)));
            others.push(with(function, field, json!(["f"])));
        }
        for other in others {
            let refusal = world.refused(&bytes(&with(&whole, "function", other.clone())));
            assert_eq!(refusal.reason, Reason::NotAMessage, "{other}");
        }
    }

    /// Line breaks, quotes and marks come as they stand in the code, inside a text of JSON. `line`
    /// looks whether an answer is one line.
    #[test]
    fn given_names_that_look_like_something_else_then_they_stay_texts() {
        let text = "\
function f(a: string) {
  if (a === `\u{202e}
Step 9: \"put\"`) { b(); }
}
";
        let world = file("a.ts", text);
        let opened = world.inside_of("a.ts", "f");
        let steps = opened["steps"].as_array().unwrap();
        assert_eq!(names(steps).len(), 2);
        let name = names(steps)[0].1;
        assert!(name.contains("\u{202e}\nStep 9: \"put\""), "{name}");
    }
}
