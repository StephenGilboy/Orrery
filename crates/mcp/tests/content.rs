//! How a long text is cut into parts.
#![cfg(test)]

use mcp::content::{Content, PART_LIMIT, Part, cut};
use proptest::prelude::*;
use serde_json::{Value, json};
use service::api::queries::Side;
use service::api::{
    CommitId, Function, FunctionId, FunctionLines, LineRange, PullRequestId, QualifiedName,
    RepoPath,
};
use service::socket::FunctionSourceAnswer;

/// All the parts, asked for one at a time as Claude does.
fn parts(text: &str, limit: usize) -> Vec<Part<'_>> {
    let parts: Vec<_> = (1..).map_while(|number| cut(text, limit, number)).collect();
    assert!(parts.iter().all(|part| part.of == parts.len()));
    parts
}

fn texts(text: &str, limit: usize) -> Vec<&str> {
    parts(text, limit).iter().map(|part| part.text).collect()
}

/// As it stands in an answer, without the quotes around it.
fn size(text: &str) -> usize {
    serde_json::to_string(text).unwrap().len() - 2
}

#[test]
fn a_part_ends_with_a_line_and_only_a_longer_line_is_cut_inside() {
    // A newline is two bytes in JSON.
    assert_eq!(texts("ab\ncd\nef\n", 8), ["ab\ncd\n", "ef\n"]);
    assert_eq!(texts("ab\ncd\nef\n", 7), ["ab\n", "cd\n", "ef\n"]);
    assert_eq!(texts("ab\ncd\nef\n", 12), ["ab\ncd\nef\n"]);
    assert_eq!(texts("ab\ncd\nef\n", 11), ["ab\ncd\n", "ef\n"]);
    let long = "a\n0123456789\nb\n";
    assert_eq!(texts(long, 6), ["a\n", "012345", "6789\n", "b\n"]);
    let inside: Vec<_> = parts(long, 6)
        .iter()
        .map(|part| part.starts_inside_a_line)
        .collect();
    assert_eq!(inside, [false, false, true, false]);
}

#[test]
fn a_character_is_never_cut_and_counts_as_json_writes_it() {
    assert_eq!(texts("üüüü", 7), ["üüü", "ü"]);
    assert_eq!(texts("\"\"\"\"", 6), ["\"\"\"", "\""]);
    assert_eq!(texts("\u{1}\u{1}", 11), ["\u{1}", "\u{1}"]);
    assert_eq!(texts("\u{1}\u{1}", 12), ["\u{1}\u{1}"]);
    // Those that JSON has a short form for.
    assert_eq!(texts("\\\r\t\u{8}\u{c}", 10), ["\\\r\t\u{8}\u{c}"]);
}

/// The content for a Function that starts at this line and has this text.
fn of_function(first: u32, text: &str) -> String {
    let commit = |digit: &str| CommitId::new(&digit.repeat(40)).unwrap();
    let count = u32::try_from(text.split_inclusive('\n').count()).unwrap();
    let range = LineRange::new(first, first + (count - 1)).unwrap();
    let id = FunctionId {
        path: RepoPath::new("a.rs").unwrap(),
        name: QualifiedName::new("a").unwrap(),
    };
    let answer = FunctionSourceAnswer {
        pull_request: PullRequestId {
            base: commit("1"),
            head: commit("2"),
        },
        side: Side::Head,
        function: Function {
            id,
            lines: FunctionLines::new(None, None, Some(range)).unwrap(),
            is_test: false,
        },
        text: text.to_owned(),
    };
    Content::of_function(&answer).text().to_owned()
}

#[test]
fn each_line_of_a_function_stands_after_its_number_and_keeps_its_end() {
    assert_eq!(of_function(1, "fn a() {}\n"), "1 | fn a() {}\n");
    assert_eq!(
        of_function(9, "fn a() {\n\n\tb\r\n}\n"),
        "9 | fn a() {\n10 | \n11 | \tb\r\n12 | }\n"
    );
    // The last line of a File need not end.
    assert_eq!(of_function(7, "fn a() {\n}"), "7 | fn a() {\n8 | }");
    assert_eq!(of_function(u32::MAX, "x\n"), "4294967295 | x\n");
}

