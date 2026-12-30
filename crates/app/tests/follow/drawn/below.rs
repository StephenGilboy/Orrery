//! The card and the buttons below the map.

use super::*;

/// What the buttons say, and whether each does something.
fn said(window: &Window) -> Vec<(String, bool)> {
    let buttons = window.buttons().into_iter();
    // Those above the map are for the other tests.
    let buttons = buttons.filter(|told| told.at.min.y > 100.0);
    buttons.map(|told| (told.name, told.does)).collect()
}

fn is(window: &Window, expected: &[(&str, bool)]) {
    let said = said(window);
    let said: Vec<_> = said.iter().map(|(it, does)| (it.as_str(), *does)).collect();
    assert_eq!(said, expected);
}

/// Does what was pressed, as the window does.
fn goes(window: &mut Window) {
    for pressed in window.pressed() {
        let walk = window.harness.state_mut().walk.as_mut().unwrap();
        match pressed {
            Pressed::Main => walk.goes_on(),
            Pressed::Back => walk.goes_back(),
            Pressed::BackOut => walk.goes_out(),
            Pressed::Into => {
                let step = walk.step().unwrap().clone();
                walk.goes_into(&step);
            }
        };
    }
    window.harness.run();
}

#[test]
fn the_buttons_lead_through_the_function_and_into_a_step() {
    let opened = publishing();
    let walk = opened.walk("slug", Side::Head);
    let mut window = Window::new(&opened, Some(walk), SIZE);
    is(&window, &[("Back", false), ("Next", true)]);
    assert!(window.texts().iter().any(|(text, _)| text == "1 of 13"));
    // A dim one does nothing.
    window.click("Back");
    assert_eq!(window.pressed(), []);
    window.click("Next");
    assert_eq!(window.pressed(), [Pressed::Main]);
    window.press(Key::Enter);
    goes(&mut window);
    is(&window, &[("Back", true), ("Next", true)]);
    window.press(Key::Space);
    window.press(Key::Enter);
    assert_eq!(window.pressed(), [Pressed::Main; 2]);
    // To the fourth stop, with one that has some of the value's in it.
    let walk = window.harness.state_mut().walk.as_mut().unwrap();
    walk.goes_on();
    walk.goes_on();
    window.harness.run();
    let into = "Go into it: 1 step with slug";
    is(&window, &[(into, true), ("Back", true), ("Next", true)]);
    window.click(into);
    assert_eq!(window.pressed(), [Pressed::Into]);
    window.click(into);
    goes(&mut window);
    // The main one leads out of there, so there is no other for it.
    is(&window, &[("Back", false), ("Back out", true)]);
    window.click("Back out");
    assert_eq!(window.pressed(), [Pressed::Main]);
}

/// With several stops further in the way out has a button of its own.
#[test]
fn back_out_stands_beside_next() {
    let opened = Opened::new(function(READ_R2.0, READ_R2.1));
    let mut walk = opened.walk("*", Side::Head);
    let deep = all_steps(opened.list()).into_iter();
    let mut deep = deep.filter(|it| it.len() == 2 && it[1] == 2);
    walk.goes_to(path(&deep.next_back().unwrap()[..1]));
    let mut window = Window::new(&opened, Some(walk), SIZE);
    let names = [("Back", false), ("Back out", true), ("Next", true)];
    let last = said(&window).len() - 3;
    let said: Vec<_> = said(&window).split_off(last);
    let said: Vec<_> = said.iter().map(|(it, does)| (it.as_str(), *does)).collect();
    assert_eq!(said, names);
    window.click("Back out");
    assert_eq!(window.pressed(), [Pressed::BackOut]);
}

/// A key that is held goes one stop and no further. The focus stays where it was when the button
/// says something else.
#[test]
fn a_held_key_presses_once_and_the_focus_stays() {
    let opened = publishing();
    let walk = opened.walk("slug", Side::Head);
    let mut window = Window::new(&opened, Some(walk), SIZE);
    window.click("Next");
    goes(&mut window);
    window.hold(Key::Enter);
    assert_eq!(window.pressed(), [Pressed::Main]);
    let walk = window.harness.state_mut().walk.as_mut().unwrap();
    while walk.main() == (Main::Next, true) {
        walk.goes_on();
    }
    window.harness.run();
    assert_eq!(window.focus(), Some("From the start".to_owned()));
}

