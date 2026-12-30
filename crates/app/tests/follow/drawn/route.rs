//! How a call gets to the Function, above the map (D-218).

use app::follow::route::{Called, HEIGHT, Route};
use egui::{Event, PointerButton, Stroke};
use service::api::{FunctionId, NarratorName, QualifiedName, RepoPath};

use super::*;

const FILE: &str = "apps/web/src/page-tools.ts";
const WHITE: egui::Color32 = look::SELECTED;

fn named(name: &str) -> FunctionId {
    FunctionId {
        path: RepoPath::new(FILE).unwrap(),
        name: QualifiedName::new(name).unwrap(),
    }
}

/// The row in a window that opens and closes what is pressed.
struct Around {
    route: Route,
    names: Vec<FunctionId>,
    by: Option<NarratorName>,
    open: Option<FunctionId>,
    /// Whether the window lets a press open the code.
    opens: bool,
    escaped: usize,
    lost: usize,
    /// How many presses of Escape were left for the window.
    left: usize,
}

struct Row {
    harness: Harness<'static, Around>,
}

fn show_row(ui: &mut egui::Ui, around: &mut Around) {
    let all = ui.ctx().content_rect().with_max_y(HEIGHT);
    let mut row = ui.new_child(UiBuilder::new().id_salt("row").max_rect(all));
    let called = (!around.names.is_empty()).then(|| Called {
        route: &around.names,
        by: around.by.as_ref(),
        open: around.open.as_ref(),
    });
    let done = around.route.show(&mut row, called);
    around.left += usize::from(ui.input(|input| input.key_pressed(Key::Escape)));
    around.lost += usize::from(done.has_lost_the_focus);
    if done.is_escaped || (done.pressed.is_some() && done.pressed == around.open) {
        around.escaped += usize::from(done.is_escaped);
        let name = around.open.take().unwrap();
        around.route.take_the_focus(&name);
        ui.ctx().request_repaint();
    } else if let Some(name) = done.pressed.filter(|_| around.opens) {
        around.open = Some(name);
    }
    // What a press of Tab goes to after the names.
    let below = egui::Rect::from_min_size(pos2(0.0, 300.0), vec2(80.0, 20.0));
    ui.put(below, egui::Button::new("The map"));
}

impl Row {
    fn new(names: &[&str], by: Option<&str>, width: f32) -> Self {
        let around = Around {
            route: Route::default(),
            names: names.iter().map(|name| named(name)).collect(),
            by: by.map(|by| NarratorName::new(by).unwrap()),
            open: None,
            opens: true,
            escaped: 0,
            lost: 0,
            left: 0,
        };
        let mut harness = Harness::builder()
            .with_size(vec2(width, 400.0))
            .with_context_setup(|context| context.set_fonts(look::fonts()))
            .allow_missing_glyphs()
            .build_ui_state(show_row, around);
        harness.run();
        Self { harness }
    }

    fn told(&self) -> &Around {
        self.harness.state()
    }

    fn state(&mut self) -> &mut Around {
        self.harness.state_mut()
    }

    fn open(&self) -> Option<&str> {
        let open = self.harness.state().open.as_ref();
        open.map(|open| open.name.as_str())
    }

    fn widen(&mut self, width: f32) {
        self.harness.set_size(vec2(width, 400.0));
        self.harness.run();
    }

    /// The names that a reader has, from the left or from the top.
    fn names(&self) -> Vec<String> {
        let nodes = self.harness.root().children_recursive();
        let buttons = nodes.filter(|node| node.accesskit_node().role() == Role::Button);
        let names = buttons.filter_map(|node| node.accesskit_node().label());
        names.filter(|name| name != "The map").collect()
    }

    fn at(&self, name: &str) -> Rect {
        self.harness
            .get_by_role_and_label(Role::Button, name)
            .rect()
    }

    fn is_on(&self, name: &str) -> bool {
        let button = self.harness.get_by_role_and_label(Role::Button, name);
        button.accesskit_node().toggled() == Some(Toggled::True)
    }

    fn click(&mut self, name: &str) {
        let at = self.at(name).center();
        self.harness
            .input_mut()
            .events
            .push(Event::PointerMoved(at));
        for pressed in [true, false] {
            self.harness.input_mut().events.push(Event::PointerButton {
                pos: at,
                button: PointerButton::Primary,
                pressed,
                modifiers: Modifiers::NONE,
            });
        }
        self.harness.run();
        self.harness.input_mut().events.push(Event::PointerGone);
        self.harness.run();
    }