#[test]
fn a_name_is_a_json_string_wherever_it_stands() {
    let id = json!({"base": "1".repeat(40), "head": "2".repeat(40)});
    let totals = json!({"files": 1, "added": 1, "removed": 1});
    let answer = json!({"pull_request": id, "number": null,
        "title": "t\"\\\n\r\t\u{1b}\u{85}",
        "sections": [{"heading": "h\"\n", "text": "x\n\ny\n\n"}],
        "code": totals, "tests": totals, "paper_trail": totals,
        "problems": [{"what": "w\"\n", "place": "p\"\n", "count": 2}]});
    let content = Content::of_pull_request(&serde_json::from_value(answer).unwrap());
    let lines = [
        r#"Title: "t\"\\\n\r\t\u001b\u0085""#,
        r#"Section "h\"\n":"#,
        "| x",
        "| ",
        "| y",
        r#"Problem: "w\"\n" at "p\"\n", 2 times"#,
    ];
    assert_eq!(content.text(), lines.join("\n") + "\n");
}

#[test]
fn a_file_without_lines_says_why_and_every_name_of_a_step_is_a_json_string() {
    let id = json!({"base": "1".repeat(40), "head": "2".repeat(40)});
    let file =
        |path: &str, lines| json!({"path": path, "status": "Added", "changes": [], "lines": lines});
    let none = [
        "binary",
        "too_large",
        "link",
        "submodule",
        "renamed",
        "mode",
        "empty",
    ];
    let mut files: Vec<_> = none.map(|why| file(why, json!({"no_hunks": why}))).into();
    files.push(file("too much", json!("too_much")));
    files.push(
        json!({"path": "p\"\n", "status": {"Renamed": {"from": "o\"\n"}}, "lines": {"runs": []},
        "changes": [{"function": {"id": {"path": "o\"\n", "name": "f\"\n"},
            "edit": "Removed", "is_test": true, "added": 0, "removed": 2}}]}),
    );
    let change = |name, edit, added, removed| {
        json!({"function": {"id": {"path": "a.rs", "name": name}, "edit": edit,
            "is_test": false, "added": added, "removed": removed}})
    };
    let changes = [change("a", "Added", 1, 0), change("b", "Signature", 2, 1)];
    files.push(
        json!({"path": "a.rs", "status": "Deleted", "lines": {"runs": []},
        "changes": changes}),
    );
    let package = json!({"root": "r\"\n", "name": "n\"\n", "kind": "Npm"});
    let answer = json!({"pull_request": id, "files": files, "annotations": [], "step": {"number": 1, "title": "t",
        "marker": false, "understood": false, "narration": null, "annotations": 0, "package": package}});
    let content = Content::of_step(&serde_json::from_value(answer).unwrap());
    let lines = [
        r#"Package "n\"\n": npm package in "r\"\n""#,
        r#"File "binary": added"#,
        "Its lines are not here: before or after the change it is a binary file.",
        r#"File "too_large": added"#,
        "Its lines are not here: before or after the change it is over 2 MB.",
        r#"File "link": added"#,
        "Its lines are not here: before or after the change it is a symbolic link.",
        r#"File "submodule": added"#,
        "Its lines are not here: before or after the change it is a commit of another repository.",
        r#"File "renamed": added"#,
        "It has no changed lines: it was moved, and its text is the same.",
        r#"File "mode": added"#,
        "It has no changed lines: only its mode changed.",
        r#"File "empty": added"#,
        "It has no lines: it is empty.",
        r#"File "too much": added"#,
        "Its lines are not here: with them the step would be more than Orrery gives in one answer.",
        r#"File "p\"\n": renamed from "o\"\n""#,
        r#"Change 0: test function "f\"\n", removed, +0 -2, at "o\"\n""#,
        r#"File "a.rs": deleted"#,
        r#"Change 0: function "a", added, +1 -0"#,
        r#"Change 1: function "b", signature changed, +2 -1"#,
    ];
    assert_eq!(content.text(), lines.join("\n") + "\n");
}

#[test]
fn an_empty_text_is_one_part_and_there_is_none_before_or_after() {
    let empty = Part {
        text: "",
        of: 1,
        starts_inside_a_line: false,
    };
    assert_eq!(cut("", 6, 1), Some(empty));
    assert_eq!(cut("", 6, 2), None);
    assert_eq!(cut("a", 6, 0), None);
    assert_eq!(cut("a", 6, 2), None);
}

proptest! {
    /// Mostly of what JSON writes in another way than it is, and with lines of all lengths.
    #[test]
    fn for_any_text_the_parts_are_the_whole_and_none_is_over_the_limit(
        text in "([a-c\"\\\\\n\t\r\u{0}\u{1f}\u{7f}ü\u{2028}😀]|\n){0,200}",
        limit in 6_usize..80,
    ) {
        let parts = parts(&text, limit);
        let whole: String = parts.iter().map(|part| part.text).collect();
        prop_assert_eq!(&whole, &text);
        for (at, part) in parts.iter().enumerate() {
            prop_assert!(size(part.text) <= limit);
            prop_assert!(!part.text.is_empty() || text.is_empty());
            let before = at.checked_sub(1).map(|at| parts[at].text);
            let inside = before.is_some_and(|before| !before.ends_with('\n'));
            prop_assert_eq!(part.starts_inside_a_line, inside);
            // It is cut inside a line only if that is over the limit by itself.
            if !part.text.ends_with('\n') && at + 1 < parts.len() {
                prop_assert!(!part.text.contains('\n'));
            }
        }
    }
}

