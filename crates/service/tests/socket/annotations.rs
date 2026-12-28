//! What is said about a few lines of a Step goes over the socket and comes back (D-154, D-159).

use core_rules::walk::{AnnotationDraft, EventKind, EventTime, Narration};

use super::*;

const BEHAVIOUR: &str = "crates/lending/tests/loans_behaviour.rs";

/// About these lines of a File in the head, all of them.
fn on(path: &str, first: u32, last: u32) -> Value {
    json!({"side": "head", "path": path, "first": first, "last": last, "part": null,
        "words": "Why."})
}

/// About this part of line 24 of `loans.rs`, which is `    days_late.div_ceil(7) * 50`.
fn part(text: &str) -> Value {
    with(&on(LOANS, 24, 24), "part", json!(text))
}

fn explain(world: &World, number: u32, annotations: &[Value]) -> Value {
    json!({"message": "set_narration", "pull_request": world.id(), "step": number,
        "text": "What for.", "by": "Claude", "annotations": annotations})
}

/// What `step` says of the first Step.
fn told(world: &World) -> Value {
    let answer = world.ask(&json!({"message": "step", "step": 1}));
    answer["answer"]["step"].clone()
}

/// Without a place, as one that isn't about lines of its Step.
fn nowhere(words: &str, line: u32) -> Value {
    json!({"words": words, "side": "head", "first": line, "last": line, "file": null,
        "part": null})
}

#[test]
fn step_gives_them_back_in_their_order_with_the_places_of_their_files_and_parts() {
    let world = World::new();
    let base = with(&on(BEHAVIOUR, 11, 13), "side", json!("base"));
    let annotations = [
        with(
            &on("web/packages/lending/test/policy.test.ts", 3, 5),
            "words",
            json!("Six."),
        ),
        with(&base, "words", json!("\u{202e}<b>Seven</b>\n")),
        with(&on(BEHAVIOUR, 11, 11), "part", json!("a_book")),
    ];
    let changed = world.ask(&explain(&world, 2, &annotations));
    let state = &changed["answer"]["changed"]["step"];
    let narration = json!({"text": "What for.", "by": "Claude", "generated": true});
    assert_eq!(state["narration"], narration, "{changed}");
    assert_eq!(state["annotations"], 3);

    let given = world.ask(&json!({"message": "step", "step": 2}));
    let given = &given["answer"]["step"];
    assert_eq!(given["step"], *state);
    let expected = json!([
        {"words": "Six.", "side": "head", "first": 3, "last": 5, "file": 3, "part": null},
        {"words": "\u{202e}<b>Seven</b>\n", "side": "base", "first": 11, "last": 13, "file": 0,
            "part": null},
        {"words": "Why.", "side": "head", "first": 11, "last": 11, "file": 0,
            "part": {"first": 4, "last": 9}},
    ]);
    assert_eq!(given["annotations"], expected);
    let paths = [&given["files"][3]["path"], &given["files"][0]["path"]];
    assert_eq!(
        paths,
        ["web/packages/lending/test/policy.test.ts", BEHAVIOUR]
    );

    let steps = world.ask(&json!({"message": "steps"}));
    let steps = steps["answer"]["steps"]["steps"].as_array().unwrap();
    let counts: Vec<_> = steps
        .iter()
        .map(|one| &one["step"]["annotations"])
        .collect();
    assert_eq!(counts, [0, 3, 0]);
    // The other Steps have none, and one that is explained anew loses those it had.
    assert_eq!(told(&world)["annotations"], json!([]));
    let changed = world.ask(&explain(&world, 2, &[]));
    assert_eq!(changed["answer"]["changed"]["step"]["annotations"], 0);
    let given = world.ask(&json!({"message": "step", "step": 2}));
    assert_eq!(given["answer"]["step"]["annotations"], json!([]));
}