    fn press(&mut self, key: Key) {
        self.harness.key_press(key);
        self.harness.run();
    }

    fn focus(&self) -> Option<String> {
        let mut nodes = self.harness.root().children_recursive();
        let found = nodes.find(|node| node.accesskit_node().is_focused());
        found.and_then(|node| node.accesskit_node().label())
    }

    /// Each text that is drawn in the row, where it is and in which colours.
    fn texts(&self) -> Vec<(String, Rect, Vec<egui::Color32>)> {
        let shapes = self.harness.output().shapes.iter();
        let texts = shapes.filter_map(|clipped| match &clipped.shape {
            egui::Shape::Text(text) => {
                let at = text.galley.rect.translate(text.pos.to_vec2());
                let rows = text.galley.rows.iter().map(|row| row.text());
                let glyphs = text.galley.job.sections.iter();
                let colours = glyphs.map(|section| match section.format.color {
                    egui::Color32::PLACEHOLDER => text.fallback_color,
                    color => color,
                });
                let colours = colours.collect();
                Some((rows.collect::<Vec<_>>().join("\n"), at, colours))
            }
            _ => None,
        });
        let mut texts: Vec<_> = texts.filter(|(_, at, _)| at.max.y <= HEIGHT).collect();
        texts.sort_by(|one, other| one.1.min.x.total_cmp(&other.1.min.x));
        texts
    }

    fn words(&self) -> Vec<String> {
        self.texts().into_iter().map(|(text, ..)| text).collect()
    }

    /// The labels that a reader hears.
    fn labels(&self) -> Vec<String> {
        let nodes = self.harness.root().children_recursive();
        let labels = nodes.filter(|node| node.accesskit_node().role() == Role::Label);
        let of =
            |node: egui_kittest::Node<'_>| node.value().or_else(|| node.accesskit_node().label());
        labels.filter_map(of).collect()
    }

    fn rects(&self) -> Vec<(Rect, egui::Color32, Stroke)> {
        let shapes = self.harness.output().shapes.iter();
        let rects = shapes.filter_map(|clipped| match &clipped.shape {
            egui::Shape::Rect(rect) => Some((rect.rect, rect.fill, rect.stroke)),
            _ => None,
        });
        rects.collect()
    }
}

fn heard(name: &str) -> String {
    format!("{name} in page-tools.ts")
}

const TWO: [&str; 2] = ["runTool", "publishPage"];
/// As wide as two of [`LONG`] need, and no third.
const MIDDLE: f32 = 700.0;
const LONG: [&str; 4] = [
    "theFirstOfAllThatCallsAnything",
    "theSecondThatIsCalledByIt",
    "theThirdThatIsCalledByThat",
    "theNearestToTheOneOnTheMap",
];

#[test]
fn from_where_a_call_enters_to_the_one_that_calls_it() {
    let row = Row::new(&TWO, Some("Claude"), 580.0);
    let words = [
        "Called by",
        "runTool",
        "›",
        "publishPage",
        "generated by Claude",
    ];
    assert_eq!(row.words(), words);
    assert_eq!(row.names(), TWO.map(heard));
    assert_eq!(row.labels(), ["Called by", "generated by Claude"]);
    let texts = row.texts();
    for (left, right) in texts.iter().zip(&texts[1..]) {
        assert!(left.1.max.x + 5.0 <= right.1.min.x, "{left:?} {right:?}");
    }
    let middle = |at: Rect| at.center().y;
    assert!(
        texts
            .iter()
            .all(|(_, at, _)| (middle(*at) - HEIGHT / 2.0).abs() < 1.0)
    );
    let colours: Vec<_> = texts.into_iter().map(|(.., colours)| colours[0]).collect();
    let (bright, pale) = (look::ON_MAP, look::KEYS);
    assert_eq!(colours, [bright, bright, pale, bright, pale]);
    let ground = Rect::from_min_size(pos2(0.0, 0.0), vec2(580.0, HEIGHT));
    let mut rects = row.rects().into_iter();
    assert!(rects.any(|(at, fill, _)| at == ground && fill == look::MAP));

    // Without a name nobody is named, and one alone has nothing between.
    let row = Row::new(&["runTool"], None, 580.0);
    assert_eq!(row.words(), ["Called by", "runTool", "generated"]);
}

