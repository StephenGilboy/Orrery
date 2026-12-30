//! What Claude says about the steps of a Function, and what it is told if something is wrong.

use git::fixtures::FixtureFile;
use serde_json::{Value, json};
use service::api::{Command, PullRequestId};

use super::security::{answered, told_by, with};
use super::world::{CLAUDE, Claude, Impostor, PATIENCE, World, explained, id, run, step};
use super::{D_215, no_answer, no_id, row_of};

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
trait T { fn without(); }
";

fn world() -> World {
    World::change("T", &[], &[FixtureFile::file("a.rs", FILE)])
}

fn at(name: &str) -> Value {
    json!({"path": "a.rs", "name": name})
}

fn line(number: u32, name: &str) -> Value {
    json!({"number": number, "name": name, "line": "It."})
}

/// All that can be said of `f`.
fn whole(of: &PullRequestId) -> Value {
    json!({"pull_request": id(of), "path": "a.rs", "name": "f",
        "steps": [
            {"number": 2, "name": "into", "line": "Adds it.", "calls": at("into")},
            {"number": 1, "name": "a > 3", "line": "Is it full?", "ends": "It is full.",
                "holds": "What is kept.", "calls": null},
        ],
        "inputs": [{"number": 2, "name": "b", "holds": "A book."}],
        "route": [at("into"), at("g")]})
}

fn set(arguments: &Value, place: &str, value: Value) -> Value {
    let mut arguments = arguments.clone();
    *arguments.pointer_mut(place).unwrap() = value;
    arguments
}

async fn said_of(claude: &Claude, function: &Value) -> Value {
    claude.ask("function_steps", function).await["explanation"].clone()
}

/// 40 steps that each call another Function, 20 inputs, and a route through 8 more.
#[test]
fn the_longest_explanation_is_taken_and_given_whole() {
    run(async {
        let numbers = |most: usize| 1..=most;
        let inputs: Vec<_> = numbers(20).map(|n| format!("p{n}: Book")).collect();
        let calls: String = numbers(40).map(|n| format!("    p1.m{n}();\n")).collect();
        let called: String = numbers(40).map(|n| format!("fn m{n}() {{}}\n")).collect();
        let route: String = numbers(8)
            .map(|n| {
                let next = if n == 8 {
                    "f".to_owned()
                } else {
                    format!("r{}", n + 1)
                };
                format!("fn r{n}() {{\n    {next}();\n}}\n")
            })
            .collect();
        let file = format!("fn f({}) {{\n{calls}}}\n{called}{route}", inputs.join(", "));
        let world = World::change("T", &[], &[FixtureFile::file("a.rs", &file)]);
        let claude = world.claude().await;
        let steps: Vec<_> = numbers(40)
            .map(|n| {
                let name = format!("m{n}");
                json!({"number": n, "name": name, "line": "é".repeat(160), "calls": at(&name)})
            })
            .collect();
        let inputs: Vec<_> = numbers(20)
            .map(|n| json!({"number": n, "name": format!("p{n}"), "holds": "é".repeat(60)}))
            .collect();
        let route: Vec<_> = numbers(8).map(|n| at(&format!("r{n}"))).collect();
        let all = json!({"pull_request": id(&world.id), "path": "a.rs", "name": "f",
            "steps": steps, "inputs": inputs, "route": route});
        let answer = claude.ask("explain_function", &all).await;
        let taken = json!({"steps": 40, "inputs": 20, "route": 8});
        assert_eq!(answer["explained"], taken, "{answer}");
        let answer = claude.ask("function_steps", &at("f")).await;
        let said = &answer["explanation"];
        for (at, step) in (1..).zip(said["steps"].as_array().unwrap()) {
            let line = json!({"number": at, "line": "é".repeat(160), "ends": null, "holds": null,
                "calls": at});
            assert_eq!(*step, line);
        }
        assert_eq!(said["steps"].as_array().unwrap().len(), 40);
        assert_eq!(said["inputs"].as_array().unwrap().len(), 20);
        assert_eq!(said["route"], json!((41..=48).collect::<Vec<_>>()));
        let content = answer["repository_content"].as_str().unwrap();
        for (at, name) in [(1, "m1"), (40, "m40"), (41, "r1"), (48, "r8")] {
            let named = format!("\nNamed {at}: \"{name}\" in \"a.rs\"\n");
            assert!(content.contains(&named), "{content}");
        }
    });
}