#[test]
fn each_kind_of_refusal_has_its_reason_and_the_number_of_the_first_that_is_wrong() {
    let world = World::new();
    world.ask(&explain(&world, 1, &[on(LOANS, 1, 1)]));
    let words = |words: &str| with(&on(LOANS, 1, 1), "words", json!(words));
    let several = with(&on(LOANS, 24, 25), "part", json!("}"));
    for (wrong, reason, why) in [
        (words(" "), Reason::AnnotationWords, "its words are empty"),
        (
            words(&"\u{1f4da}".repeat(301)),
            Reason::AnnotationWords,
            "its words have 301 characters, and 300 is the most",
        ),
        (on(LOANS, 2, 1), Reason::AnnotationLines, "it has no lines"),
        (on(LOANS, 0, 1), Reason::AnnotationLines, "it has no lines"),
        (
            on(LOANS, 1, 21),
            Reason::AnnotationLines,
            "it has 21 lines, and 20 is the most",
        ),
        (
            on("a//b", 1, 1),
            Reason::AnnotationNotInStep,
            "no File can have its path",
        ),
        (
            on("Cargo.toml", 1, 1),
            Reason::AnnotationNotInStep,
            "its lines are not all in a File that this Step changes",
        ),
        (
            on(LOANS, 26, 26),
            Reason::AnnotationNotInStep,
            "its lines are not all in a File that this Step changes",
        ),
        (
            several,
            Reason::AnnotationPart,
            "it has a part of a line, and more than one line",
        ),
        (
            part(""),
            Reason::AnnotationPart,
            "its part of a line is empty",
        ),
        (
            part(&"x".repeat(201)),
            Reason::AnnotationPart,
            "its part of a line has 201 characters, and 200 is the most",
        ),
        (
            part("weeks"),
            Reason::AnnotationPartNotOnce,
            "its part of a line is not there, or more than once",
        ),
        (
            part("e"),
            Reason::AnnotationPartNotOnce,
            "its part of a line is not there, or more than once",
        ),
    ] {
        // After it comes one that is wrong in what is looked at before.
        for number in [1, 3, 7] {
            let mut all = vec![on(LOANS, 1, 1); number - 1];
            all.extend([wrong.clone(), words("")]);
            let refusal = world.refused(&bytes(&explain(&world, 1, &all)));
            let expected = Refusal {
                annotation: Some(number),
                ..Refusal::new(reason, format!("Annotation {number}: {why}"))
            };
            assert_eq!(refusal, expected);
        }
    }
    let refusal = world.refused(&bytes(&explain(&world, 1, &vec![words(""); 9])));
    let why = "the Narration has 9 Annotations, and 8 is the most";
    assert_eq!(refusal, Refusal::new(Reason::TooManyAnnotations, why));
    // The text comes first.
    let empty = with(&explain(&world, 1, &[words("")]), "text", json!(""));
    assert_eq!(world.refused(&bytes(&empty)).reason, Reason::NarrationEmpty);

    let answer = world.ask(&explain(&world, 1, &[on(LOANS, 1, 1), part("weeks")]));
    let expected = json!({"refused": {"reason": "annotation_part_not_once", "annotation": 2,
        "words": "Annotation 2: its part of a line is not there, or more than once"}});
    assert_eq!(answer, expected);
}

#[test]
fn those_of_a_file_that_cant_be_read_are_refused_as_failed_without_a_number() {
    let text = "fn one() {}\n";
    let world = World::change(&[], &[FixtureFile::file("one.rs", text)]);
    let blob = world.repository.object(ObjectKind::Blob, text.as_bytes());
    world.repository.remove(&blob.unwrap()).unwrap();
    let refusal = world.refused(&bytes(&explain(&world, 1, &[on("one.rs", 1, 1)])));
    let told = (refusal.reason, refusal.annotation);
    assert_eq!(told, (Reason::Failed, None));
}