#[test]
fn without_a_route_only_the_ground_is_there() {
    let mut row = Row::new(&[], Some("Claude"), 580.0);
    assert_eq!(
        (row.words(), row.names(), row.labels()),
        (vec![], vec![], vec![])
    );
    let ground = Rect::from_min_size(pos2(0.0, 0.0), vec2(580.0, HEIGHT));
    let is_ground =
        |(at, fill, _): &(Rect, egui::Color32, Stroke)| *at == ground && *fill == look::MAP;
    assert!(row.rects().iter().any(is_ground));
    row.press(Key::Tab);
    assert_eq!(row.focus().as_deref(), Some("The map"));
}

/// What gives way, in this order: the writer's name, those that enter first, the letters of the
/// nearest. At each width as much is there as has room.
#[test]
fn what_has_no_room_gives_way_and_the_nearest_stays() {
    let by = "A writer whose name is long";
    let mut stages = vec![];
    let mut room: Option<f32> = None;
    for width in (280..=1440).rev().step_by(4) {
        let row = Row::new(&LONG, Some(by), width as f32);
        let texts = row.texts();
        let end = texts.last().unwrap().1.max.x;
        assert!(end <= width as f32 - 13.9, "{width}: {end}");
        let last = texts.last().unwrap().0.clone();
        let names = row.names();
        assert_eq!(names.last().unwrap(), &heard(LONG[3]), "{width}");
        let behind = names[0]
            .strip_suffix(" more")
            .map_or(0, |count| count.parse().unwrap());
        let between = row.words().iter().filter(|text| *text == "›").count();
        assert_eq!(between, names.len() - 1);
        let shown: Vec<_> = LONG[behind..].iter().map(|name| heard(name)).collect();
        assert_eq!(names[usize::from(behind > 0)..], shown, "{width}");
        let nearest = &texts[texts.len() - 2].0;
        let is_cut = nearest != LONG[3];
        assert!(!is_cut || nearest.ends_with('…'), "{nearest}");
        let writer = last.strip_prefix("generated by ").map(|name| name == by);
        let is_whole = last == format!("generated by {by}");
        assert_eq!(writer == Some(true), is_whole);
        assert!(writer != Some(false) || last.ends_with('…'), "{last}");
        // A reader hears all of it at each width.
        let whole = format!("generated by {by}");
        assert_eq!(row.labels(), ["Called by".to_owned(), whole]);
        let stage = match (writer, behind, is_cut) {
            (Some(true), 0, false) => 0,
            (Some(false), 0, false) => 1,
            (None, behind, false) => 2 + behind,
            (None, 3, true) => 6,
            other => panic!("{width}: {other:?}"),
        };
        // Wide enough for one more, it would be there.
        if stages.last() != Some(&stage) {
            stages.push(stage);
            room = None;
        }
        let free = width as f32 - 14.0 - end;
        if stage == 6 {
            // Cut where a letter ends, so up to one of them is free.
            let chip = row.at(&heard(LONG[3])).width();
            assert!(free < 9.0 && chip + free >= 31.9, "{width}: {free}");
        } else {
            assert!(room.is_none_or(|before| free < before + 14.0), "{width}");
            room = Some(free);
        }
    }
    assert_eq!(stages, [0, 1, 2, 3, 4, 5, 6]);
}

#[test]
fn a_press_opens_one_and_the_next_press_closes_it() {
    let mut row = Row::new(&TWO, Some("Claude"), 580.0);
    let [run, publish] = TWO.map(heard);
    assert!(!row.is_on(&run) && !row.is_on(&publish));
    row.click(&publish);
    assert_eq!(row.open(), Some("publishPage"));
    assert!(!row.is_on(&run) && row.is_on(&publish));
    assert_eq!(row.focus(), Some(publish.clone()));
    // The one that is open has a bright edge, and what has the focus a white line around it.
    let (chip, ring) = (row.at(&publish), row.at(&publish).expand(1.0));
    let edge = |row: &Row, of: Rect, width: f32| {
        let rects = row.rects().into_iter();
        let its = rects.filter(|(at, _, line)| *at == of && line.width == width);
        its.map(|(.., line)| line.color).collect::<Vec<_>>()
    };
    assert_eq!(edge(&row, chip, 1.0), [WHITE]);
    assert_eq!(edge(&row, ring, 2.0), [WHITE]);
    let other = row.at(&run);
    assert_eq!(edge(&row, other, 1.0), [look::SHEET_EDGE]);
    assert_eq!(edge(&row, other.expand(1.0), 2.0), []);
    row.click(&run);
    assert_eq!(row.open(), Some("runTool"));
    row.click(&run);
    assert_eq!((row.open(), row.focus()), (None, Some(run.clone())));
    for key in [Key::Enter, Key::Space] {
        row.press(key);
        assert_eq!(row.open(), Some("runTool"));
        row.press(key);
        assert_eq!((row.open(), row.focus()), (None, Some(run.clone())));
    }
    assert_eq!(row.told().lost, 0);
}