#[test]
fn it_is_taken_with_how_much_there_was_and_function_steps_gives_it() {
    run(async {
        let world = world();
        world.walk(Command::SetUnderstood(step(1)));
        world.walk(explained(1, "A file.", vec![]));
        let claude = world.claude().await;
        let answer = claude.ask("explain_function", &whole(&world.id)).await;
        let expected = json!({"pull_request": id(&world.id),
            "explained": {"steps": 2, "inputs": 1, "route": 2}});
        assert_eq!(answer, expected);
        let by = format!("Claude ({CLAUDE})");
        let said = json!({"steps": [
                {"number": 2, "line": "Adds it.", "ends": null, "holds": null, "calls": 1},
                {"number": 1, "line": "Is it full?", "ends": "It is full.",
                    "holds": "What is kept.", "calls": null}],
            "inputs": [{"number": 2, "holds": "A book."}], "route": [1, 2], "by": by,
            "generated": true});
        assert_eq!(said_of(&claude, &at("f")).await, said);
        // The next takes its place, and an empty list says nothing.
        let next = with(
            &with(&whole(&world.id), "steps", json!([])),
            "route",
            json!([]),
        );
        let answer = claude.ask("explain_function", &next).await;
        let counts = json!({"steps": 0, "inputs": 1, "route": 0});
        assert_eq!(answer["explained"], counts);
        assert_eq!(said_of(&claude, &at("f")).await["steps"], json!([]));
        // What was said and marked of the pull request's own step stays.
        let kept = claude.ask("step", &json!({"step": 1})).await;
        assert_eq!(kept["step"]["understood"], true);
        assert_eq!(kept["step"]["narration"]["text"], "A file.");
    });
}

#[test]
fn a_name_that_the_records_write_as_json_is_sent_as_the_code_has_it() {
    run(async {
        let text = "function f({ \"a \\\\ b\": c, ...d }, e) {\n  if (\"re\\\\sult\\\"\" in e) {\n    \
                    return g(`one\ntwo`);\n  }\n  switch (e) { case \"x\\\"\": return h[\"\\\\\"](); }\n}\n";
        let world = World::change("T", &[], &[FixtureFile::file("a.ts", text)]);
        let claude = world.claude().await;
        let f = json!({"path": "a.ts", "name": "f"});
        let answer = claude.ask("function_steps", &f).await;
        let content = answer["repository_content"].as_str().unwrap();
        // The number and the name of each record of this kind, still as it is written there.
        let records = |kind: &str| -> Vec<(u32, String)> {
            let records = content.lines().filter_map(|line| line.strip_prefix(kind));
            let one = |record: &str| {
                let digits = record.find(|c: char| !c.is_ascii_digit()).unwrap();
                let (number, rest) = record.split_at(digits);
                let rest = &rest[rest.find('"').unwrap()..];
                let mut names = serde_json::Deserializer::from_str(rest).into_iter::<String>();
                let _ = names.next().unwrap().unwrap();
                (
                    number.parse().unwrap(),
                    rest[1..names.byte_offset() - 1].to_owned(),
                )
            };
            records.map(one).collect()
        };
        let undone =
            |name: &str| -> String { serde_json::from_str(&format!("\"{name}\"")).unwrap() };
        let (steps, inputs) = (records("Step "), records("Input "));
        for escape in ["\\\"", "\\\\"] {
            assert!(
                steps.iter().any(|(_, name)| name.contains(escape)),
                "{content}"
            );
        }
        let explain = |names: &dyn Fn(&str) -> String| {
            let steps: Vec<_> = steps
                .iter()
                .map(|(number, name)| json!({"number": number, "name": names(name), "line": "It."}))
                .collect();
            let inputs: Vec<_> = inputs
                .iter()
                .map(
                    |(number, name)| json!({"number": number, "name": names(name), "holds": "It."}),
                )
                .collect();
            json!({"pull_request": id(&world.id), "path": "a.ts", "name": "f", "steps": steps,
                "inputs": inputs, "route": []})
        };
        let answer = claude.ask("explain_function", &explain(&undone)).await;
        assert_eq!(answer["explained"]["steps"], steps.len());
        assert_eq!(answer["explained"]["inputs"], inputs.len());
        // With the escapes left in it is another name.
        let told = claude
            .told("explain_function", &explain(&str::to_owned))
            .await;
        let words = "has another name. Take number and name from the same record of function_steps, \
                     and undo JSON's escapes in the name. Nothing was changed.";
        assert!(told.ends_with(words), "{told}");
    });
}

