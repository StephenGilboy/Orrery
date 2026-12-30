//! Claude's explanations of the steps of a Function (D-185, D-201, D-204): STO-0006.

use std::sync::Arc;

use super::*;
use core_rules::model::{FunctionId, QualifiedName};
use core_rules::walk::{ExplanationText, FunctionExplanation, NarratorName};
use serde_json::{Value, json};
use store::state::{ExplanationNotKept, KeptExplanation};

fn function(path: &str, name: &str) -> FunctionId {
    FunctionId {
        path: RepoPath::new(path).unwrap(),
        name: QualifiedName::new(name).unwrap(),
    }
}

/// Its JSON, with one line that has these words. Only the state file has explanations in it that
/// nobody holds against a version, so that is how they are made here.
fn stored(path: &str, name: &str, words: &str) -> Value {
    let step = json!({
        "number": 7, "name": words, "line": words, "ends": null, "holds": words,
        "calls": {"path": path, "name": words},
    });
    json!({
        "function": {"path": path, "name": name}, "side": "head", "steps": [step],
        "inputs": [{"number": 3, "name": words, "holds": words}],
        "route": [{"path": path, "name": format!("{name} {words}")}], "by": NarratorName::new(words),
        "generated": true,
    })
}

fn read(json: Value) -> FunctionExplanation {
    serde_json::from_value(json).unwrap()
}

pub fn explained(path: &str, name: &str, words: &str) -> FunctionExplanation {
    read(stored(path, name, words))
}

/// With as much as one can hold, in letters of four bytes.
fn largest(name: &str, side: &str) -> FunctionExplanation {
    let text = |text: ExplanationText| "𝄞".repeat(text.limit());
    let place = |n: usize| json!({"path": format!("{}/{n}", "𝄞".repeat(20)), "name": "f"});
    let steps = (1..=FunctionExplanation::MOST_STEPS).map(|n| {
        json!({
            "number": n, "name": "𝄞".repeat(100), "line": text(ExplanationText::Line),
            "ends": text(ExplanationText::Ends), "holds": text(ExplanationText::Holds),
            "calls": place(n),
        })
    });
    let inputs = (1..=FunctionExplanation::MOST_INPUTS).map(
        |n| json!({"number": n, "name": "𝄞".repeat(100), "holds": text(ExplanationText::Holds)}),
    );
    let route = (1..=FunctionExplanation::LONGEST_ROUTE).map(place);
    read(json!({
        "function": {"path": "src/a.rs", "name": name}, "side": side,
        "steps": steps.collect::<Vec<_>>(), "inputs": inputs.collect::<Vec<_>>(),
        "route": route.collect::<Vec<_>>(), "by": "𝄞".repeat(100), "generated": true,
    }))
}

fn whole(one: &FunctionExplanation) -> KeptExplanation {
    KeptExplanation::Whole(Arc::new(one.clone()))
}

/// This one stands at its Function.
pub fn has(state: &State, of: &PullRequestId, one: &FunctionExplanation) {
    let all = state.explanations(of).unwrap();
    assert_eq!(all.get(one.function()), Some(&whole(one)));
}

fn keep(state: &mut State, of: &PullRequestId, one: &FunctionExplanation) {
    assert_eq!(state.keep_explanation(of, one), Ok(()));
}

/// Runs this on the file, where it has to change one row.
fn change(folder: &Folder, sql: &str) {
    assert_eq!(folder.sqlite().execute(sql, []).unwrap(), 1, "{sql}");
}

/// One for each of 200 Functions, `f0` to `f199`.
fn full(state: &mut State, of: &PullRequestId) -> Vec<FunctionExplanation> {
    let all = (0..State::MOST_EXPLANATIONS).map(|n| explained("a.rs", &format!("f{n}"), "It."));
    let all: Vec<_> = all.collect();
    for one in &all {
        keep(state, of, one);
    }
    all
}