#[test]
fn escape_closes_what_is_open_only_on_its_own_name() {
    let mut row = Row::new(&TWO, Some("Claude"), 580.0);
    let [run, publish] = TWO.map(heard);
    row.click(&publish);
    row.press(Key::Escape);
    assert_eq!((row.open(), row.told().escaped), (None, 1));
    assert_eq!(row.focus(), Some(publish.clone()));
    // With nothing open it is no business of the row.
    row.press(Key::Tab);
    row.click(&publish);
    let lets = |row: &mut Row, name: &str| {
        let button = row.harness.get_by_role_and_label(Role::Button, name);
        button.focus();
        row.harness.run();
        row.press(Key::Escape);
        assert_eq!(row.open(), Some("publishPage"), "{name}");
        assert_eq!(row.told().escaped, 1);
    };
    lets(&mut row, &run);
    lets(&mut row, "The map");
}

/// egui takes the focus away at each press of a held Escape.
#[test]
fn a_held_escape_leaves_the_focus_on_the_name() {
    let mut row = Row::new(&TWO, Some("Claude"), 580.0);
    let publish = heard("publishPage");
    row.click(&publish);
    for (pressed, repeat) in [(true, false), (true, true), (true, true), (false, false)] {
        row.harness.input_mut().events.push(Event::Key {
            key: Key::Escape,
            physical_key: None,
            pressed,
            repeat,
            modifiers: Modifiers::NONE,
        });
        row.harness.run();
        assert_eq!((row.open(), row.focus()), (None, Some(publish.clone())));
    }
    assert_eq!((row.told().escaped, row.told().lost), (1, 0));
}

#[test]
fn those_that_have_no_room_are_in_a_list() {
    let mut row = Row::new(&LONG, Some("Claude"), MIDDLE);
    assert_eq!(
        row.names(),
        ["2 more".to_owned(), heard(LONG[2]), heard(LONG[3])]
    );
    assert!(!row.is_on("2 more"));
    row.click("2 more");
    let [first, second, ..] = LONG.map(heard);
    let all = row.names();
    assert!(all.contains(&first) && all.contains(&second), "{all:?}");
    assert!(row.at(&first).max.y <= row.at(&second).min.y);
    assert!(row.at(&first).min.y >= HEIGHT - 6.0);
    row.click(&second);
    assert_eq!(row.open(), Some(LONG[1]));
    let on = format!("2 more, {second}");
    assert_eq!(row.names(), [on.clone(), heard(LONG[2]), heard(LONG[3])]);
    assert!(row.is_on(&on));
    assert_eq!(row.focus(), Some(on.clone()));
    // In the list it is the one that is marked.
    row.click(&on);
    assert!(row.is_on(&second) && !row.is_on(&first));
    // Escape closes the list, and then the code.
    row.press(Key::Escape);
    assert_eq!((row.open(), row.names().len()), (Some(LONG[1]), 3));
    assert_eq!((row.told().left, row.focus()), (0, Some(on.clone())));
    row.press(Key::Escape);
    assert_eq!((row.open(), row.told().escaped), (None, 1));
    assert_eq!(row.focus().as_deref(), Some("2 more"));
    assert!(!row.is_on("2 more"));
    // A press on the open one in the list closes its code too.
    row.click("2 more");
    row.click(&first);
    row.click(&format!("2 more, {first}"));
    row.click(&first);
    assert_eq!((row.open(), row.focus().as_deref()), (None, Some("2 more")));
    assert_eq!(row.told().lost, 0);
}