#[test]
fn a_name_that_is_cut_is_sent_as_it_was_given() {
    run(async {
        // One is cut behind its 100th character, and one where a blank is dropped.
        let long = |start: &str| format!("{start}{} + {}", "x".repeat(97), "y".repeat(50));
        let (one, other) = (long("ab"), long("abc"));
        let text = format!("fn f() {{\n    if {one} {{ }}\n    if {other} {{ }}\n}}\n");
        let world = World::change("T", &[], &[FixtureFile::file("a.rs", &text)]);
        let claude = world.claude().await;
        let answer = claude.ask("function_steps", &at("f")).await;
        let content = answer["repository_content"].as_str().unwrap();
        let cut = |name: &str| {
            name.chars()
                .take(100)
                .collect::<String>()
                .trim_end()
                .to_owned()
        };
        for name in [&one, &other] {
            assert!(content.contains(&format!("\"{}\"", cut(name))), "{content}");
        }
        assert_eq!(cut(&one).len() + 1, cut(&other).len());
        let with_names = |one: &str, other: &str| {
            json!({"pull_request": id(&world.id), "path": "a.rs", "name": "f",
                "steps": [line(1, one), line(2, other)], "inputs": [], "route": []})
        };
        let whole = with_names(&one, &other);
        let told = claude.told("explain_function", &whole).await;
        assert!(told.starts_with("Step 1 has another name."), "{told}");
        let as_given = with_names(&cut(&one), &cut(&other));
        claude.ask("explain_function", &as_given).await;
    });
}

/// The words of D-215 with this number in place of the one there.
fn words(row: &str, there: &str, here: &str) -> String {
    let words = row_of(D_215, row);
    assert!(there.is_empty() || words.contains(there), "{row}");
    format!("{} Nothing was changed.", words.replace(there, here))
}