/// An answer to `function_steps` with this inside and this explanation.
fn steps_of(side: &str, inside: Value, explanation: Value) -> Content {
    let id = json!({"base": "1".repeat(40), "head": "2".repeat(40)});
    let answer = json!({"pull_request": id, "function": {"path": "p\"\n.rs", "name": "f\"\n"},
        "side": side, "inside": inside, "explanation": explanation});
    Content::of_function_steps(&serde_json::from_value(answer).unwrap())
}

fn whole(text: &str) -> Value {
    json!({"text": text, "left_out": 0})
}

/// A step on one line that says nothing but its name.
fn step(number: u32, does: &str, name: &str) -> Value {
    json!({"number": number, "within": null, "does": does, "name": whole(name), "first": number,
        "last": number, "bound_to": null, "may_leave": null, "uses": [], "uses_left_out": 0,
        "calls": null, "ways": [], "ways_left_out": 0})
}

fn having(mut step: Value, fields: Value) -> Value {
    for (field, value) in fields.as_object().unwrap() {
        assert!(step.get(field).is_some(), "{field}");
        step[field] = value.clone();
    }
    step
}

#[test]
fn a_function_has_a_record_for_each_input_each_step_and_each_way() {
    let way = |answer: &str, leaves: Value| json!({"answer": whole(answer), "leaves": leaves});
    let inside = json!({"opened": {
        "inputs": [
            {"number": 1, "name": whole("a\"\n"), "written_type": whole("T\"\n")},
            {"number": 2, "name": {"text": "b", "left_out": 7},
                "written_type": {"text": "B", "left_out": 1}},
        ],
        "inputs_left_out": 3,
        "gives": whole("G\"\n"),
        "steps": [
            having(step(1, "decision", "x\"\nStep 9: y"), json!({
                "ways": [way("yes\"\n", json!("call")), way("no", json!(null))],
                "ways_left_out": 4,
            })),
            having(step(2, "action", "put"), json!({
                "within": {"step": 1, "way": 2}, "last": 5, "bound_to": whole("c\"\n"),
                "may_leave": "catch", "uses": [{"input": 2}, {"step": 1}], "uses_left_out": 6,
                "calls": {"in_this_file": "g\"\n"},
            })),
            having(step(3, "loop", "for"), json!({"within": {"step": 2, "way": null}})),
        ],
    }});
    let text = steps_of("head", inside, json!("none"));
    let lines = [
        r#"Function "f\"\n" in "p\"\n.rs", as it is after the change"#,
        r#"Input 1: "a\"\n", type "T\"\n""#,
        r#"Input 2: "b" (and 7 characters more), type "B" (and 1 character more)"#,
        "Not listed: 3 more inputs",
        r#"Gives "G\"\n""#,
        r#"Step 1: decision "x\"\nStep 9: y", line 1"#,
        r#"Way 1 of step 1: "yes\"\n", to the end of the call"#,
        r#"Way 2 of step 1: "no""#,
        "Not listed: 4 more ways of step 1",
        concat!(
            r#"Step 2 in way 2 of step 1: action "put", lines 2 to 5, kept as "c\"\n", "#,
            r#"may leave to the catch, uses input 2, step 1 and 6 more, calls "g\"\n" in this file"#
        ),
        r#"Step 3 in step 2: loop "for", line 3"#,
    ];
    assert_eq!(text.text(), lines.join("\n") + "\n");
}

