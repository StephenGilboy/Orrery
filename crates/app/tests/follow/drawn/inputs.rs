//! What goes in, above the map.

use super::*;

#[test]
fn each_input_is_a_button_with_its_type() {
    let mut window = Window::new(&publishing(), None, vec2(900.0, 600.0));
    let all = [
        "ctx ToolContext",
        "gate Gate",
        "slug string",
        "version string",
        "replaces number",
        "slot SlotWord | undefined",
        "Every step",
    ];
    assert_eq!(window.names(), all);
    for (at, name) in all.iter().enumerate() {
        window.click(name);
        assert_eq!(window.rings(), 1, "{name}");
        assert!(window.buttons()[at].does);
        let pick = ListedInput::new(at as u32 + 1).filter(|_| at < 6);
        let pick = pick.map_or(Pick::EveryStep, Pick::Value);
        assert_eq!(window.chosen(), [pick]);
        window.harness.state_mut().picked = Some(pick);
        window.harness.run();
        let on = window.buttons().into_iter().filter(|told| told.is_on);
        assert_eq!(on.map(|told| told.name).collect::<Vec<_>>(), [*name]);
        // A press on the picked one is told too, so that following can end.
        window.press(Key::Enter);
        assert_eq!(window.chosen(), [pick]);
        window.press(Key::Space);
        assert_eq!(window.chosen(), [pick]);
    }
    assert!(
        window
            .texts()
            .iter()
            .any(|(text, _)| text == "What goes in")
    );
}

/// The Type is that of the version that is shown. An input that only the other has is there too.
#[test]
fn the_type_is_that_of_the_version_that_is_shown() {
    let base = function("a: Old, gone: Gone", "\n1 cube(r) f <- a\n");
    let head = function("a: New, more", "\n1 cube(r) f <- a\n");
    let mut window = Window::new(&Opened::both(base, head), None, SIZE);
    let names = |a: &str| {
        let mut names = vec![a.to_owned(), "more".into(), "gone Gone".into()];
        names.push("Every step".into());
        names.sort();
        names
    };
    let sorted = |window: &Window| {
        let mut names = window.names();
        names.sort();
        names
    };
    assert_eq!(sorted(&window), names("a New"));
    window.harness.state_mut().side = Side::Base;
    window.harness.run();
    assert_eq!(sorted(&window), names("a Old"));
}

#[test]
fn a_function_that_takes_nothing_has_every_step_and_one_without_steps_has_nothing() {
    let nothing = Opened::new(function("", "\n1 cube(r) f\n"));
    assert_eq!(Window::new(&nothing, None, SIZE).names(), ["Every step"]);
    let empty = Opened::new(function("a: A", "\n"));
    let window = Window::new(&empty, None, SIZE);
    assert_eq!(window.names(), [""; 0]);
    assert!(window.texts().is_empty());
    assert_eq!(window.harness.state().above, 0.0);
}

/// How many are shown is worked out here from how wide the buttons are.
#[test]
fn as_many_as_have_room_stand_in_two_rows() {
    let mut counts = BTreeSet::new();
    for count in [1, 3, 5, 6, 7, 8, 12, 30, 600] {
        let opened = takes(count);
        // So wide that all stand in two rows, or as many as there can be.
        let widths = |window: &Window| {
            let buttons = window.buttons().into_iter();
            let widths = buttons.map(|told| (told.name, told.at.width()));
            widths.collect::<BTreeMap<_, _>>()
        };
        let wide = widths(&Window::new(&opened, None, vec2(6000.0, 600.0)));
        for width in [300.0, 420.0, 580.0, 733.0, 1200.0] {
            let window = Window::new(&opened, None, vec2(width, 600.0));
            let buttons = window.buttons();
            let shown = buttons.iter().filter(|told| told.name.starts_with("in"));
            let shown = shown.count();
            counts.insert(shown);
            let more = |left: usize| (left > 0).then(|| format!("{left} more"));
            let mut names: Vec<_> = (1..=shown).map(|it| format!("in{it} T{it}")).collect();
            names.extend(more(count - shown));
            names.push("Every step".into());
            assert_eq!(window.names(), names);
            let rows = |shown: usize, of_more: f32| {
                let inputs = (1..=shown).map(|it| wide[&format!("in{it} T{it}")]);
                let more = (shown < count).then_some(of_more);
                let all = inputs.chain(more).chain([wide["Every step"]]);
                let title = window.texts().into_iter();
                let mut title = title.filter(|(text, _)| text == "What goes in");
                let title = title.next_back().unwrap().1.width();
                let (mut left, mut rows) = (14.0 + title + 6.0, 1);
                for wide in all {
                    if left + wide > width - 14.0 {
                        (left, rows) = (14.0, rows + 1);
                    }
                    left += wide + 6.0;
                }
                rows
            };
            let of_more = buttons.iter().find(|told| told.name.ends_with(" more"));
            let of_more = of_more.map_or(0.0, |told| told.at.width());
            assert!(rows(shown, of_more) <= 2, "{count} at {width}");
            if shown < count {
                // With 1 less in it the button can be narrower, by a digit at most.
                let digits = |count: usize| (count - 1).to_string().len();
                let has_one_less = digits(count - shown) < digits(count - shown + 1);
                let less = if has_one_less { 10.0 } else { 3.0 };
                assert!(rows(shown + 1, of_more - less) > 2, "{count} at {width}");
            }
            let tops: BTreeSet<_> = buttons.iter().map(|told| told.at.min.y as i32).collect();
            assert!(tops.iter().all(|top| [8, 38].contains(top)), "{tops:?}");
            for (at, told) in buttons.iter().enumerate() {
                assert!(told.at.min.x >= 14.0 && told.at.max.x <= width - 14.0 + 0.1);
                assert!((told.at.height() - 24.0).abs() < 0.1);
                let others = &buttons[at + 1..];
                assert!(!others.iter().any(|it| it.at.intersects(told.at)));
            }
        }
    }
    assert!(counts.len() > 6, "{counts:?}");
}