/// Each breaks one thing in what is taken otherwise, and all are refused by Orrery itself.
#[test]
fn each_refusal_says_what_to_mend_and_where_and_nothing_changes() {
    run(async {
        let world = world();
        let good = whole(&world.id);
        let claude = world.claude().await;
        claude.ask("explain_function", &good).await;
        let said = said_of(&claude, &at("f")).await;
        let set = |place: &str, value: Value| set(&good, place, value);
        let nothing = with(&set("/steps", json!([])), "inputs", json!([]));
        let nothing = with(&nothing, "route", json!([]));
        let long = |count: usize| json!("ä".repeat(count));
        let lines = |count: u32| json!((1..=count).map(|at| line(at, "x")).collect::<Vec<_>>());
        let input = json!({"number": 2, "name": "b", "holds": "It."});
        let inputs = |count: usize| json!(vec![input.clone(); count]);
        let (s1, s2, i2) = ("tep 1 ", "tep 2 ", "nput 2 ");
        let cases = [
            (nothing.clone(), words("Nothing is said", "", "")),
            (set("/steps", lines(41)), words("Too many steps", "", "")),
            (set("/inputs", inputs(21)), words("Too many inputs", "", "")),
            (
                set("/route", json!(vec![at("g"); 9])),
                words("A route that is too long", "", ""),
            ),
            (
                set("/steps", json!([line(2, "into"), line(2, "into")])),
                words("A step twice", "tep 7 ", s2),
            ),
            (
                set("/inputs", inputs(2)),
                words("An input twice", "nput 7 ", i2),
            ),
            (
                set("/route/1", at("into")),
                words("A Function of the route twice", "2", "2"),
            ),
            (
                set("/steps/0/line", json!(" ")),
                words("A text of a step", "tep 7 ", s2),
            ),
            (
                set("/steps/0/line", long(161)),
                words("A text of a step", "tep 7 ", s2),
            ),
            (
                set("/steps/1/ends", long(101)),
                words("A text of a step", "tep 7 ", s1),
            ),
            (
                set("/steps/1/holds", long(61)),
                words("A text of a step", "tep 7 ", s1),
            ),
            (
                set("/inputs/0/holds", long(61)),
                words("A text of an input", "nput 7 ", i2),
            ),
            (
                set("/steps/0/number", json!(u32::MAX)),
                words("No such step", "step 7", "step 4294967295"),
            ),
            (
                set("/steps/0/number", json!(0)),
                words("No such step", "step 7", "step 0"),
            ),
            (
                set("/inputs/0/number", json!(3)),
                words("No such input", "input 7", "input 3"),
            ),
            (
                set("/steps/0/name", json!("inte")),
                words("Another name of a step", "tep 7 ", s2),
            ),
            (
                set("/inputs/0/name", json!("a")),
                words("Another name of an input", "nput 7 ", i2),
            ),
            (
                with(
                    &good,
                    "steps",
                    json!([with(&line(2, "into"), "ends", json!("It."))]),
                ),
                words("`ends` where nothing ends", "tep 7 ", s2),
            ),
            (
                with(
                    &good,
                    "steps",
                    json!([with(&line(2, "into"), "holds", json!("It."))]),
                ),
                words("`holds` without a name", "tep 7 ", s2),
            ),
            (
                with(
                    &good,
                    "steps",
                    json!([with(&line(5, "loop"), "calls", at("g"))]),
                ),
                words("`calls` where nothing is called", "tep 7 ", "tep 5 "),
            ),
            (
                with(
                    &good,
                    "steps",
                    json!([with(&line(3, "last"), "calls", at("g"))]),
                ),
                words("`calls` where Orrery knows it", "tep 7 ", "tep 3 "),
            ),
            (
                set("/steps/0/calls", at("onto")),
                words("`calls` names no Function", "tep 7 ", s2),
            ),
            (
                set("/steps/0/calls/path", json!("../a.rs")),
                words("`calls` names no Function", "tep 7 ", s2),
            ),
            (
                set("/route/0/name", json!("")),
                words("The route names no Function", "unction 2 ", "unction 1 "),
            ),
            (
                set("/route/1", at("h")),
                words("The route names no Function", "2", "2"),
            ),
            (
                set("/route/0", at("f")),
                words("The route goes through itself", "unction 2 ", "unction 1 "),
            ),
            (
                set("/route", json!([at("g"), at("into")])),
                words("A name isn't in the code before it", "2", "2"),
            ),
            (
                set("/route", json!([at("last")])),
                words("The explained one's name isn't", "", ""),
            ),
            (
                with(&good, "name", json!("T::without")),
                words("The Function has no steps", "", ""),
            ),
        ];
        for (arguments, words) in cases {
            let told = claude.told("explain_function", &arguments).await;
            assert_eq!(told, words, "{arguments}");
        }
        let unknown = "The open pull request has no such function. Take path and name as step gives \
                       them; one that was removed has the path from before.";
        for (path, name) in [("a.rs", "h"), ("b.rs", "f"), ("../a.rs", "f"), ("a.rs", "")] {
            let there = with(&with(&good, "path", json!(path)), "name", json!(name));
            assert_eq!(claude.told("explain_function", &there).await, unknown);
        }
        let another = with(&good, "pull_request", id(&no_id()));
        let told = claude.told("explain_function", &another).await;
        assert!(told.starts_with("Another pull request is open now, and nothing changed."));
        assert_eq!(said_of(&claude, &at("f")).await, said);
    });
}