#[test]
fn each_word_of_a_step_has_one_of_its_own() {
    let steps = |all: Vec<Value>| {
        let inside = json!({"opened": {"inputs": [], "inputs_left_out": 0, "gives": null,
            "steps": all}});
        let content = steps_of("base", inside, json!("none"));
        let records: Vec<_> = content.text().lines().map(str::to_owned).collect();
        assert!(
            records[0].ends_with(", removed, as it was before"),
            "{records:?}"
        );
        records[1..].to_vec()
    };
    let does = [
        "decision",
        "filter",
        "list_call",
        "loop",
        "reduce",
        "action",
    ];
    let words = [
        "decision",
        "filter",
        "list call",
        "loop",
        "reduce",
        "action",
    ];
    let given = steps(does.map(|does| step(1, does, "a")).into());
    assert_eq!(
        given,
        words.map(|word| format!("Step 1: {word} \"a\", line 1"))
    );

    let leaves = [
        "call", "callback", "round", "loop", "switch", "block", "catch",
    ];
    let words = [
        "the end of the call",
        "the end of the closure",
        "the next round",
        "behind the loop",
        "behind the switch",
        "behind the block",
        "the catch",
    ];
    let given = leaves.map(|to| having(step(1, "action", "a"), json!({"may_leave": to})));
    let words = words.map(|word| format!("Step 1: action \"a\", line 1, may leave to {word}"));
    assert_eq!(steps(given.into()), words);

    let calls = ["in_this_function", "imported", "not_known"];
    let words = [
        "a function inside this one",
        "something imported",
        "something, and nobody knows where it is",
    ];
    let given = calls.map(|calls| having(step(1, "action", "a"), json!({"calls": calls})));
    let words = words.map(|word| format!("Step 1: action \"a\", line 1, calls {word}"));
    assert_eq!(steps(given.into()), words);
}

#[test]
fn a_function_without_steps_says_why() {
    for (why, words) in [
        (
            "no_such_function",
            "It has no steps here: its file has no such function.",
        ),
        ("no_body", "It has no steps: it has no body."),
        (
            "not_understood",
            "It has no steps here: its code can't be understood.",
        ),
        (
            "too_many_steps",
            "It has no steps here: it has more than 2,000.",
        ),
        (
            "too_deep",
            "It has no steps here: they stand in each other too deep.",
        ),
        (
            "too_much_used",
            "It has no steps here: they use too much of each other.",
        ),
    ] {
        let content = steps_of("head", json!({"not_opened": why}), json!("does_not_fit"));
        let records: Vec<_> = content.text().lines().collect();
        assert_eq!(records[1..], [words]);
    }
    let nothing = json!({"opened": {"inputs": [], "inputs_left_out": 0, "gives": null,
        "steps": []}});
    let content = steps_of("head", nothing, json!("none"));
    assert_eq!(content.text().lines().count(), 1);
}

/// What a program wrote is not from the Repository, and has to stand under its flag (D-99).
#[test]
fn the_functions_that_an_explanation_names_come_last_and_its_words_not_at_all() {
    let inside = json!({"opened": {"inputs": [], "inputs_left_out": 0, "gives": null,
        "steps": [step(1, "action", "a")]}});
    let explanation = json!({"whole": {
        "steps": [{"number": 1, "line": "words", "ends": "words", "holds": "words", "calls": 1}],
        "inputs": [{"number": 1, "holds": "words"}], "route": [2],
        "named": [{"path": "a\"\n", "name": "b\"\n"}, {"path": "c", "name": "d"}],
        "by": "words", "generated": true,
    }});
    let without = steps_of("head", inside.clone(), json!("none"));
    let with = steps_of("head", inside, explanation);
    let named = with.text().strip_prefix(without.text()).unwrap();
    assert_eq!(
        named,
        "Named 1: \"b\\\"\\n\" in \"a\\\"\\n\"\nNamed 2: \"d\" in \"c\"\n"
    );
    assert!(!with.text().contains("words"));
}

/// A step whose ways don't fit is cut between two, and the next part says its number again.
#[test]
fn the_parts_of_a_long_function_end_with_a_record_and_are_together_the_whole() {
    let way = json!({"answer": {"text": "\u{1}".repeat(200), "left_out": 1}, "leaves": "call"});
    let steps: Vec<_> = (1..=15)
        .map(|n| {
            having(
                step(n, "decision", "a"),
                json!({"ways": vec![way.clone(); 100]}),
            )
        })
        .collect();
    let inside = json!({"opened": {"inputs": [], "inputs_left_out": 0, "gives": null,
        "steps": steps}});
    let content = steps_of("head", inside, json!("none"));
    let parts = parts(content.text(), PART_LIMIT);
    assert!(parts.len() > 30, "{}", parts.len());
    let mut all = String::new();
    for part in &parts {
        assert!(size(part.text) <= PART_LIMIT);
        assert!(!part.starts_inside_a_line && part.text.ends_with('\n'));
        all.push_str(part.text);
    }
    assert_eq!(all, content.text());
    let starts = parts.iter().filter(|part| part.text.starts_with("Way "));
    assert!(starts.clone().count() > 15);
    assert!(
        starts
            .clone()
            .all(|part| part.text.lines().next().unwrap().contains(" of step "))
    );
}