#[test]
fn the_rest_is_in_a_list_of_its_own() {
    let mut window = Window::new(&takes(30), None, SIZE);
    let shown = window.names();
    let more = shown[shown.len() - 2].clone();
    let first = shown.len() - 1;
    let rest: Vec<_> = (first..=30).map(|it| format!("in{it} T{it}")).collect();
    assert_eq!(more, format!("{} more", rest.len()));
    let list = |window: &Window| {
        let names = window.names().into_iter();
        names.filter(|it| !shown.contains(it)).collect::<Vec<_>>()
    };
    // Each way to open and to close it. The focus isn't lost with the list.
    window.click(&more);
    assert_eq!(list(&window), rest);
    window.click(&more);
    assert!(list(&window).is_empty());
    window.press(Key::Enter);
    assert_eq!(list(&window), rest);
    window.press(Key::Escape);
    assert!(list(&window).is_empty());
    assert_eq!(window.focus(), Some(more.clone()));
    window.click(&more);
    window.press(Key::Tab);
    assert_eq!(window.focus(), Some(rest[0].clone()));
    window.press(Key::Tab);
    assert_eq!(window.chosen(), []);
    window.press(Key::Enter);
    let second = ListedInput::new(first as u32 + 1).unwrap();
    assert_eq!(window.chosen(), [Pick::Value(second)]);
    assert!(list(&window).is_empty());
    assert_eq!(window.focus(), Some(more.clone()));
    window.click(&more);
    window.harness.drag_at(pos2(300.0, 550.0));
    window.harness.drop_at(pos2(300.0, 550.0));
    window.harness.run();
    assert!(list(&window).is_empty());
    // Escape is only for a list that is open.
    window.click("Every step");
    window.press(Key::Escape);
    assert_ne!(window.focus(), Some(more));
}

fn place_of_the_focus(window: &Window) -> Rect {
    let focus = window.focus();
    let mut told = window.buttons().into_iter();
    told.find(|told| Some(&told.name) == focus.as_ref())
        .unwrap()
        .at
}