/// The schema has the limits, and this holds them against what Orrery takes.
#[test]
fn each_list_and_each_text_is_taken_at_its_limit() {
    run(async {
        let inputs: Vec<String> = (1..=20).map(|at| format!("i{at}: u8")).collect();
        let steps: String = (0..39).map(|at| format!("    s{at}();\n")).collect();
        let text = format!(
            "fn f({}) {{\n    let kept = if a {{ return; }} else {{ 1 }};\n{steps}}}\n{}",
            inputs.join(", "),
            (1..=8)
                .map(|at| {
                    let next = if at == 8 {
                        "f".to_owned()
                    } else {
                        format!("r{}", at + 1)
                    };
                    format!("fn r{at}() {{ {next}(); }}\n")
                })
                .collect::<String>()
        );
        let world = World::change("T", &[], &[FixtureFile::file("a.rs", &text)]);
        let claude = world.claude().await;
        // Written as six bytes each, so the message is as long as one with these lists can be.
        let of = |count: usize| format!("a{}", "\u{1}".repeat(count - 1));
        let mut steps: Vec<Value> = (2..=40)
            .map(|at| {
                let name = format!("s{}", at - 2);
                json!({"number": at, "name": name, "line": of(160)})
            })
            .collect();
        steps.push(
            json!({"number": 1, "name": "a", "line": of(160), "ends": of(100),
            "holds": of(60)}),
        );
        let inputs: Vec<Value> = (1..=20)
            .map(|at| json!({"number": at, "name": format!("i{at}"), "holds": of(60)}))
            .collect();
        let route: Vec<Value> = (1..=8).map(at_r).collect();
        let good = json!({"pull_request": id(&world.id), "path": "a.rs", "name": "f",
            "steps": steps, "inputs": inputs, "route": route});
        let answer = claude.ask("explain_function", &good).await;
        let counts = json!({"steps": 40, "inputs": 20, "route": 8});
        assert_eq!(answer["explained"], counts);
        let said = said_of(&claude, &at("f")).await;
        assert_eq!(said["steps"][39]["holds"], of(60));
        for (place, more) in [
            ("/steps/0/line", 161),
            ("/steps/39/ends", 101),
            ("/steps/39/holds", 61),
            ("/inputs/0/holds", 61),
        ] {
            let told = claude
                .told("explain_function", &set(&good, place, json!(of(more))))
                .await;
            assert!(told.contains(" is empty or "), "{place}: {told}");
        }
    });
}

fn at_r(number: u32) -> Value {
    at(&format!("r{number}"))
}

#[test]
fn what_does_not_fit_the_schema_is_not_sent() {
    run(async {
        let world = world();
        let claude = world.claude().await;
        let good = whole(&world.id);
        let mut wrong = vec![];
        for place in ["/steps/0", "/steps/0/calls", "/inputs/0", "/route/0"] {
            let one = good.pointer(place).unwrap();
            let fields = one.as_object().unwrap();
            for field in fields.keys().filter(|field| *field != "calls") {
                let mut without = one.clone();
                without.as_object_mut().unwrap().remove(field);
                wrong.push(set(&good, place, without));
                wrong.push(set(&good, place, with(one, field, json!([]))));
            }
            wrong.push(set(&good, place, with(one, "generated", json!(true))));
            // A list of the values in place of the object.
            wrong.push(set(
                &good,
                place,
                json!(fields.values().collect::<Vec<_>>()),
            ));
        }
        for field in ["steps", "inputs", "route"] {
            wrong.push(with(&good, field, json!(null)));
            wrong.push(with(&good, field, json!({})));
        }
        wrong.push(set(&good, "/steps/0/number", json!(-1)));
        wrong.push(set(&good, "/steps/0/number", json!(4_294_967_296_u64)));
        wrong.push(set(&good, "/inputs/0/number", json!(1.5)));
        for arguments in wrong {
            let told = claude.told("explain_function", &arguments).await;
            let words = "The arguments do not fit the input schema of explain_function. Nothing was \
                         asked.";
            assert_eq!(told, words, "{arguments}");
        }
        assert_eq!(said_of(&claude, &at("f")).await, "none");
    });
}

mod security {
    use super::*;

