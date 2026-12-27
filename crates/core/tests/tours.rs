//! What the Narrator can show on the map: places, Views of them, and Tours of Views.
#![cfg(test)]

use std::num::NonZeroU32;

use core_rules::map::BlockId;
use core_rules::model::{GroupId, PackageRoot, QualifiedName, RepoPath, ShortName, Side};
use core_rules::walk::{InnerPath, LitUp, MapPlace, NarratorName, Tour, View, WalkError};
use proptest::prelude::*;

fn path(text: &str) -> RepoPath {
    RepoPath::new(text).unwrap()
}

fn function(file: &str, name: &str) -> BlockId {
    BlockId::function(&path(file), &QualifiedName::new(name).unwrap())
}

fn numbers(numbers: &[u32]) -> Vec<NonZeroU32> {
    let numbers = numbers.iter().map(|&number| NonZeroU32::new(number));
    numbers.collect::<Option<_>>().unwrap()
}

fn inner(path: &[u32]) -> InnerPath {
    InnerPath::new(numbers(path)).unwrap()
}

/// The place with this text.
fn at(text: &str) -> MapPlace {
    MapPlace::parse(text).unwrap()
}

/// A letter of one byte and one of four.
const LETTERS: [&str; 2] = ["a", "𝄞"];

/// Texts of nothing that can be seen.
const BLANKS: [&str; 5] = ["", " ", "\n\t\u{a0}\u{2028}", "\u{0}\u{7f}", "\u{9f}"];

mod places {
    use super::*;

    #[test]
    fn each_sort_of_place_has_a_text_that_reads_back_as_the_same_place() {
        let short = |name: &str| GroupId::Named(ShortName::new(name).unwrap());
        let step = |file, name, path: &[u32]| MapPlace::step(function(file, name), inner(path));
        let odd = "step:1:<T as A//B>::f\n.x";
        let places = [
            (MapPlace::of(BlockId::system()), "system:"),
            (
                MapPlace::of(BlockId::group(&short("fugue"))),
                "group:named:fugue",
            ),
            (
                MapPlace::of(BlockId::group(&GroupId::Alone(path("edge/x")))),
                "group:alone:edge/x",
            ),
            (
                MapPlace::of(BlockId::group(&GroupId::Shared)),
                "group:shared",
            ),
            (MapPlace::of(BlockId::group(&GroupId::Root)), "group:root"),
            (
                MapPlace::of(BlockId::file(&path("a:b/c.rs"))),
                "file:a:b/c.rs",
            ),
            (
                MapPlace::of(function("src/calls.rs", "claims")),
                "function:src/calls.rs//claims",
            ),
            (
                step("src/calls.rs", "claims", &[3, 1]),
                "step:3.1:function:src/calls.rs//claims",
            ),
            (step("a", "f", &[10]), "step:10:function:a//f"),
            (
                step("step:2:a", odd, &[u32::MAX, 1, 7]),
                "step:4294967295.1.7:function:step:2:a//step:1:<T as A//B>::f\n.x",
            ),
        ];
        for (place, text) in places {
            let place = place.unwrap();
            assert_eq!(place.to_string(), text);
            assert_eq!(MapPlace::parse(text), Ok(place));
        }
    }

    #[test]
    fn a_place_says_which_thing_it_is_or_is_in_and_the_path_of_its_step() {
        let claims = function("src/calls.rs", "claims");
        let whole = MapPlace::of(claims.clone()).unwrap();
        assert_eq!((whole.thing(), whole.inner()), (&claims, None));
        let step = MapPlace::step(claims.clone(), inner(&[3, 1])).unwrap();
        assert_eq!(step.thing(), &claims);
        assert_eq!(step.inner().unwrap().numbers(), numbers(&[3, 1]));
        assert_ne!(whole, step);
    }

    #[test]
    fn a_package_of_strata_is_no_place_and_only_a_function_has_steps() {
        let root = PackageRoot::Repository;
        let folder = PackageRoot::Folder(path("crates/a"));
        for package in [root, folder].map(|root| BlockId::package(&root)) {
            assert_eq!(
                MapPlace::parse(&package.to_string()),
                Err(WalkError::NotAPlace)
            );
            assert_eq!(MapPlace::of(package.clone()), Err(WalkError::NotAPlace));
            let step = MapPlace::step(package, inner(&[1]));
            assert_eq!(step, Err(WalkError::NotAPlace));
        }
        let others = [
            BlockId::system(),
            BlockId::group(&GroupId::Root),
            BlockId::file(&path("a")),
        ];
        for other in others {
            let text = format!("step:1:{other}");
            assert_eq!(MapPlace::parse(&text), Err(WalkError::NotAPlace), "{text}");
            let step = MapPlace::step(other, inner(&[1]));
            assert_eq!(step, Err(WalkError::NotAPlace));
        }
    }