/// Ten rows of the list are seen, and the focus is always on one of them.
#[test]
fn the_list_scrolls_to_what_has_the_focus() {
    let mut window = Window::new(&takes(100), None, SIZE);
    // What egui moves by itself takes longer here than a frame does.
    window.harness.ctx.all_styles_mut(|style| {
        style.scroll_animation = egui::style::ScrollAnimation::duration(2.0);
    });
    let names = window.names();
    let more = &names[names.len() - 2];
    window.click(more);
    let first = window.buttons().into_iter();
    let first = first.filter(|told| !names.contains(&told.name));
    let top = first.map(|told| told.at.min.y).fold(f32::MAX, f32::min);
    let shows = |window: &Window| {
        let focus = window.focus().unwrap();
        let mut told = window.buttons().into_iter();
        let at = told.find(|told| told.name == focus).unwrap().at;
        assert!(at.min.y > top - 1.0 && at.max.y < top + 261.0, "{at}");
    };
    for _ in 0..40 {
        // In the frame after the one that moved the focus, and not bit by bit.
        window.harness.key_press(Key::Tab);
        window.harness.step();
        window.harness.step();
        shows(&window);
        let at_once = place_of_the_focus(&window);
        window.harness.run();
        assert_eq!(place_of_the_focus(&window), at_once);
    }
    let last = format!("in{} T{0}", names.len() - 2 + 40);
    assert_eq!(window.focus(), Some(last));
    for _ in 0..30 {
        window
            .harness
            .key_press_modifiers(Modifiers::SHIFT, Key::Tab);
        window.harness.run();
        shows(&window);
    }
    // It can be scrolled away from there.
    let focus = window.focus().unwrap();
    let at = |window: &Window| {
        let mut told = window.buttons().into_iter();
        told.find(|told| told.name == focus).unwrap().at.min.y
    };
    let before = at(&window);
    window.harness.hover_at(pos2(430.0, top + 100.0));
    window.harness.run();
    window.wheel(-600.0);
    assert!(at(&window) < before - 500.0);
}

/// A key that is held presses each of the buttons once.
#[test]
fn a_held_key_picks_once() {
    let mut window = Window::new(&takes(30), None, SIZE);
    let names = window.names();
    for (name, pick) in [
        ("in1 T1", Pick::Value(ListedInput::new(1).unwrap())),
        ("Every step", Pick::EveryStep),
    ] {
        window.focus_on(name);
        window.hold(Key::Enter);
        assert_eq!(window.chosen(), [pick]);
    }
    window.focus_on(&names[names.len() - 2]);
    window.hold(Key::Enter);
    assert!(window.names().len() > names.len());
    window.press(Key::Tab);
    window.hold(Key::Space);
    let next = ListedInput::new(names.len() as u32 - 1).unwrap();
    assert_eq!(window.chosen(), [Pick::Value(next)]);
}

/// The map would go out of a floor with it.
#[test]
fn escape_is_used_up_by_an_open_list_alone() {
    let mut window = Window::new(&takes(30), None, SIZE);
    window.press(Key::Escape);
    assert_eq!(window.harness.state().escapes, 1);
    let names = window.names();
    window.click(&names[names.len() - 2]);
    window.press(Key::Escape);
    assert_eq!(window.names(), names);
    assert_eq!(window.harness.state().escapes, 1);
}

/// One from behind the button goes back there when it is let go, and the focus goes along.
#[test]
fn the_focus_goes_with_an_input_that_leaves_the_rows() {
    let mut window = Window::new(&takes(30), None, SIZE);
    for (number, expected) in [(30, None), (1, Some("in1 T1"))] {
        let pick = ListedInput::new(number).map(Pick::Value);
        window.harness.state_mut().picked = pick;
        window.harness.run();
        window.focus_on(&format!("in{number} T{number}"));
        window.press(Key::Enter);
        assert_eq!(window.chosen(), [pick.unwrap()]);
        window.harness.state_mut().picked = None;
        window.harness.run();
        let names = window.names();
        let more = names[names.len() - 2].as_str();
        assert_eq!(window.focus().unwrap(), expected.unwrap_or(more));
    }
    // It stays at another one that is picked in its place.
    window.harness.state_mut().picked = ListedInput::new(30).map(Pick::Value);
    window.harness.run();
    window.focus_on("in1 T1");
    window.press(Key::Enter);
    assert_eq!(window.focus().unwrap(), "in1 T1");
}

/// So it can always be pressed again to end following.
#[test]
fn a_picked_one_without_room_stands_last_in_the_rows() {
    let opened = takes(30);
    let mut window = Window::new(&opened, None, SIZE);
    let before = window.names();
    let shown = before.len() - 2;
    for picked in 1..=30 {
        window.harness.state_mut().picked = ListedInput::new(picked).map(Pick::Value);
        window.harness.run();
        let names = window.names();
        let name = format!("in{picked} T{picked}");
        if picked as usize <= shown {
            assert_eq!(names, before);
        } else {
            let inputs = names.len() - 2;
            assert_eq!(names[inputs - 1], name);
            assert_eq!(names[..inputs - 1], before[..inputs - 1]);
            assert!((shown - 1..=shown).contains(&inputs));
            let more = format!("{} more", 30 - inputs);
            assert_eq!(names[inputs..], [more.clone(), "Every step".into()]);
            // The list has all the others, and those only.
            window.click(&more);
            let mut all = window.names();
            all.retain(|name| name.starts_with("in"));
            all.sort();
            let mut each: Vec<_> = (1..=30).map(|it| format!("in{it} T{it}")).collect();
            each.sort();
            assert_eq!(all, each);
            window.click(&more);
        }
        assert!(window.buttons().iter().all(|told| told.at.max.x <= 566.1));
        assert_eq!(window.harness.state().above, 70.0);
        let on = window.buttons().into_iter().filter(|told| told.is_on);
        assert_eq!(on.map(|told| told.name).collect::<Vec<_>>(), [name]);
    }
}