/// `N` and `P` on every button, once for a key that is held. The other keys are the card's.
#[test]
fn the_keys_of_the_walk_on_its_buttons() {
    let opened = publishing();
    let mut walk = opened.walk("slug", Side::Head);
    for _ in 0..3 {
        walk.goes_on();
    }
    let into = "Go into it: 1 step with slug";
    for button in ["Next", "Back", into] {
        let mut window = Window::new(&opened, Some(walk.clone()), SIZE);
        for (key, pressed) in [(Key::N, Pressed::Main), (Key::P, Pressed::Back)] {
            window.focus_on(button);
            window.hold(key);
            assert_eq!(window.pressed(), [pressed], "{button}");
        }
        // The next stop has no way in, so the focus is on the main button then.
        window.focus_on(button);
        window.press(Key::N);
        goes(&mut window);
        let focus = if button == into { "Next" } else { button };
        assert_eq!(window.focus().as_deref(), Some(focus));
    }
}

/// The button into a step is gone in there, so the focus goes to the main one.
#[test]
fn a_held_key_goes_into_one_step_and_the_next_press_goes_on() {
    let opened = publishing();
    let mut walk = opened.walk("slug", Side::Head);
    for _ in 0..3 {
        walk.goes_on();
    }
    let mut window = Window::new(&opened, Some(walk), SIZE);
    window.focus_on("Go into it: 1 step with slug");
    window.hold(Key::Enter);
    assert_eq!(window.pressed(), [Pressed::Into]);
    window.focus_on("Go into it: 1 step with slug");
    window.press(Key::Enter);
    goes(&mut window);
    assert_eq!(window.focus(), Some("Back out".to_owned()));
    window.press(Key::Enter);
    assert_eq!(window.pressed(), [Pressed::Main]);
}

/// The rows are drawn as the card has them, and a reader hears all of it at once.
#[test]
fn every_card_is_drawn_and_told() {
    for (opened, name) in [
        (publishing(), "slug"),
        (publishing(), "gate"),
        (Opened::new(function(READ_R2.0, READ_R2.1)), "*"),
    ] {
        let mut walk = opened.walk(name, Side::Head);
        let mut window = Window::new(&opened, None, SIZE);
        loop {
            window.harness.state_mut().walk = Some(walk.clone());
            window.harness.run();
            let card = Card::of(&walk, None);
            assert_eq!(window.heard(), card.told());
            window.stays_in_its_place();
            let texts = window.texts();
            assert!(texts.iter().all(|(_, at)| at.max.x <= SIZE.x - 13.9));
            let rows = written(&card).into_iter();
            for row in rows.filter(|row| !row.starts_with('[')) {
                let row = row.replace('`', "");
                let is_drawn = |text: &str| text.replace('\n', "") == row.replace('\n', "");
                assert!(
                    texts.iter().any(|(text, _)| is_drawn(text)),
                    "{row}: {texts:?}"
                );
            }
            if walk.main() != (Main::Next, true) {
                break;
            }
            walk.goes_on();
        }
    }
}

/// The number has no room beside the buttons in a narrow pane, and then it is the first of the
/// card.
#[test]
fn the_number_is_always_there() {
    let opened = publishing();
    for width in [580.0, 240.0, 175.0, 150.0] {
        let mut walk = opened.walk("slug", Side::Head);
        walk.goes_on();
        let window = Window::new(&opened, Some(walk), vec2(width, 600.0));
        let texts = window.texts();
        let number: Vec<_> = texts.iter().filter(|(text, _)| text == "2 of 13").collect();
        let [(_, number)] = &number[..] else {
            panic!("{texts:?}")
        };
        let buttons = window.buttons();
        assert!(!buttons.iter().any(|told| told.at.intersects(*number)));
        // The text itself is one row, and is seen whole.
        assert_eq!(number.min.y < 556.0, width < 180.0, "{width}: {number}");
        assert!(number.min.x >= 13.9 && number.height() < 20.0);
        assert!(number.min.x >= 13.9 && number.max.x <= width);
    }
}