#[test]
fn a_new_file_has_no_explanation_and_counts_none() {
    let (folder, id) = (Folder::new(), pull_request('a', 'b'));
    let state = folder.open();
    let given = state.explanations(&id).unwrap();
    assert_eq!(given.get(&function("a.rs", "f")), None);
    assert_eq!(state.count_explanations(&id), Ok(0));
}

#[test]
fn an_explanation_at_every_limit_comes_back_after_a_restart_for_the_head_and_for_the_base() {
    let (folder, id) = (Folder::new(), pull_request('a', 'b'));
    let (head, base) = (largest("new", "head"), largest("gone", "base"));
    // The least that one can be.
    let mut route_alone = stored("b.rs", "f", "g");
    for list in ["steps", "inputs"] {
        route_alone[list] = json!([]);
    }
    route_alone["by"] = Value::Null;
    let least = read(route_alone);
    let mut state = folder.open();
    for one in [&head, &base, &least] {
        keep(&mut state, &id, one);
    }
    drop(state);
    let state = folder.open();
    for one in [&head, &base, &least] {
        has(&state, &id, one);
    }
    assert_eq!((head.side(), base.side()), (Side::Head, Side::Base));
    let by = head.by().map(|by| by.as_str().chars().count());
    assert_eq!((by, least.by()), (Some(100), None));
    assert_eq!(state.count_explanations(&id), Ok(3));
}

#[test]
fn each_pull_request_and_each_function_keeps_its_own() {
    let folder = Folder::new();
    let mut state = folder.open();
    // They share a Commit, or have the two the other way round.
    let ids = [('a', 'b'), ('a', 'c'), ('c', 'b'), ('b', 'a')];
    let ids = ids.map(|(base, head)| pull_request(base, head));
    let places = [
        ("a.rs", "f"),
        ("a.rs", "F"),
        ("A.rs", "f"),
        ("a.rs", "g"),
        ("b.rs", "f"),
        ("a.rs", "f "),
    ];
    let made = |nth: usize| {
        places.map(|(path, name)| explained(path, name, &format!("{nth} {path} {name}")))
    };
    for (nth, id) in ids.iter().enumerate() {
        for one in made(nth) {
            keep(&mut state, id, &one);
        }
    }
    let state = folder.open();
    for (nth, id) in ids.iter().enumerate() {
        for one in made(nth) {
            has(&state, id, &one);
        }
        assert_eq!(state.count_explanations(id), Ok(places.len()));
    }
    let other = pull_request('c', 'a');
    let given = state.explanations(&other).unwrap();
    assert_eq!(given.get(&function("a.rs", "f")), None);
    assert_eq!(state.count_explanations(&other), Ok(0));
}

#[test]
fn a_second_one_takes_the_place_of_the_first_also_if_it_is_of_the_other_side() {
    let (folder, id) = (Folder::new(), pull_request('a', 'b'));
    let mut state = folder.open();
    let first = explained("a.rs", "f", "First.");
    let other = explained("a.rs", "g", "Other.");
    keep(&mut state, &id, &first);
    keep(&mut state, &id, &other);
    let mut base = stored("a.rs", "f", "Third.");
    base["side"] = json!("base");
    for next in [explained("a.rs", "f", "Second."), read(base), first] {
        keep(&mut state, &id, &next);
        has(&state, &id, &next);
        has(&folder.open(), &id, &next);
        has(&state, &id, &other);
        assert_eq!(state.count_explanations(&id), Ok(2));
    }
}

#[test]
fn given_200_when_one_comes_for_another_function_then_it_is_refused_and_the_200_stay() {
    let (folder, id) = (Folder::new(), pull_request('a', 'b'));
    let mut state = folder.open();
    let all = full(&mut state, &id);
    assert_eq!(all.len(), 200);
    let more = explained("b.rs", "f0", "One more.");
    let refused = state.keep_explanation(&id, &more);
    assert_eq!(refused, Err(ExplanationNotKept::TooMany));
    assert!(ExplanationNotKept::TooMany.to_string().contains("200"));

    let state = folder.open();
    assert_eq!(state.count_explanations(&id), Ok(200));
    for one in &all {
        has(&state, &id, one);
    }
    let given = state.explanations(&id).unwrap();
    assert_eq!(given.get(more.function()), None);
}

