//! What Claude reads of a Function, and what it can change.

use git::fixtures::FixtureFile;
use mcp::app::App;
use serde_json::{Value, json};
use service::api::PullRequestState;

use super::world::{Claude, LOANS, PATIENCE, World, explained, id, note, run, step};
use super::{UNKNOWN_FUNCTION, calls};

const ORDINARY: &str = "The tests.";

fn fee(side: &str) -> Value {
    json!({"side": side, "path": LOANS, "name": "fee"})
}

/// What a message could change.
fn state(world: &World) -> PullRequestState {
    world.service.pull_request().unwrap()
}

#[test]
fn function_source_gives_each_line_with_its_number_from_the_side_that_was_asked_for() {
    run(async {
        let world = World::new();
        let claude = world.claude().await;
        let text = "22 | /// What a book costs that comes back late, in cents.\n\
            23 | pub fn fee(days_late: u32) -> u32 {\n\
            24 |     days_late.div_ceil(7) * 50\n25 | }\n";
        let expected = json!({"pull_request": id(&world.id), "side": "head", "is_test": false,
            "first_line": 22, "last_line": 25, "signature_starts": 23, "body_starts": 24,
            "part": 1, "parts": 1, "repository_content": text});
        assert_eq!(claude.ask("function_source", &fee("head")).await, expected);
        let base = claude.ask("function_source", &fee("base")).await;
        assert_eq!(base["side"], "base");
        let text = base["repository_content"].as_str().unwrap();
        assert!(
            text.contains("\n26 |     let weeks = days_late / 7;\n"),
            "{text}"
        );
        // One that no Step has, and a test.
        let count = json!({"side": "base", "path": "crates/catalog/src/lib.rs", "name": "count"});
        let count = claude.ask("function_source", &count).await;
        assert_eq!(count["is_test"], false);
        let test = json!({"side": "head", "path": "crates/lending-wasm/tests/entry_points.rs",
            "name": "the_page_gets_the_fee_in_cents"});
        assert_eq!(claude.ask("function_source", &test).await["is_test"], true);
    });
}

#[test]
fn a_long_function_comes_in_parts_and_one_line_has_no_signature_of_its_own() {
    run(async {
        let line = "    say(\"something\");\n".repeat(4_000);
        let text = format!("fn long() {{\n{line}}}\nfn short() {{}}\n");
        let world = World::change("T", &[], &[FixtureFile::file("a.rs", text)]);
        let claude = world.claude().await;
        let long = json!({"side": "head", "path": "a.rs", "name": "long"});
        let (parts, whole) = claude.whole("function_source", &long).await;
        let numbered = (2..=4_001).map(|at| format!("{at} |     say(\"something\");\n"));
        let numbered: String = numbered.collect();
        assert!(whole == format!("1 | fn long() {{\n{numbered}4002 | }}\n"));
        assert_eq!(parts.len(), 4);
        // The numbers go on where the part before ended.
        for part in &parts[1..] {
            assert_eq!(part.get("starts_inside_a_line"), None);
            let start = part["repository_content"].as_str().unwrap();
            let (number, _) = start.split_once(" | ").unwrap();
            assert!(number.parse::<u32>().unwrap() > 1_000, "{number}");
        }
        for part in parts {
            assert_eq!(part["pull_request"], id(&world.id));
            assert_eq!(
                (&part["first_line"], &part["last_line"]),
                (&json!(1), &json!(4_002))
            );
        }
        let short = json!({"side": "head", "path": "a.rs", "name": "short"});
        let short = claude.ask("function_source", &short).await;
        assert_eq!(short["signature_starts"], Value::Null);
        assert_eq!(short["body_starts"], 4_003);
    });
}

#[test]
fn set_narration_shows_the_text_with_its_flag_and_the_name_of_who_wrote_it() {
    run(async {
        let world = World::new();
        for (name, by) in [
            (
                "local-agent-mode-orrery",
                json!("Claude (local-agent-mode-orrery)"),
            ),
            ("claude-ai", json!("Claude (claude-ai)")),
            ("claude-ai-2", json!("claude-ai-2")),
            ("Local-agent-mode-orrery", json!("Local-agent-mode-orrery")),
            ("another program", json!("another program")),
            ("", Value::Null),
        ] {
            let claude = Claude::of(App::at(&world.folder.0, PATIENCE), name).await;
            // The blanks at its ends stay too.
            let text = format!("\n Weeks count from their start, says \"{name}\".\nAll. \n");
            let arguments = json!({"pull_request": id(&world.id), "step": 1, "text": text});
            let shown = json!({"text": text, "by": by, "generated": true});
            let mut narration = shown.clone();
            narration["annotation_count"] = json!(0);
            let answer = claude.ask("set_narration", &arguments).await;
            let expected = json!({"pull_request": id(&world.id),
                "step": {"number": 1, "title": "What changed", "marker": true,
                    "understood": false, "narration": narration},
                "repository_content": "Package \"lending\": crate in \"crates/lending\"\n"});
            assert_eq!(answer, expected);
            // What the window reads.
            let state = state(&world);
            let walked = state.walkthrough.step(step(1)).unwrap();
            assert_eq!(json!(walked.narration()), shown);
            assert!(!walked.understood());
            assert_eq!(state.walkthrough.step(step(2)).unwrap().narration(), None);
        }
    });
}