/// It scrolls in what it has, and the next card is seen from its top.
#[test]
fn a_long_card_scrolls_and_the_next_starts_at_its_top() {
    let opened = publishing();
    let mut walk = opened.walk("slug", Side::Head);
    for _ in 0..3 {
        walk.goes_on();
    }
    let mut window = Window::new(&opened, Some(walk), SIZE);
    window.harness.state_mut().high = below::LEAST;
    window.harness.run();
    let title = |window: &Window, start: &str| {
        let texts = window.texts().into_iter();
        let mut found = texts.filter(|(text, _)| text.starts_with(start));
        found
            .next()
            .map(|(_, at)| at.min.y - (SIZE.y - below::LEAST))
    };
    let top = title(&window, "decision").unwrap();
    assert!((8.0..12.0).contains(&top), "{top}");
    // What scrolls stays clear of the button below it.
    let mut into = window.buttons().into_iter();
    let into = into.find(|told| told.name.starts_with("Go into")).unwrap();
    let shapes = window.harness.output().shapes.iter();
    let rows = shapes.filter(
        |it| matches!(&it.shape, egui::Shape::Text(text) if text.galley.text().starts_with("no: ")),
    );
    for clipped in rows {
        assert!(clipped.clip_rect.max.y < into.at.min.y);
    }
    window.harness.hover_at(pos2(100.0, SIZE.y - 100.0));
    window.harness.run();
    window.wheel(-40.0);
    let scrolled = title(&window, "decision");
    assert!(scrolled.is_none_or(|at| at < 0.0), "{scrolled:?}");
    // By the keys of the diff too, from the button that has the focus.
    for button in ["Next", "Back", into.name.as_str()] {
        window.focus_on(button);
        for _ in 0..3 {
            window.press(Key::PageUp);
        }
        for (key, is_at_the_top) in [
            (Key::PageUp, true),
            (Key::ArrowDown, false),
            (Key::ArrowUp, true),
            (Key::PageDown, false),
        ] {
            window.press(key);
            assert_eq!(
                title(&window, "decision") == Some(top),
                is_at_the_top,
                "{button} {key:?}"
            );
            assert_eq!(window.focus().as_deref(), Some(button));
        }
    }
    assert_eq!(window.pressed(), []);
    let walk = window.harness.state_mut().walk.as_mut().unwrap();
    walk.goes_on();
    window.harness.run();
    assert_eq!(title(&window, "decision"), Some(top));
}

/// The name of the button has the name of the value, which can be as long as it likes.
#[test]
fn the_way_in_fits_in_a_narrow_pane() {
    let mut parts = function(PUBLISHING.0, PUBLISHING.1);
    parts.takes[2].name = text(&"long".repeat(40));
    let opened = Opened::new(parts);
    let mut walk = opened.walk(&"long".repeat(40), Side::Head);
    for _ in 0..3 {
        walk.goes_on();
    }
    let mut window = Window::new(&opened, Some(walk), SIZE);
    let into = window.buttons().into_iter();
    let into = into.filter(|told| told.name.starts_with("Go into it: 1 step with long"));
    let [into] = &into.collect::<Vec<_>>()[..] else {
        panic!()
    };
    assert!(into.name.ends_with('…'));
    assert!((520.0..552.1).contains(&into.at.width()), "{}", into.at);
    window.click(&into.name);
    assert_eq!(window.pressed(), [Pressed::Into]);
}

/// A letter that can't be drawn has its number on the button as it has in the card.
#[test]
fn the_way_in_shows_a_letter_that_no_font_has_by_its_number() {
    let mut parts = function(PUBLISHING.0, PUBLISHING.1);
    parts.takes[2].name = text("a\u{13000}");
    let opened = Opened::new(parts);
    let mut walk = opened.walk("a\u{13000}", Side::Head);
    for _ in 0..3 {
        walk.goes_on();
    }
    let window = Window::new(&opened, Some(walk), SIZE);
    let into = "Go into it: 1 step with a[U+13000]";
    assert!(window.names().contains(&into.to_owned()));
}