/// By another program, or by an Orrery that makes other Steps of the same Pull request.
#[test]
fn those_that_were_stored_and_dont_stand_in_the_step_have_no_place_and_fail_nothing() {
    let world = World::new();
    let draft = |words: &str, path: &str, line, part: Option<&str>| AnnotationDraft {
        side: Side::Head,
        path: path.to_owned(),
        first: line,
        last: line,
        part: part.map(str::to_owned),
        words: words.to_owned(),
    };
    let drafts = vec![
        draft("elsewhere", BEHAVIOUR, 1, None),
        draft("past the end", LOANS, 26, None),
        draft("past the end, a part", LOANS, 26, Some("days_late")),
        draft("twice", LOANS, 24, Some("d")),
        draft("good", LOANS, 24, Some("days_late")),
    ];
    let narration = Narration::with_annotations("Old.".to_owned(), drafts, "n");
    let state = world.service.pull_request().unwrap();
    let key = state.walkthrough.steps()[0].key().clone();
    let event = Event {
        at: EventTime::from_millis(1),
        kind: EventKind::NarrationSet {
            key,
            narration: narration.unwrap(),
        },
    };
    let data = DataFolder::at(&world.folder.0).unwrap();
    let checkout = world.repository.folder();
    let files = data.of_repository(checkout).unwrap();
    let mut file = State::open(&files, checkout).unwrap().state;
    file.add(&world.id, [&event]).unwrap();
    drop(file);
    let world = world.opened();

    let given = told(&world);
    assert_eq!(given["step"]["annotations"], 5);
    let good = json!({"words": "good", "side": "head", "first": 24, "last": 24, "file": 0,
        "part": {"first": 5, "last": 13}});
    let expected = json!([
        nowhere("elsewhere", 1),
        nowhere("past the end", 26),
        nowhere("past the end, a part", 26),
        nowhere("twice", 24),
        good,
    ]);
    assert_eq!(given["annotations"], expected);
    assert!(given["files"][0]["lines"]["runs"].is_array());
}

mod security {
    use super::*;

    #[test]
    fn given_a_list_of_the_wrong_form_then_neither_the_answer_nor_the_log_holds_what_was_in_it() {
        listen();
        let world = World::new();
        let good = with(&on("secret.rs", 7777, 7777), "words", json!("secret"));
        let good = with(&good, "part", json!("secret"));
        let mut lists = vec![
            json!(null),
            json!("secret"),
            json!({"secret": 7777}),
            json!([good, "secret"]),
            json!([good, null]),
            json!([with(&good, "secret", json!("secret"))]),
        ];
        for field in ["side", "path", "first", "last", "part", "words"] {
            lists.push(json!([good, without(&good, field)]));
            for wrong in [json!(["secret"]), json!(true), json!(-7777), json!(7777.5)] {
                lists.push(json!([with(&good, field, wrong)]));
            }
        }
        for field in ["side", "first", "last"] {
            lists.push(json!([with(&good, field, json!("secret"))]));
        }
        lists.push(json!([with(&good, "first", json!(77_777_777_777_u64))]));
        let start = lines().len();
        for list in lists {
            let message = with(&explain(&world, 1, &[]), "annotations", list);
            let refusal = world.refused(&bytes(&message));
            let words = "annotations is no list of what set_narration takes there";
            assert_eq!(
                refusal,
                Refusal::new(Reason::NotAMessage, words),
                "{message}"
            );
        }
        // A field that is there twice is told by its own name.
        let message = explain(&world, 1, std::slice::from_ref(&good)).to_string();
        let twice = message.replacen(r#""side""#, r#""side":"base","side""#, 1);
        assert_ne!(twice, message);
        let refusal = world.refused(twice.as_bytes());
        assert_eq!(refusal.reason, Reason::NotAMessage);
        assert!(!refusal.words.contains("secret"), "{}", refusal.words);
        for line in lines().split_off(start) {
            assert!(!line.contains("secret") && !line.contains("7777"), "{line}");
        }
    }

    #[test]
    fn given_a_refused_one_then_the_answer_holds_no_part_words_path_or_line() {
        let world = World::new();
        let secret = |path: &str, line, part: &str| {
            let one = with(&on(path, line, line), "part", json!(part));
            with(&one, "words", json!("secretwords"))
        };
        for wrong in [
            secret(LOANS, 24, "secretpart"),
            secret(LOANS, 7777, "days_late"),
            secret("secret/file.rs", 1, "secretpart"),
            secret("../secret.rs", 1, "secretpart"),
            secret(LOANS, 24, &"secret".repeat(50)),
            with(&secret(LOANS, 24, "x"), "words", json!("secret".repeat(60))),
        ] {
            let answer = world.ask(&explain(&world, 1, &[wrong])).to_string();
            assert!(answer.contains(r#""annotation":1"#), "{answer}");
            for held in ["secret", "7777", "days_late", "lending"] {
                assert!(!answer.contains(held), "{answer}");
            }
        }
    }
}