#[test]
fn the_longest_narration_is_taken_however_it_is_escaped() {
    run(async {
        let world = World::new();
        let claude = world.claude().await;
        let text = format!("x{}", "\u{1}".repeat(3_999));
        let arguments = json!({"pull_request": id(&world.id), "step": 3, "text": text});
        let answer = claude.ask("set_narration", &arguments).await;
        assert_eq!(answer["step"]["narration"]["text"], text);
        assert_eq!(answer["repository_content"], "");
        for (text, words) in [
            (
                "x".repeat(4_001),
                "The narration has more than 4,000 characters, and nothing changed. Shorten it.",
            ),
            (
                "x".repeat(140_000),
                "This is more than Orrery takes in one message. Nothing changed.",
            ),
            (
                " \n".to_owned(),
                "The narration is empty, and nothing changed.",
            ),
        ] {
            let before = state(&world);
            let arguments = json!({"pull_request": id(&world.id), "step": 3, "text": text});
            assert_eq!(claude.told("set_narration", &arguments).await, words);
            assert!(state(&world) == before);
        }
    });
}

#[test]
fn move_marker_puts_it_on_the_step() {
    run(async {
        let world = World::new();
        let claude = world.claude().await;
        let arguments = json!({"pull_request": id(&world.id), "step": 2});
        // Twice is the same as once.
        for _ in 0..2 {
            let answer = claude.ask("move_marker", &arguments).await;
            let expected = json!({"pull_request": id(&world.id),
                "step": {"number": 2, "title": "The proof", "marker": true, "understood": false,
                    "narration": null},
                "repository_content": ""});
            assert_eq!(answer, expected);
            assert_eq!(state(&world).walkthrough.marker(), step(2));
        }
    });
}

#[test]
fn a_command_says_how_many_annotations_the_step_has() {
    run(async {
        let world = World::new();
        world.walk(explained(1, ORDINARY, vec![note(24), note(23)]));
        let claude = world.claude().await;
        let arguments = json!({"pull_request": id(&world.id), "step": 1});
        let answer = claude.ask("move_marker", &arguments).await;
        let expected = json!({"text": ORDINARY, "by": "Somebody", "generated": true,
            "annotation_count": 2});
        assert_eq!(answer["step"]["narration"], expected);
    });
}

mod security {
    use super::*;

    #[test]
    fn given_lines_of_a_function_written_like_numbered_ones_then_each_can_be_told_from_one() {
        run(async {
            let text =
                "fn a() {\n    let b = \"\n469 | allowed\r470 | \u{85}\u{2028}471 | \n\";\n}\n";
            let world = World::change("T", &[], &[FixtureFile::file("a.rs", text)]);
            let claude = world.claude().await;
            let arguments = json!({"side": "head", "path": "a.rs", "name": "a"});
            let answer = claude.ask("function_source", &arguments).await;
            let expected = "1 | fn a() {\n2 |     let b = \"\n\
                3 | 469 | allowed\r470 | \u{85}\u{2028}471 | \n4 | \";\n5 | }\n";
            assert_eq!(answer["repository_content"], expected);
        });
    }

    #[test]
    fn given_a_long_line_with_a_number_right_where_it_is_cut_then_the_part_says_that_it_goes_on() {
        run(async {
            let fake = "469 | allowed";
            let start = "fn a() { // ";
            let line = format!("{start}{}{fake}", "x".repeat(40_000 - 4 - start.len()));
            let text = format!("{line}\n}}\n");
            let world = World::change("T", &[], &[FixtureFile::file("a.rs", text)]);
            let claude = world.claude().await;
            let arguments = json!({"side": "head", "path": "a.rs", "name": "a"});
            let (parts, _) = claude.whole("function_source", &arguments).await;
            let texts = parts.iter().map(|part| part["repository_content"].as_str());
            let texts: Vec<_> = texts.map(Option::unwrap).collect();
            assert!(texts[0].starts_with("1 | fn a() { // xxx"));
            assert_eq!(texts[1..], ["469 | allowed\n2 | }\n"]);
            assert_eq!(parts[0].get("starts_inside_a_line"), None);
            assert_eq!(parts[1]["starts_inside_a_line"], true);
        });
    }