/// The same place in another Function has another card.
#[test]
fn another_walk_has_its_own_card() {
    let [f, g] = ["f", "g"].map(|name| {
        let opened = Opened::new(function("a", &format!("\n1 cube(r) {name} <- a\n")));
        opened.walk("a", Side::Head)
    });
    let mut window = Window::new(&takes(1), Some(f), SIZE);
    assert!(window.heard().contains("step f,"));
    window.harness.state_mut().walk = Some(g);
    window.harness.run();
    assert!(window.heard().contains("step g,"));
}

/// A row that is too long goes on below, and nothing is cut.
#[test]
fn long_rows_wrap_in_a_narrow_pane() {
    let opened = publishing();
    let mut walk = opened.walk("slug", Side::Head);
    for _ in 0..3 {
        walk.goes_on();
    }
    let window = Window::new(&opened, Some(walk), vec2(240.0, 600.0));
    let texts = window.texts();
    assert!(texts.iter().all(|(_, at)| at.max.x <= 226.1));
    let way = texts.iter().find(|(text, _)| text.starts_with("yes: "));
    let (text, at) = way.unwrap();
    let words = |text: &str| {
        text.split_whitespace()
            .map(str::to_owned)
            .collect::<Vec<_>>()
    };
    assert_eq!(
        words(text),
        words("yes: ends the call, with generationOf, nextRefusedAnswer")
    );
    assert!(at.height() > 30.0);
}

/// What became of a step is in the colour of a change, and that the call can end there isn't.
#[test]
fn the_title_says_the_end_in_the_grey_of_its_text() {
    let opened = publishing();
    let mut walk = opened.walk("slug", Side::Head);
    walk.goes_on();
    let window = Window::new(&opened, Some(walk), SIZE);
    let mut shapes = window.harness.output().shapes.iter();
    let title = shapes.find_map(|clipped| match &clipped.shape {
        egui::Shape::Text(text) if text.galley.text().starts_with("decision ") => {
            Some(text.galley.job.clone())
        }
        _ => None,
    });
    let title = title.unwrap();
    let pieces = title.sections.iter().map(|part| {
        let text = &title.text[part.byte_range.start.0..part.byte_range.end.0];
        (text, part.format.color)
    });
    let last: Vec<_> = pieces.collect();
    let expected = [
        (", new", look::MAIN_BUTTON),
        (", can end here", look::SECONDARY_TEXT),
    ];
    assert_eq!(last[last.len() - 2..], expected);
    assert_eq!(last[0], ("decision ", look::SECONDARY_TEXT));
}

/// At the first stop there is none before it, so `P` does nothing and the focus stays.
#[test]
fn p_at_the_first_stop_leaves_the_focus_on_the_way_in() {
    let opened = Opened::new(function(
        "a",
        "1 map m <- a\n  2 cube f <- a\n3 cube g <- a\n",
    ));
    let walk = opened.walk("a", Side::Head);
    assert!(!walk.can_go_back());
    let mut window = Window::new(&opened, Some(walk), SIZE);
    let into = "Go into it: 1 step with a";
    window.focus_on(into);
    window.press(Key::P);
    goes(&mut window);
    assert_eq!(window.focus().as_deref(), Some(into));
    window.press(Key::N);
    goes(&mut window);
    // That was the last stop, and has no way in.
    assert_eq!(window.focus().as_deref(), Some("From the start"));
}

/// With a stop before it `P` leads away from the button, so the focus goes to `Next`.
#[test]
fn p_on_the_way_in_leads_to_next_at_a_stop_without_one() {
    let opened = Opened::new(function(
        "a",
        "1 cube g <- a\n2 map m <- a\n  3 cube f <- a\n",
    ));
    let mut walk = opened.walk("a", Side::Head);
    walk.goes_on();
    assert!(walk.can_go_back());
    let mut window = Window::new(&opened, Some(walk), SIZE);
    window.focus_on("Go into it: 1 step with a");
    window.press(Key::P);
    goes(&mut window);
    assert_eq!(window.focus().as_deref(), Some("Next"));
}