    #[test]
    fn a_text_that_is_none_is_refused() {
        let texts = [
            "",
            "system",
            "system:x",
            " system:",
            "System:",
            "src/calls.rs",
            "folder:src",
            "group:",
            "file:",
            "file:/a",
            "file:a/../b",
            "function:a",
            "function:a//",
            "step:",
            "step:1",
            "step:1:",
            "step:1:a//f",
            "step::function:a//f",
            "step:function:a//f",
            "step:1:step:1:function:a//f",
        ];
        for text in texts {
            assert_eq!(MapPlace::parse(text), Err(WalkError::NotAPlace), "{text}");
        }
        let paths = [
            "0",
            "1.0",
            "01",
            "+1",
            "-1",
            "1.",
            ".1",
            "1..2",
            ".",
            " 1",
            "1 ",
            "1,2",
            "a",
            "１",
            "4294967296",
        ];
        for path in paths {
            let text = format!("step:{path}:function:a//f");
            assert_eq!(MapPlace::parse(&text), Err(WalkError::NotAPlace), "{text}");
        }
        assert_eq!(InnerPath::new(vec![]), Err(WalkError::NotAPlace));
    }

    fn any_place() -> impl Strategy<Value = MapPlace> {
        // Few letters, and those that mean something in an id, so that places come close.
        let file =
            "[a:.]{1,3}(/[a:]{1,2})?".prop_filter_map("no path", |text| RepoPath::new(&text).ok());
        let name = "[a/:.1]{1,4}".prop_map(|text| QualifiedName::new(&text).unwrap());
        let function =
            (file.clone(), name).prop_map(|(file, name)| BlockId::function(&file, &name));
        let steps = prop::collection::vec(prop_oneof![1..4_u32, 9..12_u32, Just(u32::MAX)], 1..4);
        prop_oneof![
            Just(BlockId::system()).prop_map(MapPlace::of),
            "[a:/]{1,3}".prop_map(|name| {
                MapPlace::of(BlockId::group(&GroupId::Named(
                    ShortName::new(&name).unwrap(),
                )))
            }),
            file.clone()
                .prop_map(|folder| MapPlace::of(BlockId::group(&GroupId::Alone(folder)))),
            file.prop_map(|file| MapPlace::of(BlockId::file(&file))),
            function.clone().prop_map(MapPlace::of),
            (function, steps).prop_map(|(function, path)| MapPlace::step(function, inner(&path))),
        ]
        .prop_map(Result::unwrap)
    }

    proptest! {
        #[test]
        fn any_place_reads_back_and_two_that_differ_have_two_texts(
            one in any_place(),
            other in any_place(),
        ) {
            prop_assert_eq!(MapPlace::parse(&one.to_string()), Ok(one.clone()));
            prop_assert_eq!(one == other, one.to_string() == other.to_string());
        }

        #[test]
        fn a_text_that_is_taken_is_written_back_to_the_letter(
            text in "(step:[0-3.+ ]{0,4}:)?(system|group|file|function|package):[a/:.]{0,6}",
        ) {
            if let Ok(place) = MapPlace::parse(&text) {
                prop_assert_eq!(place.to_string(), text);
            }
        }
    }
}

mod views {
    use super::*;

    fn lit(place: &str, label: Option<&str>) -> LitUp {
        LitUp::new(at(place), label.map(str::to_owned)).unwrap()
    }

    /// So many Files, each once.
    fn files(count: usize) -> Vec<LitUp> {
        let files = (0..count).map(|n| lit(&format!("file:f{n}"), None));
        files.collect()
    }

    fn view(lit: Vec<LitUp>, words: &str) -> Result<View, WalkError> {
        View::new(at("group:named:fugue"), Side::Head, lit, words.to_owned())
    }

    #[test]
    fn it_has_its_place_its_side_what_is_lit_up_in_order_and_its_words_as_given() {
        let words = " Who may \"call\"?\r\n<b>[x](y)</b>\u{202e} ";
        let both = [lit("file:b", Some(" keep ")), lit("file:a", None)];
        for side in [Side::Base, Side::Head] {
            let view = View::new(at("system:"), side, both.to_vec(), words.to_owned()).unwrap();
            assert_eq!(view.place(), &at("system:"));
            assert_eq!(view.side(), side);
            assert_eq!(view.lit(), both);
            assert_eq!(view.words(), words);
        }
        assert_eq!(both[0].place(), &at("file:b"));
        assert_eq!(both[0].label(), Some(" keep "));
        assert_eq!(both[1].label(), None);
    }