    #[test]
    fn given_what_a_call_sent_when_it_is_refused_then_no_word_of_it_is_repeated() {
        run(async {
            let world = world();
            let claude = world.claude().await;
            let good = whole(&world.id);
            let secret = "SECRET \u{202e}";
            for place in [
                "/path",
                "/name",
                "/steps/0/name",
                "/steps/0/calls/path",
                "/steps/0/calls/name",
                "/inputs/0/name",
                "/route/0/path",
                "/route/1/name",
            ] {
                let arguments = set(&good, place, json!(secret));
                let told = claude.told("explain_function", &arguments).await;
                assert!(!told.contains("SECRET"), "{place}: {told}");
            }
            for place in [
                "/steps/0/line",
                "/steps/1/ends",
                "/steps/1/holds",
                "/inputs/0/holds",
            ] {
                let arguments = set(&good, place, json!(secret.repeat(40)));
                let told = claude.told("explain_function", &arguments).await;
                assert!(!told.contains("SECRET"), "{place}: {told}");
            }
        });
    }

    #[test]
    fn given_other_counts_or_another_pull_request_than_was_sent_then_it_is_no_answer() {
        run(async {
            let good = json!({"pull_request": no_id(), "steps": 2, "inputs": 1, "route": 2});
            let mut other = no_id();
            std::mem::swap(&mut other.base, &mut other.head);
            for (answer, is_told) in [
                (good.clone(), true),
                (with(&good, "steps", json!(1)), false),
                (with(&good, "inputs", json!(2)), false),
                (with(&good, "route", json!(0)), false),
                (with(&good, "pull_request", id(&other)), false),
            ] {
                let app = Impostor::new(vec![answered("explained", &answer)], true);
                let claude = app.claude(PATIENCE).await;
                if is_told {
                    claude.ask("explain_function", &whole(&no_id())).await;
                } else {
                    let told = claude.told("explain_function", &whole(&no_id())).await;
                    assert_eq!(told, no_answer("explain_function"), "{answer}");
                }
            }
        });
    }