#[test]
fn given_200_then_each_can_be_replaced_and_another_pull_request_can_have_one() {
    let (folder, id) = (Folder::new(), pull_request('a', 'b'));
    let mut state = folder.open();
    full(&mut state, &id);
    // One that can't be read counts, and gives way as any other.
    change(
        &folder,
        "UPDATE explanations SET explanation = 'x' WHERE name = 'f7'",
    );
    let more = state.keep_explanation(&id, &explained("a.rs", "f200", "It."));
    assert_eq!(more, Err(ExplanationNotKept::TooMany));
    for name in ["f7", "f199"] {
        let new = explained("a.rs", name, "New.");
        keep(&mut state, &id, &new);
        has(&state, &id, &new);
    }
    assert_eq!(state.count_explanations(&id), Ok(200));
    let (other, one) = (pull_request('a', 'c'), explained("a.rs", "f200", "It."));
    keep(&mut state, &other, &one);
    has(&state, &other, &one);
}

#[test]
fn given_four_that_write_at_once_then_200_are_there_and_the_rest_were_refused() {
    let (folder, id) = (Folder::new(), pull_request('a', 'b'));
    let start = Barrier::new(4);
    // Opened out here, since a thread that fails before the barrier leaves the others waiting.
    let writers = ["a", "b", "c", "d"].map(|writer| (writer, folder.open()));
    let refused: usize = thread::scope(|scope| {
        let threads = writers.map(|(writer, mut state)| {
            let (start, id) = (&start, &id);
            scope.spawn(move || {
                start.wait();
                let refused = (0..60).filter(|n| {
                    let one = explained(writer, &format!("f{n}"), "It.");
                    match state.keep_explanation(id, &one) {
                        Err(ExplanationNotKept::TooMany) => true,
                        kept => kept.map(|()| false).unwrap(),
                    }
                });
                refused.count()
            })
        });
        threads.into_iter().map(|one| one.join().unwrap()).sum()
    });
    assert_eq!(refused, 40);
    assert_eq!(folder.open().count_explanations(&id), Ok(200));
}

#[test]
fn given_one_that_sqlite_refuses_when_it_is_kept_then_what_was_there_stays() {
    let (folder, id) = (Folder::new(), pull_request('a', 'b'));
    let mut state = folder.open();
    let first = explained("a.rs", "f", "First.");
    keep(&mut state, &id, &first);
    for what in ["UPDATE", "INSERT"] {
        let refuse = format!(
            "CREATE TRIGGER t{what} AFTER {what} ON explanations
            BEGIN SELECT RAISE(ABORT, 'refused'); END"
        );
        folder.sqlite().execute_batch(&refuse).unwrap();
    }
    for name in ["f", "g"] {
        let given = state.keep_explanation(&id, &explained("a.rs", name, "Second."));
        let Err(ExplanationNotKept::State(error)) = given else {
            panic!("{given:?}");
        };
        assert_eq!(unavailable::<()>(Err(error)), folder.0);
    }
    has(&state, &id, &first);
    assert_eq!(state.count_explanations(&id), Ok(1));
}

#[test]
fn an_explanation_and_the_events_leave_each_other_alone() {
    let folder = filled();
    let (id, events) = marked();
    let slots = folder.open().slots().unwrap();
    let one = explained("a.rs", "f", "It.");
    keep(&mut folder.open(), &id, &one);
    let mut state = folder.open();
    assert_eq!(events_of(&state, &id), events);
    assert_eq!(state.slots().unwrap(), slots);
    state.add(&id, &events).unwrap();
    has(&state, &id, &one);
}