/// The list doesn't come back by itself once its button has gone and is there again.
#[test]
fn a_list_without_its_button_is_closed() {
    let mut window = Window::new(&takes(9), None, vec2(400.0, 600.0));
    let names = window.names();
    window.click(&names[names.len() - 2]);
    assert!(window.names().len() > names.len());
    for (width, expected) in [(2000.0, 10), (400.0, names.len())] {
        window.harness.set_size(vec2(width, 600.0));
        window.harness.run();
        assert_eq!(window.names().len(), expected);
    }
}

/// The list has room for ten rows, and scrolls. It says what it leaves out.
#[test]
fn a_list_of_hundreds_scrolls_and_ends_at_500() {
    for (count, left_out) in [
        (500, None),
        (501, Some("1 more")),
        (1700, Some("1,200 more")),
    ] {
        let mut window = Window::new(&takes(count), None, SIZE);
        let names = window.names();
        window.click(&names[names.len() - 2]);
        let told = window.buttons();
        assert_eq!(told.len() - names.len(), 500 - (names.len() - 2));
        assert!(told.iter().any(|it| it.name == "in500 T500"));
        let words = left_out.map(|it| format!("{it} aren't shown"));
        let nodes = window.harness.root().children_recursive();
        let label = nodes.into_iter().filter_map(|node| {
            let node = node.accesskit_node();
            node.value().or_else(|| node.label())
        });
        let said = label.into_iter().find(|it| it.ends_with("shown"));
        assert_eq!(said, words);
        let drawn = window.texts().into_iter();
        let drawn = drawn.filter(|(text, _)| text.starts_with("in"));
        assert!(drawn.count() < 40);
    }
}

/// A name that is longer than the pane is cut, and one with letters that can't be seen has their
/// numbers.
#[test]
fn a_long_name_is_cut_and_a_hidden_letter_has_its_number() {
    let mut parts = function("a: A, b: B", "\n1 cube(r) f <- a\n");
    parts.takes[0].name = text(&"long".repeat(30));
    parts.takes[1].name = text("b\u{202E}c");
    let window = Window::new(&Opened::new(parts), None, SIZE);
    let buttons = window.buttons();
    assert_eq!(buttons[0].name, format!("{} A", "long".repeat(30)));
    assert_eq!(buttons[1].name, "b[U+202E]c B");
    assert!((200.0..273.1).contains(&buttons[0].at.width()));
    window.stays_in_its_place();
    let texts = window.texts();
    let drawn = |start: &str| texts.iter().find(|(text, _)| text.starts_with(start));
    assert!(drawn("longlong").unwrap().0.ends_with('…'));
    assert!(drawn("longlong").unwrap().1.height() < 20.0);
    assert_eq!(drawn("b").unwrap().0, "b[U+202E]c B");
}

#[test]
fn a_long_name_fits_in_the_list_too() {
    let mut parts = function("a, b, c, d", "\n1 cube(r) f <- a\n");
    for (input, letter) in parts.takes.iter_mut().zip(["a", "b", "c", "d"]) {
        input.name = text(&letter.repeat(150));
    }
    let mut window = Window::new(&Opened::new(parts), None, vec2(400.0, 600.0));
    let shown = window.names().len();
    let more = window.names()[shown - 2].clone();
    window.click(&more);
    let buttons = window.buttons();
    let widths = |is_shown: bool| {
        let names = buttons.iter().filter(|told| told.name.len() == 150);
        let of_these = names.filter(|told| (told.at.max.y < 70.0) == is_shown);
        of_these.map(|told| told.at.width()).collect::<Vec<_>>()
    };
    let [shown, others] = [widths(true), widths(false)];
    assert!(!shown.is_empty() && shown.iter().all(|it| *it < 200.0));
    assert!(!others.is_empty() && others.iter().all(|it| *it > 300.0));
    assert!(
        buttons
            .iter()
            .all(|told| told.at.max.x <= 400.0 && told.at.min.x >= 0.0)
    );
}