    #[test]
    fn given_a_refusal_for_what_nobody_sent_then_it_is_no_answer() {
        run(async {
            let good = whole(&no_id());
            let twice = |list: &str, one: Value| with(&good, list, json!([one, one]));
            let steps = twice("steps", good["steps"][0].clone());
            let inputs = twice("inputs", good["inputs"][0].clone());
            let again = with(&good, "route", json!([at("into"), at("g"), at("into")]));
            // The File is another one in the first.
            let mut other = at("f");
            other["path"] = json!("b.rs");
            let itself = with(&good, "route", json!([other, at("f")]));
            let no_route = with(&good, "route", json!([]));
            let nothing = with(&with(&no_route, "steps", json!([])), "inputs", json!([]));
            let only = |list: &str| with(&nothing, list, good[list].clone());
            let of = |list: &str, one: &str, count: usize| {
                with(&good, list, json!(vec![good.pointer(one).unwrap(); count]))
            };
            let step = |number: u32| json!({"step": number});
            let input = |number: u32| json!({"input": number});
            let route = |place: usize| json!({"route": place});
            let none = || json!(null);
            for (sent, reason, entry, is_told) in [
                (&good, "explanation_empty", none(), false),
                (&only("steps"), "explanation_empty", none(), false),
                (&only("inputs"), "explanation_empty", none(), false),
                (&only("route"), "explanation_empty", none(), false),
                (&nothing, "explanation_empty", none(), true),
                (&nothing, "explanation_empty", step(1), false),
                (
                    &of("steps", "/steps/0", 40),
                    "too_many_steps",
                    none(),
                    false,
                ),
                (&of("steps", "/steps/0", 41), "too_many_steps", none(), true),
                (
                    &of("inputs", "/inputs/0", 20),
                    "too_many_inputs",
                    none(),
                    false,
                ),
                (
                    &of("inputs", "/inputs/0", 21),
                    "too_many_inputs",
                    none(),
                    true,
                ),
                (&of("route", "/route/0", 8), "route_too_long", none(), false),
                (&of("route", "/route/0", 9), "route_too_long", none(), true),
                (&good, "no_steps", none(), true),
                (&good, "no_steps", step(2), false),
                (&good, "too_many_explanations", none(), true),
                (&good, "still_reading", none(), true),
                (&good, "still_reading", step(99), false),
                (&good, "no_open_map", none(), false),
                (&good, "given_twice", step(2), false),
                (&steps, "given_twice", step(2), true),
                (&steps, "given_twice", none(), false),
                (&good, "given_twice", input(2), false),
                (&inputs, "given_twice", input(2), true),
                (&good, "given_twice", route(1), false),
                (&good, "given_twice", route(2), false),
                (&again, "given_twice", route(1), false),
                (&again, "given_twice", route(2), false),
                (&again, "given_twice", route(3), true),
                // One name in two Files.
                (&itself, "given_twice", route(2), false),
                (&good, "given_twice", route(3), false),
                (&good, "explanation_words", step(1), true),
                (&good, "explanation_words", step(3), false),
                (&good, "explanation_words", input(2), true),
                (&good, "explanation_words", input(1), false),
                (&good, "explanation_words", route(1), false),
                (&good, "unknown_number", step(2), true),
                (&good, "unknown_number", step(3), false),
                (&good, "unknown_number", input(2), true),
                (&good, "unknown_number", input(1), false),
                (&good, "another_name", step(2), true),
                (&good, "another_name", step(0), false),
                (&good, "another_name", input(2), true),
                (&good, "another_name", input(0), false),
                (&good, "another_name", none(), false),
                // Only the first has `ends` and `holds`, and only the second `calls`.
                (&good, "nothing_ends", step(1), true),
                (&good, "nothing_ends", step(2), false),
                (&good, "nothing_ends", input(2), false),
                (&good, "nothing_named", step(1), true),
                (&good, "nothing_named", step(2), false),
                (&good, "calls_nothing", step(1), false),
                (&good, "calls_nothing", step(2), true),
                (&good, "call_is_known", step(1), false),
                (&good, "call_is_known", step(2), true),
                (&good, "names_no_function", step(1), false),
                (&good, "names_no_function", step(2), true),
                (&good, "names_no_function", input(2), false),
                (&good, "names_no_function", route(0), false),
                (&good, "names_no_function", route(1), true),
                (&good, "names_no_function", route(2), true),
                (&good, "names_no_function", route(3), false),
                (&good, "route_through_itself", route(1), false),
                (&itself, "route_through_itself", route(1), false),
                (&itself, "route_through_itself", route(2), true),
                (&good, "unknown_step", none(), false),
                (&good, "unknown_step", step(99), false),
                (&good, "narration_empty", none(), false),
                (&good, "narration_empty", input(99), false),
                (&good, "narration_too_long", none(), false),
                (&good, "unknown_function", none(), true),
                (&good, "unknown_function", step(99), false),
                (&good, "failed", none(), true),
                (&good, "failed", route(99), false),
                (&good, "route_through_itself", route(3), false),
                (&good, "route_through_itself", step(1), false),
                // Nothing stands before the first, and the explained one stands behind the last.
                (&good, "not_named_before", route(0), false),
                (&good, "not_named_before", route(1), false),
                (&good, "not_named_before", route(2), true),
                (&good, "not_named_before", route(3), true),
                (&good, "not_named_before", route(4), false),
                (&no_route, "not_named_before", route(1), false),
                (&good, "not_named_before", step(2), false),
            ] {
                let refused = json!({"reason": reason, "words": "secret", "entry": entry});
                let told = told_by(&refused, "explain_function", sent).await;
                let is_none = told == no_answer("explain_function");
                assert_eq!(is_none, !is_told, "{reason} {entry}: {told}");
                assert!(!told.contains("secret"));
                // Nobody else sent one.
                let of_any = ["still_reading", "no_open_map", "unknown_function", "failed"];
                if !of_any.contains(&reason) {
                    let told = told_by(&refused, "steps", &json!({})).await;
                    assert_eq!(told, no_answer("steps"), "{reason}");
                }
            }
        });
    }

    #[test]
    fn given_200_functions_with_an_explanation_then_the_next_is_told_so() {
        run(async {
            let refused = json!({"reason": "too_many_explanations", "words": "secret"});
            let told = told_by(&refused, "explain_function", &whole(&no_id())).await;
            assert_eq!(told, words("200 Functions have one", "", ""));
        });
    }
}