    #[test]
    fn up_to_300_characters_of_words_are_taken_and_one_more_is_refused() {
        for letter in LETTERS {
            for count in [1, 300] {
                let words = letter.repeat(count);
                assert_eq!(view(vec![], &words).unwrap().words(), words);
            }
            let over = view(vec![], &letter.repeat(301));
            assert_eq!(over, Err(WalkError::WordsTooLong { characters: 301 }));
        }
        let trailing = format!("a{}", " ".repeat(300));
        let over = view(vec![], &trailing);
        assert_eq!(over, Err(WalkError::WordsTooLong { characters: 301 }));
    }

    #[test]
    fn up_to_40_characters_for_one_thing_are_taken_and_one_more_is_refused() {
        let label = |text: &str| LitUp::new(at("file:a"), Some(text.to_owned()));
        for letter in LETTERS {
            for count in [1, 40] {
                let text = letter.repeat(count);
                assert_eq!(label(&text).unwrap().label(), Some(text.as_str()));
            }
            let over = label(&letter.repeat(41));
            assert_eq!(over, Err(WalkError::LabelTooLong { characters: 41 }));
        }
        // Blanks at its end count too.
        let over = label(&format!("a{}", " ".repeat(40)));
        assert_eq!(over, Err(WalkError::LabelTooLong { characters: 41 }));
    }

    #[test]
    fn words_and_a_label_of_only_blanks_are_refused_however_long() {
        let long = " ".repeat(301);
        for blank in BLANKS.into_iter().chain([long.as_str()]) {
            assert_eq!(view(vec![], blank), Err(WalkError::EmptyWords), "{blank:?}");
            let label = LitUp::new(at("file:a"), Some(blank.to_owned()));
            assert_eq!(label, Err(WalkError::EmptyLabel), "{blank:?}");
        }
    }

    #[test]
    fn up_to_8_things_are_lit_up_and_9_are_refused() {
        for count in [0, 1, 8] {
            assert_eq!(view(files(count), "a").unwrap().lit().len(), count);
        }
        for things in [9, 100] {
            let over = view(files(things), "a");
            assert_eq!(over, Err(WalkError::TooManyLit { things }));
        }
        // Too many is said first, also if one of them is there twice.
        let nine = [files(8), files(1)].concat();
        let over = view(nine, "a");
        assert_eq!(over, Err(WalkError::TooManyLit { things: 9 }));
    }

    #[test]
    fn one_thing_is_lit_up_once_whatever_its_label() {
        let first = lit("file:a", Some("one"));
        for again in [Some("one"), Some("other"), None] {
            let twice = vec![first.clone(), lit("file:b", None), lit("file:a", again)];
            assert_eq!(view(twice, "a"), Err(WalkError::LitTwice), "{again:?}");
        }
        // A File, a Function in it and two of its steps are four things.
        let four = [
            "file:a",
            "function:a//f",
            "step:1:function:a//f",
            "step:1.1:function:a//f",
        ];
        let four = four.map(|place| lit(place, Some("one"))).to_vec();
        assert_eq!(view(four.clone(), "a").unwrap().lit(), four);
    }

    #[test]
    fn a_refusal_holds_nothing_that_was_handed_in() {
        let secret = "secret".repeat(60);
        let label = LitUp::new(at("file:secret"), Some(secret.clone()));
        let refusals = [
            MapPlace::parse(&secret).unwrap_err(),
            view(vec![], &secret).unwrap_err(),
            label.unwrap_err(),
            view(vec![lit("file:secret", None); 2], "secret").unwrap_err(),
        ];
        for refusal in refusals {
            assert!(!format!("{refusal} {refusal:?}").contains("secret"));
        }
    }

    const STORED: &str = r#"{"place":"system:","side":"base","lit":[{"place":"step:3.1:function:a//f","label":"keep"},{"place":"file:a","label":null}],"words":"Why."}"#;

    #[test]
    fn its_stored_json_never_changes() {
        let things = vec![
            lit("step:3.1:function:a//f", Some("keep")),
            lit("file:a", None),
        ];
        let view = View::new(at("system:"), Side::Base, things, "Why.".to_owned()).unwrap();
        assert_eq!(serde_json::to_string(&view).unwrap(), STORED);
        assert_eq!(serde_json::from_str::<View>(STORED).unwrap(), view);
        // The other side, with blanks around its text, which stay.
        let things = vec![lit("file:a", Some(" keep "))];
        let view = View::new(at("file:a"), Side::Head, things, " Why.\n".to_owned()).unwrap();
        let json = r#"{"place":"file:a","side":"head","lit":[{"place":"file:a","label":" keep "}],"words":" Why.\n"}"#;
        assert_eq!(serde_json::to_string(&view).unwrap(), json);
        assert_eq!(serde_json::from_str::<View>(json).unwrap(), view);
    }