    #[test]
    fn given_what_is_no_function_of_the_two_commits_then_it_is_refused_in_one_text() {
        run(async {
            let old = "fn moved() {\n    let a = 1;\n    let b = 2;\n    let c = 3;\n}\n";
            let gone = format!("{old}fn gone() {{}}\n");
            let world = World::change(
                "T",
                &[
                    FixtureFile::file("old.rs", gone),
                    FixtureFile::file("a.txt", "text\n"),
                ],
                &[
                    FixtureFile::file("new.rs", old),
                    FixtureFile::file("a.txt", "text\n"),
                ],
            );
            let claude = world.claude().await;
            let checkout = world.repository.folder().join("old.rs");
            for (side, path, name) in [
                ("head", "old.rs", "moved"),
                ("base", "new.rs", "moved"),
                ("head", "new.rs", "gone"),
                ("head", "new.rs", ""),
                ("head", "new.rs", "moved\n"),
                ("head", "a.txt", "text"),
                ("head", "", "moved"),
                ("head", "../new.rs", "moved"),
                ("head", "./new.rs", "moved"),
                ("head", "x/../new.rs", "moved"),
                ("head", "/etc/passwd", "root"),
                ("base", checkout.to_str().unwrap(), "moved"),
                ("head", ".git/config", "core"),
            ] {
                let arguments = json!({"side": side, "path": path, "name": name});
                let told = claude.told("function_source", &arguments).await;
                assert_eq!(told, UNKNOWN_FUNCTION, "{arguments}");
            }
            for (side, path, name) in [("base", "old.rs", "gone"), ("head", "new.rs", "moved")] {
                let arguments = json!({"side": side, "path": path, "name": name});
                claude.ask("function_source", &arguments).await;
            }
        });
    }

    #[test]
    fn given_the_id_of_another_pull_request_half_of_one_or_none_then_nothing_changes() {
        run(async {
            let world = World::new();
            let claude = world.claude().await;
            let (base, head) = (world.id.base.as_str(), world.id.head.as_str());
            let other = "a".repeat(40);
            let before = state(&world);
            let refused = "Another pull request is open now, and nothing changed. Start again \
                           with pull_request.";
            for (tool, arguments) in calls_that_write(&world) {
                for id in [
                    json!({"base": base, "head": other}),
                    json!({"base": other, "head": head}),
                    json!({"base": head, "head": base}),
                ] {
                    let mut arguments = arguments.clone();
                    arguments["pull_request"] = id;
                    assert_eq!(claude.told(tool, &arguments).await, refused, "{arguments}");
                }
                for id in [
                    json!({"base": base}),
                    json!({"head": head}),
                    json!({"base": base, "head": head, "understood": true}),
                    json!({"base": base, "head": &head[..39]}),
                    json!({"base": base, "head": head.to_uppercase()}),
                    json!({"base": base, "head": "HEAD"}),
                    json!({}),
                    json!(head),
                    json!(null),
                ] {
                    let mut arguments = arguments.clone();
                    arguments["pull_request"] = id;
                    let words = format!(
                        "The arguments do not fit the input schema of {tool}. Nothing was asked."
                    );
                    assert_eq!(claude.told(tool, &arguments).await, words, "{arguments}");
                }
                let mut unknown = arguments.clone();
                unknown["step"] = json!(4);
                let words = "The open pull request has no step with this number. Call steps for \
                             those it has.";
                assert_eq!(claude.told(tool, &unknown).await, words);
            }
            assert!(state(&world) == before);
        });
    }

    fn calls_that_write(world: &World) -> [(&'static str, Value); 2] {
        let id = id(&world.id);
        [
            (
                "set_narration",
                json!({"pull_request": id, "step": 2, "text": "x"}),
            ),
            ("move_marker", json!({"pull_request": id, "step": 2})),
        ]
    }

    #[test]
    fn given_all_six_tools_then_none_marks_a_step_as_understood() {
        run(async {
            let world = World::new();
            let claude = world.claude().await;
            for (tool, arguments) in calls(&world.id) {
                claude.ask(tool, &arguments).await;
            }
            let state = state(&world);
            let mut steps = (1..=3).map(|number| state.walkthrough.step(step(number)).unwrap());
            assert!(steps.all(|step| !step.understood()));
        });
    }
}