#[test]
fn the_file_itself_refuses_a_second_one_for_a_function() {
    let (folder, id) = (Folder::new(), pull_request('a', 'b'));
    keep(&mut folder.open(), &id, &explained("a.rs", "f", "It."));
    let again = "INSERT INTO explanations
        SELECT base, head, path, name, 'another' FROM explanations";
    assert!(folder.sqlite().execute(again, []).is_err());
}

mod unreadable {
    use super::*;

    /// After this change to the file, the one of `a.rs` and `secret f` can't be read. It counts,
    /// the other one is whole, nothing of it is logged, and a new one takes its place.
    fn cant_be_read(sql: &str) {
        listen();
        let (folder, id) = (Folder::new(), pull_request('a', 'b'));
        let mut state = folder.open();
        let one = explained("a.rs", "secret f", "secret");
        let other = explained("a.rs", "g", "It.");
        keep(&mut state, &id, &one);
        keep(&mut state, &id, &other);
        change(&folder, sql);
        let given = state.explanations(&id).unwrap();
        assert_eq!(
            given.get(one.function()),
            Some(&KeptExplanation::Unreadable),
            "{sql}"
        );
        let line = format!("WARN an explanation can't be read folder={:?}", folder.0);
        assert_eq!(lines_about(&folder.0), [line], "{sql}");
        has(&state, &id, &other);
        assert_eq!(state.count_explanations(&id), Ok(2), "{sql}");
        keep(&mut state, &id, &one);
        has(&folder.open(), &id, &one);
        assert_eq!(state.count_explanations(&id), Ok(2), "{sql}");
    }