    #[test]
    fn json_of_a_view_that_breaks_a_rule_is_refused() {
        let broken = [
            (r#""system:""#, r#""package:""#, "not a place"),
            (r#""system:""#, "7", "invalid type"),
            (r#""base""#, r#""Base""#, "unknown variant"),
            (r#""keep""#, r#""""#, "label"),
            (r#","label":null"#, "", "missing field `label`"),
            (r#""Why.""#, r#"" ""#, "words"),
            (r#","words":"Why.""#, "", "missing field `words`"),
            ("file:a", "step:3.1:function:a//f", "twice"),
        ];
        for (from, to, reason) in broken {
            assert_eq!(STORED.matches(from).count(), 1, "{from}");
            let json = STORED.replace(from, to);
            let error = serde_json::from_str::<View>(&json).unwrap_err().to_string();
            assert!(error.contains(reason), "{json}: {error}");
        }
    }
}

mod tours {
    use super::*;

    /// So many Views of the System, each with its number as its words.
    fn views(count: usize) -> Vec<View> {
        let view = |n: usize| View::new(at("system:"), Side::Base, vec![], n.to_string());
        (1..=count).map(|n| view(n).unwrap()).collect()
    }

    fn by(name: &str) -> Option<String> {
        let tour = Tour::new(views(1), name).unwrap();
        tour.by().map(|by| by.as_str().to_owned())
    }

    #[test]
    fn a_tour_of_1_and_of_20_views_is_taken_in_order_and_one_of_none_or_21_is_refused() {
        for count in [1, 2, 20] {
            let tour = Tour::new(views(count), "n").unwrap();
            assert_eq!(tour.views(), views(count));
        }
        assert_eq!(Tour::new(vec![], "n"), Err(WalkError::NoViews));
        for count in [21, 100] {
            let over = Tour::new(views(count), "n");
            assert_eq!(over, Err(WalkError::TooManyViews { views: count }));
        }
    }

    #[test]
    fn it_may_show_one_view_twice() {
        let twice = [views(1), views(1)].concat();
        assert_eq!(Tour::new(twice.clone(), "n").unwrap().views(), twice);
    }

    #[test]
    fn it_is_marked_as_generated_and_has_its_writers_name_if_one_can_be_seen() {
        for name in ["client", ""] {
            assert!(Tour::new(views(1), name).unwrap().is_generated());
        }
        assert_eq!(by(" local agent "), Some(" local agent ".to_owned()));
        // The name is cleaned and cut as that of a Narration.
        assert_eq!(by("a\u{202e}b\n"), Some("ab".to_owned()));
        let long = "é".repeat(101);
        assert_eq!(by(&long), Some("é".repeat(NarratorName::LIMIT)));
        for unseen in ["", "  ", "\n\u{202e}"] {
            assert_eq!(by(unseen), None, "{unseen:?}");
        }
    }

    const VIEW: &str = r#"{"place":"system:","side":"base","lit":[],"words":"1"}"#;

    fn json(views: &str, by: &str, generated: &str) -> String {
        format!(r#"{{"views":[{views}],"by":{by},"generated":{generated}}}"#)
    }

    #[test]
    fn its_stored_json_never_changes() {
        for (name, by) in [("client", r#""client""#), ("", "null")] {
            let tour = Tour::new(views(1), name).unwrap();
            let json = json(VIEW, by, "true");
            assert_eq!(serde_json::to_string(&tour).unwrap(), json);
            assert_eq!(serde_json::from_str::<Tour>(&json).unwrap(), tour);
        }
    }

    #[test]
    fn json_of_a_tour_that_breaks_a_rule_is_refused() {
        let refused = |json: &str, reason: &str| {
            let error = serde_json::from_str::<Tour>(json).unwrap_err().to_string();
            assert!(error.contains(reason), "{json}: {error}");
        };
        refused(&json("", "null", "true"), "no Views");
        refused(&json(&[VIEW; 21].join(","), "null", "true"), "21 Views");
        refused(&json(VIEW, "null", "false"), "generated");
        refused(&json(VIEW, r#""""#, "true"), "name of a Narrator");
        refused(&json(VIEW, r#""a\nb""#, "true"), "name of a Narrator");
        refused(&json("{}", "null", "true"), "missing field `place`");
        let without = |field: &str| json(VIEW, "null", "true").replace(field, "");
        refused(&without(r#","by":null"#), "missing field `by`");
        refused(
            &without(r#","generated":true"#),
            "missing field `generated`",
        );
    }
}