/// The list goes by a click beside it, and the keys reach what is in it.
#[test]
fn the_list_can_be_left_and_used_with_the_keys() {
    let mut row = Row::new(&LONG, Some("Claude"), MIDDLE);
    row.press(Key::Tab);
    assert_eq!(row.focus().as_deref(), Some("2 more"));
    row.press(Key::Enter);
    assert_eq!(row.names().len(), 5);
    let first = heard(LONG[0]);
    for _ in 0..5 {
        if row.focus() == Some(first.clone()) {
            break;
        }
        row.press(Key::Tab);
    }
    row.press(Key::Enter);
    assert_eq!(row.open(), Some(LONG[0]));
    assert_eq!(row.focus(), Some(format!("2 more, {first}")));
    row.press(Key::Enter);
    assert_eq!(row.names().len(), 5);
    row.click("The map");
    assert_eq!(row.names().len(), 3);
    assert_eq!(row.open(), Some(LONG[0]));
}

/// With each width the same Function has the focus, or what stands for it.
#[test]
fn the_focus_goes_with_a_name_into_the_list_and_out_of_it() {
    let mut row = Row::new(&LONG, Some("Claude"), 1300.0);
    let second = heard(LONG[1]);
    row.click(&second);
    row.widen(MIDDLE);
    assert_eq!(row.focus(), Some(format!("2 more, {second}")));
    row.widen(1300.0);
    assert_eq!(row.focus(), Some(second.clone()));
    // Not open, the button stands for it as well, and then for itself.
    row.click(&second);
    row.widen(MIDDLE);
    assert_eq!(row.focus().as_deref(), Some("2 more"));
    row.widen(1300.0);
    assert_eq!(row.focus(), Some(heard(LONG[0])));
    assert_eq!(row.told().lost, 0);
}

/// Another route can come at any time, and none.
#[test]
fn with_its_name_gone_the_focus_is_told_to_be_lost_once() {
    for has_route in [true, false] {
        let mut row = Row::new(&TWO, Some("Claude"), 580.0);
        let run = heard("runTool");
        row.click(&run);
        row.state().names = if has_route {
            vec![named("other")]
        } else {
            vec![]
        };
        row.harness.run();
        assert_eq!((row.told().lost, row.open()), (1, Some("runTool")));
        // The code is closed then with its own button.
        let around = row.state();
        let open = around.open.take().unwrap();
        around.route.take_the_focus(&open);
        row.harness.run();
        assert_eq!(row.told().lost, 2);
        row.harness.run();
        assert_eq!(row.told().lost, 2);
    }
    // With the focus elsewhere nothing is lost, also if it goes there at the same time.
    for is_at_once in [false, true] {
        let mut row = Row::new(&TWO, Some("Claude"), 580.0);
        row.click(&heard("runTool"));
        row.harness.get_by_label("The map").focus();
        if !is_at_once {
            row.harness.run();
        }
        row.state().names = vec![];
        row.harness.run();
        let now = (row.told().lost, row.focus());
        assert_eq!(now, (0, Some("The map".into())), "{is_at_once}");
    }
}

/// Not even in a pane that is too narrow for the window goes the nearest one.
#[test]
fn the_nearest_is_never_narrower_than_its_least() {
    let row = Row::new(&LONG, Some("Claude"), 200.0);
    let chip = row.at(&heard(LONG[3])).width();
    assert!((28.0..=32.0).contains(&chip), "{chip}");
}

#[test]
fn the_whole_name_stands_under_the_pointer() {
    let mut row = Row::new(&LONG, Some("Claude"), 280.0);
    let nearest = heard(LONG[3]);
    let is_told = |row: &Row| {
        let shapes = row.harness.output().shapes.iter();
        shapes.clone().any(|clipped| match &clipped.shape {
            egui::Shape::Text(text) => text.galley.text() == nearest,
            _ => false,
        })
    };
    assert!(!is_told(&row));
    let at = row.at(&nearest).center();
    row.harness.input_mut().events.push(Event::PointerMoved(at));
    row.harness.run_steps(120);
    assert!(is_told(&row));
}

/// A name that isn't of plain letters is written as everywhere else.
#[test]
fn a_name_that_would_mislead_is_written_out() {
    let row = Row::new(&["a\u{202E}b"], Some("Cl\u{202E}aude"), 580.0);
    for text in row
        .words()
        .into_iter()
        .chain(row.names())
        .chain(row.labels())
    {
        assert!(!text.contains('\u{202E}'), "{text}");
    }
    assert!(row.names()[0].contains("202E"), "{:?}", row.names());
}