    #[test]
    fn given_one_that_breaks_a_rule_of_the_core_then_it_is_told_apart_and_nothing_is_logged() {
        for (from, to) in [
            // What serde says of this one has the text in it.
            (r#""number":7"#, r#""number":"secret""#),
            (r#""number":7"#, r#""number":0"#),
            (r#""generated":true"#, r#""generated":false"#),
            (r#""side":"head""#, r#""side":"secret""#),
            (r#""ends":null,"#, ""),
            (r#""line":"secret""#, r#""line":"""#),
            ("{", "secret"),
        ] {
            let sql = format!(
                "UPDATE explanations SET explanation = replace(explanation, '{from}', '{to}')
                WHERE name = 'secret f' AND instr(explanation, '{from}') > 0"
            );
            cant_be_read(&sql);
        }
    }

    #[test]
    fn given_one_that_is_no_text_then_the_file_can_still_be_used() {
        cant_be_read(
            "UPDATE explanations SET explanation = CAST(x'ff' AS TEXT) WHERE name = 'secret f'",
        );
    }

    /// A wrong letter would put its lines at another Function's steps.
    #[test]
    fn given_one_of_another_function_than_its_row_says_then_it_isnt_given() {
        for (from, to) in [
            (
                r#"{"path":"a.rs","name":"secret f"}"#,
                r#"{"path":"b.rs","name":"secret f"}"#,
            ),
            (
                r#"{"path":"a.rs","name":"secret f"}"#,
                r#"{"path":"a.rs","name":"secret e"}"#,
            ),
        ] {
            cant_be_read(&format!(
                "UPDATE explanations SET explanation = replace(explanation, '{from}', '{to}')
                WHERE name = 'secret f' AND instr(explanation, '{from}') > 0"
            ));
        }
    }

    /// Nobody can ask for one there. Those of real Functions are given as they are.
    #[test]
    fn given_a_row_in_a_place_that_no_function_can_have_then_the_others_are_given() {
        for (column, to) in [
            ("path", "'../a.rs'"),
            ("path", "''"),
            ("path", "CAST(x'ff' AS TEXT)"),
            ("name", "''"),
            ("name", "CAST(x'ff' AS TEXT)"),
        ] {
            listen();
            let (folder, id) = (Folder::new(), pull_request('a', 'b'));
            let mut state = folder.open();
            keep(&mut state, &id, &explained("a.rs", "secret", "secret"));
            let other = explained("a.rs", "g", "It.");
            keep(&mut state, &id, &other);
            let sql = format!("UPDATE explanations SET {column} = {to} WHERE name = 'secret'");
            change(&folder, &sql);
            let all = state.explanations(&id).unwrap();
            assert_eq!(all, [(other.function().clone(), whole(&other))].into());
            let line = format!("WARN an explanation can't be read folder={:?}", folder.0);
            assert_eq!(lines_about(&folder.0), [line], "{sql}");
            assert_eq!(state.count_explanations(&id), Ok(2));
        }
    }

    #[test]
    fn given_a_row_whose_function_was_changed_then_neither_function_gets_its_lines() {
        for (column, place) in [("path", ("b.rs", "f")), ("name", ("a.rs", "g"))] {
            let (folder, id) = (Folder::new(), pull_request('a', 'b'));
            let mut state = folder.open();
            keep(&mut state, &id, &explained("a.rs", "f", "It."));
            let to = if column == "path" { place.0 } else { place.1 };
            change(
                &folder,
                &format!("UPDATE explanations SET {column} = '{to}'"),
            );
            let was = state.explanations(&id).unwrap();
            assert_eq!(was.get(&function("a.rs", "f")), None);
            let is = state.explanations(&id).unwrap();
            assert_eq!(
                is.get(&function(place.0, place.1)),
                Some(&KeptExplanation::Unreadable),
                "{column}"
            );
        }
    }
}

mod security {
    use super::*;

    #[test]
    fn given_one_that_reads_like_sql_or_has_odd_characters_then_it_comes_back_as_it_was() {
        let folder = filled();
        let (id, events) = marked();
        let mut state = folder.open();
        let sql = "'); DELETE FROM events; DROP TABLE explanations;--\n\"";
        // No path has a NUL in it.
        let odd = " a\r\n\u{202e}\u{1b}[31m\\u0000\u{feff}𝄞\" ";
        let with_nul = format!("{odd}\0b");
        let all = [
            explained(sql, sql, sql),
            explained(odd, &with_nul, &with_nul),
            explained(odd, &format!("{odd}\0c"), "It."),
        ];
        for one in &all {
            keep(&mut state, &id, one);
        }
        let state = folder.open();
        for one in &all {
            has(&state, &id, one);
        }
        assert_eq!(state.count_explanations(&id), Ok(all.len()));
        assert_eq!(events_of(&state, &id), events);
    }

    #[test]
    fn a_flood_of_the_largest_for_one_function_leaves_the_last_and_every_mark() {
        let folder = filled();
        let (id, events) = marked();
        let mut state = folder.open();
        let largest = [largest("f", "head"), largest("f", "base")];
        for turn in 0..100 {
            keep(&mut state, &id, &largest[turn % 2]);
        }
        has(&state, &id, &largest[1]);
        assert_eq!(state.count_explanations(&id), Ok(1));
        assert_eq!(events_of(&state, &id), events);
        assert!(fs::metadata(folder.at(FILE)).unwrap().len() < 1_000_000);
    }
}

proptest! {
    #[test]
    fn any_that_are_kept_are_the_last_of_their_functions(
        given in prop::collection::vec(("[ab]", "[fg]", "\\PC{0,9}x"), 0..12),
    ) {
        let (folder, id) = (Folder::new(), pull_request('a', 'b'));
        let mut last = std::collections::BTreeMap::new();
        let mut state = folder.open();
        for (path, name, words) in &given {
            let one = explained(path, name, words);
            keep(&mut state, &id, &one);
            last.insert((path, name), one);
        }
        let state = folder.open();
        prop_assert_eq!(state.count_explanations(&id), Ok(last.len()));
        let all = last.values().map(|one| (one.function().clone(), whole(one)));
        prop_assert_eq!(state.explanations(&id), Ok(all.collect()));
    }
}
