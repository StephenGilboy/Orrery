//! The names on the map: where they stand, which of them have room, and what they say.

use app::look;
use egui::epaint::TextShape;
use egui::text::{LayoutJob, LayoutSection};

use super::hand::Hand;
use super::*;

static OF_538: LazyLock<Arc<World>> = LazyLock::new(|| Arc::new(worlds::pull_request_538()));

/// A row of a name on screen.
#[derive(Debug, Clone)]
pub struct Row {
    pub text: String,
    pub at: Rect,
    pub size: f32,
    /// The parts of the text with a line under them, in the colour of the text.
    underlined: String,
    /// How much of the colour is there, from 0 to 255.
    pub alpha: u8,
}

pub fn rows(shapes: &[Shape]) -> Vec<Row> {
    let row = |shape: &Shape| match shape {
        // The number of a pin is in another font.
        Shape::Text(TextShape { galley, .. }) if !is_a_name(galley) => None,
        Shape::Text(TextShape { pos, galley, .. }) => Some(Row {
            text: galley.text().to_owned(),
            at: galley.rect.translate(pos.to_vec2()),
            size: galley.job.sections[0].format.font_id.size,
            underlined: underlined(&galley.job),
            alpha: galley.job.sections[0].format.color.a(),
        }),
        _ => None,
    };
    shapes.iter().filter_map(row).collect()
}

fn is_a_name(galley: &egui::Galley) -> bool {
    let sections = &galley.job.sections;
    sections[0].format.font_id.family == egui::FontFamily::Monospace
}

fn underlined(job: &LayoutJob) -> String {
    let is_lined = |part: &&LayoutSection| {
        part.format.underline.width > 0.0 && part.format.underline.color == part.format.color
    };
    let lined = job.sections.iter().filter(is_lined);
    lined
        .map(|part| &job.text[part.byte_range.start.0..part.byte_range.end.0])
        .collect()
}

/// What is written in front of this camera, with this thing selected.
fn written(
    world: &Arc<World>,
    camera: &Camera,
    selected: Option<&BlockId>,
    pane: Vec2,
) -> Vec<Row> {
    let mut zoom = zoom(world, camera.clone(), Side::Head);
    zoom.select(selected.cloned());
    rows(&shapes(&mut zoom, pane))
}

/// The text of these rows one after another.
fn joined(rows: &[Row]) -> String {
    rows.iter()
        .map(|row| row.text.as_str())
        .collect::<Vec<_>>()
        .join("")
}

/// The rows on the ground of the selected one, and all others.
fn of_selected(
    world: &Arc<World>,
    camera: &Camera,
    selected: &BlockId,
    pane: Vec2,
) -> (Vec<Row>, Vec<Row>) {
    let mut zoom = zoom(world, camera.clone(), Side::Head);
    zoom.select(Some(selected.clone()));
    let shapes = shapes(&mut zoom, pane);
    let ground = shapes.iter().find_map(|shape| match shape {
        Shape::Rect(ground) if ground.stroke.color == look::SHEET_EDGE => Some(ground.rect),
        _ => None,
    });
    let (its, others): (Vec<_>, Vec<_>) = rows(&shapes)
        .into_iter()
        .partition(|row| ground.is_some_and(|ground| ground.contains_rect(row.at)));
    if let Some(ground) = ground {
        assert!(
            Rect::from_min_size(Pos2::ZERO, pane).contains_rect(ground),
            "{ground}"
        );
        for other in &others {
            // egui moves letters to whole pixels.
            let shared = other.at.intersect(ground);
            assert!(
                shared.width() < 0.5 || shared.height() < 0.5,
                "{other:?} on the ground of {selected}"
            );
        }
    }
    (its, others)
}

/// Twenty places in a World: the whole of it, groups, Files and Functions near and far, eight of
/// them with something half open.
fn cameras(world: &World) -> Vec<Camera> {
    let by_files = |at: usize| {
        let mut groups: Vec<_> = world.groups.iter().collect();
        groups.sort_by_key(|group| std::cmp::Reverse(group.files.len()));
        groups[at]
    };
    let seen = |id: &BlockId, x, y, size| Camera {
        on: id.clone(),
        x,
        y,
        size,
        step: None,
    };
    let system = BlockId::system();
    let mut cameras = vec![
        seen(&system, 50.0, 30.0, 1.0),
        seen(&system, 50.0, 30.0, 2.0),
        seen(&system, 20.0, 20.0, 3.1),
        seen(&system, 70.0, 40.0, 3.6),
    ];
    for at in [0, 1, 4, 13] {
        let group = by_files(at);
        let id = &group.thing.id;
        cameras.push(seen(id, 50.0, 30.0, 1.0));
        cameras.push(seen(id, 30.0, 20.0, 0.55));
        let file = group
            .files
            .iter()
            .max_by_key(|file| file.functions.len())
            .unwrap();
        let id = &file.thing.id;
        cameras.push(seen(id, 50.0, 30.0, 0.56 + at as f64 / 20.0));
        cameras.push(seen(id, 40.0, 30.0, 1.0 + at as f64 / 8.0));
    }
    cameras
}

/// The solids that are more there than not, on floors that show.
fn in_the_way(world: &World, all: &[Solid]) -> Vec<Solid> {
    let (opening, whole) = standing(world, all);
    // Half open at 0.54. The place of what is inside half-open things counts from there on.
    let mut kept: Vec<_> = opening
        .iter()
        .filter(|it| it.size < 0.54)
        .map(|it| it.id.clone())
        .collect();
    kept.extend(whole.iter().map(|it| it.id.clone()));
    all.iter()
        .filter(|it| kept.contains(&it.id))
        .cloned()
        .collect()
}

#[test]
fn no_name_is_on_another_or_on_a_solid() {
    for world in [&*OF_565, &*OF_538] {
        let (mut names, mut half_open, mut pinned) = (0, 0, 0);
        for camera in cameras(world) {
            let shapes = shapes(&mut zoom(world, camera.clone(), Side::Head), PANE);
            let (rows, pins) = (rows(&shapes), pins::pins(&shapes));
            let (all, screen) = solids(world, &camera, PANE);
            pinned += pins.len();
            let on_screen = |it: &Solid| screen.shows(it, PANE);
            let solids = in_the_way(world, &all);
            let (opening, _) = standing(world, &all);
            names += rows.len();
            half_open += usize::from(opening.iter().any(on_screen));
            for (at, row) in rows.iter().enumerate() {
                let pane = Rect::from_min_size(Pos2::ZERO, PANE);
                assert!(pane.contains_rect(row.at), "{row:?} at {camera:?}");
                for other in &rows[..at] {
                    let shared = other.at.intersect(row.at);
                    let is_apart = shared.width() < 0.5 || shared.height() < 0.5;
                    assert!(is_apart, "{row:?} and {other:?} at {camera:?}");
                }
                for pin in &pins {
                    let leg = Rect::from_two_pos(pin.head.center(), pin.foot);
                    let is_on = |part: Rect| {
                        let shared = part.intersect(row.at);
                        shared.width() >= 0.5 && shared.height() >= 0.5
                    };
                    assert!(
                        !is_on(pin.head) && !is_on(leg.expand2(vec2(0.5, 0.0))),
                        "{row:?} on {pin:?} at {camera:?}"
                    );
                }
                for solid in solids.iter().filter(|it| on_screen(it)) {
                    // Points of the name, close enough together to meet any solid that is drawn.
                    let across = (0..=24).map(|i| i as f32 / 24.0);
                    let points = across.flat_map(|x| [0.1, 0.5, 0.9].map(|y| vec2(x, y)));
                    let mut points = points.map(|part| row.at.min + part * row.at.size());
                    let on = points.find(|point| screen.meets(*point, solid).is_some());
                    assert!(on.is_none(), "{row:?} on {} at {camera:?}", solid.id);
                }
            }
        }
        assert!(names > 100, "{names}");
        assert!(half_open >= 8, "{half_open}");
        assert!(pinned > 15, "{pinned}");
    }
}

/// With the names of the Packages, and the selected File's on a ground of its own.
#[test]
fn a_file_is_selected_among_others() {
    let camera = Camera {
        x: 38.0,
        size: 1.7,
        ..on("group:named:counterpoint")
    };
    let mut zoom = zoom(&OF_565, camera, Side::Head);
    zoom.select(Some(id(&format!("file:{}", worlds::CALLS))));
    assert_matches_stored(zoom, "names");
}

/// What the World lacks can't be selected, and then the one before stays.
#[test]
fn only_what_is_there_is_selected() {
    let camera = Camera::in_front_of(BlockId::system());
    let mut zoom = zoom(&OF_565, camera, Side::Head);
    let seen = |zoom: &mut Zoom| format!("{:?}", rows(&shapes(zoom, PANE)));
    let plain = seen(&mut zoom);
    zoom.select(Some(id("group:named:fugue")));
    let selected = seen(&mut zoom);
    assert_ne!(selected, plain);
    zoom.select(Some(id("group:named:nobody")));
    assert_eq!(seen(&mut zoom), selected);
    zoom.select(None);
    assert_eq!(seen(&mut zoom), plain);
}

#[test]
fn all_fourteen_are_there_in_the_first_view() {
    let rows = written(&OF_565, &Camera::in_front_of(BlockId::system()), None, PANE);
    let mut found: Vec<_> = OF_565
        .groups
        .iter()
        .map(|group| group.name.replace(' ', ""))
        .collect();
    // A name on two rows has its rows one after another.
    let mut all = joined(&rows).replace(' ', "");
    found.sort_by_key(|name| std::cmp::Reverse(name.len()));
    for name in &found {
        assert!(all.contains(name), "{name} in {rows:?}");
        all = all.replacen(name, "", 1);
    }
    assert_eq!((found.len(), all.as_str()), (14, ""));
    assert!(rows.iter().all(|row| row.size >= 10.0));
}

/// At most three rows. What needs four even at 10 has one, without its end.
#[test]
fn a_long_name_has_three_rows_or_an_end() {
    let of = |letters: usize| {
        let name = "x".repeat(letters);
        let names: Vec<_> = (0..19).map(|at| format!("f{at}")).collect();
        let mut functions: Vec<_> = names
            .iter()
            .map(|name| (name.as_str(), Edit::Same))
            .collect();
        functions.push((&name, Edit::Changed));
        let file = MadeFile::new("app/src/a.rs", Edit::Changed, &functions);
        let world = Arc::new(world_of(&[("app", "app", 900)], 10, &[file]));
        let mut rows = written(&world, &on("file:app/src/a.rs"), None, PANE);
        rows.retain(|row| row.text.starts_with('x'));
        let rows = rows.iter().map(|row| (row.text.chars().count(), row.size));
        rows.collect::<Vec<_>>()
    };
    // A row is 72 wide, which has room for 9 letters at 13 and 11 at 10.
    assert_eq!(of(9), [(9, 13.0)]);
    assert_eq!(of(27), [(9, 13.0); 3]);
    assert_eq!(of(28), [(10, 12.0), (10, 12.0), (8, 12.0)]);
    assert_eq!(of(33), [(11, 10.0); 3]);
    assert_eq!(of(34), [(11, 10.0)]);
}

/// The name of a Package lies on its ground, at its front right corner, with 6 points
/// free on the right and 8 on the left.
#[test]
fn the_name_of_a_package_stays_on_its_ground() {
    let long = format!("@{}/shop", "x".repeat(200));
    let files = [
        MadeFile::new("shop-core/src/a.rs", Edit::Changed, &[]),
        MadeFile::new("shop-wasm/src/a.rs", Edit::Same, &[]),
    ];
    let packages = [("shop-core", "shop-core", 900), ("shop-wasm", &long, 900)];
    let world = Arc::new(world_of(&packages, 10, &files));
    let groups = world.groups.iter();
    let (group, area) = groups
        .flat_map(|group| group.areas.iter().map(move |area| (group, area)))
        .find(|(_, area)| area.name == long)
        .unwrap();
    let place = area.rectangle;
    let camera = Camera {
        x: place.x + place.width / 2.0,
        y: place.y + place.depth / 2.0,
        size: 1.5,
        ..Camera::in_front_of(group.thing.id.clone())
    };
    let rows = written(&world, &camera, None, 2.0 * PANE);
    let row = rows.iter().find(|row| row.text.contains("xxx")).unwrap();
    assert!(row.text.ends_with('…') && row.size == 10.0);
    let unit = 0.94 * 1160.0 / 112.0 * 1.5 * 0.97;
    let right = 580.0 + (place.width / 2.0 - 0.2 * place.depth / 2.0) * unit;
    let left = right - place.width * unit;
    let free = [
        f64::from(row.at.left()) - left,
        right - f64::from(row.at.right()),
    ];
    assert!((free[1] - 6.0).abs() < 0.6, "{free:?}");
    assert!((7.5..14.5).contains(&free[0]), "{free:?}");
}

/// Never do the names of a thing and of what is in it stand there together.
#[test]
fn the_names_inside_come_when_that_of_the_thing_is_gone() {
    let of = id("group:named:counterpoint");
    for (size, own, inside) in [(0.5, true, false), (0.7, false, true)] {
        let camera = Camera {
            size,
            ..Camera::in_front_of(of.clone())
        };
        // A pane so large that a sheet is wide enough for a name when the names come.
        let rows = written(&OF_565, &camera, None, 2.0 * PANE);
        let has = |text: &str| rows.iter().any(|row| row.text == text);
        assert_eq!(has("Counterpoint"), own, "{size} {rows:?}");
        assert_eq!(has("calls.rs"), inside, "{size} {rows:?}");
    }
}

/// Three quarters of the way in, the names inside are half there. A smooth step is at three quarters
/// 0.67365 of the way from 34% to 74%, and at one quarter 0.32635. Then a thing's own name is half
/// gone, and that of one beside it which is too small to open is at 1 less 0.7 of the quarter.
#[test]
fn the_names_come_and_go_bit_by_bit() {
    let from = |world: &Arc<World>, on: &str, y: f64, text: &str, way: f64| {
        let camera = Camera {
            y,
            size: 0.34 + 0.4 * way,
            ..Camera::in_front_of(id(on))
        };
        let rows = written(world, &camera, None, vec2(6000.0, 1800.0));
        let row = rows.iter().find(|row| row.text == text);
        let row = row.unwrap_or_else(|| panic!("{text} in {rows:?}"));
        f32::from(row.alpha) / 255.0
    };
    let of = |world: &_, on: &_, text: &_, way| from(world, on, 30.0, text, way);
    let is_near = |found: f32, wanted: f32| (found - wanted).abs() < 0.01;
    let group = "group:named:counterpoint";
    assert!(is_near(of(&OF_565, group, "calls.rs", 1.5), 1.0));
    assert!(is_near(of(&OF_565, group, "calls.rs", 0.67365), 0.5));
    assert!(is_near(of(&OF_565, group, "Counterpoint", 0.32635), 0.5));

    let world = with_small_sheets();
    let file = "file:shop-wasm/src/large0.rs";
    assert!(is_near(of(&world, file, "large0.rs", 0.32635), 0.5));
    assert!(is_near(of(&world, file, "small0.rs", 0.32635), 0.825));
    // It stands in the corner of the Package's name.
    let file = "file:shop-wasm/src/large9.rs";
    assert!(is_near(
        from(&world, file, 110.0, "shop-wasm", 0.32635),
        0.825
    ));
}

/// The sheets of a small Package are 5.8 wide here, and those of the large one 8.3.
pub fn with_small_sheets() -> Arc<World> {
    let small = (0..2).map(|at| format!("shop-core/src/small{at}.rs"));
    let large = (0..40).map(|at| format!("shop-wasm/src/large{at}.rs"));
    let files = small.chain(large);
    let files: Vec<_> = files
        .map(|path| MadeFile::new(&path, Edit::Changed, &[]))
        .collect();
    let packages = [
        ("shop-core", "shop-core", 9),
        ("shop-wasm", "shop-wasm", 900),
    ];
    Arc::new(world_of(&packages, 10, &files))
}

/// Two names of nine letters don't fit beside each other here at one size. The changed one gets the
/// room, though the other comes before it in the row. It is the front row, where no block is in the way.
#[test]
fn what_changed_gets_room_first() {
    assert_eq!(sizes_of_two(Edit::Same, false), [13.0, 11.0]);
    assert_eq!(sizes_of_two(Edit::Changed, false), [11.0, 13.0]);
}

/// Also before one that changed.
#[test]
fn what_is_under_the_pointer_gets_room_first() {
    assert_eq!(sizes_of_two(Edit::Same, true), [11.0, 13.0]);
    let (one, other) = ((Edit::Changed, Edit::Same), (Edit::Same, Edit::Changed));
    assert_eq!(sizes_of(other, false), [11.0, 13.0]);
    assert_eq!(sizes_of(one, false), [13.0, 11.0]);
    assert_eq!(sizes_of(one, true), [11.0, 13.0]);
}

fn sizes_of_two(edit: Edit, is_hovered: bool) -> [f32; 2] {
    sizes_of((Edit::Same, edit), is_hovered)
}

/// How high the letters of those two names are, with what became of their Functions, and the
/// pointer over the second one or over nothing.
fn sizes_of((first, second): (Edit, Edit), is_hovered: bool) -> [f32; 2] {
    {
        let names: Vec<_> = (10..30).map(|number| format!("letters{number}")).collect();
        let functions = names.iter().enumerate().map(|(at, name)| {
            let edit = match at {
                15 => first,
                16 => second,
                _ => Edit::Same,
            };
            (name.as_str(), edit)
        });
        let functions: Vec<_> = functions.collect();
        let files = [
            MadeFile::new("app/src/a.rs", Edit::Changed, &functions),
            MadeFile::new("app/src/b.rs", Edit::Changed, &[]),
        ];
        let world = Arc::new(world_of(&[("app", "app", 900)], 10, &files));
        let camera = Camera {
            size: 0.8,
            ..on("file:app/src/a.rs")
        };
        let (all, screen) = solids(&world, &camera, PANE);
        let second = world.groups[0].files[0].functions.iter();
        let mut second = second.filter(|it| it.name.to_string() == "letters26");
        let second = &second.next().unwrap().thing.id;
        let solid = all.iter().find(|it| it.id == *second).unwrap();
        let corners = screen.top(solid);
        let mut hand = Hand::on(zoom(&world, camera, Side::Head), PANE);
        if is_hovered {
            let at = corners[0] + (corners[2] - corners[0]) / 2.0;
            hand.frame(vec![egui::Event::PointerMoved(at)]);
        }
        let rows = rows(hand.shapes());
        let size = |name: &str| rows.iter().find(|row| row.text == name).map(|row| row.size);
        [size("letters25").unwrap(), size("letters26").unwrap()]
    }
}

/// Files of one name are told apart by their folders, if they are in one Package.
#[test]
fn a_file_has_as_many_folders_as_it_takes() {
    let file = |path: &str| MadeFile::new(path, Edit::Same, &[("f", Edit::Same)]);
    let files = [
        file("shop-core/src/lib.rs"),
        file("shop-core/src/cart/mod.rs"),
        file("shop-core/src/pay/mod.rs"),
        file("shop-core/src/old/pay/mod.rs"),
        file("shop-wasm/src/lib.rs"),
        MadeFile::new(
            "shop-wasm/src/main.rs",
            Edit::Changed,
            &[("f", Edit::Changed)],
        ),
    ];
    let packages = [
        ("shop-core", "shop-core", 900),
        ("shop-wasm", "shop-wasm", 900),
    ];
    let world = Arc::new(world_of(&packages, 10, &files));
    let camera = Camera::in_front_of(world.groups[0].thing.id.clone());
    let rows = written(&world, &camera, None, vec2(2000.0, 1600.0));
    let mut texts: Vec<_> = rows.iter().map(|row| row.text.as_str()).collect();
    texts.sort_unstable();
    assert_eq!(
        texts,
        [
            "cart/mod.rs",
            "lib.rs",
            "lib.rs",
            "main.rs",
            "old/pay/mod.rs",
            "shop-core",
            "shop-wasm",
            "src/pay/mod.rs"
        ]
    );
}

/// What the Files are called that are changed at these paths, in the group that has them.
fn called(packages: &[(&str, &str, u64)], paths: &[&str]) -> Vec<String> {
    let files: Vec<_> = paths
        .iter()
        .map(|path| MadeFile::new(path, Edit::Changed, &[]))
        .collect();
    let world = Arc::new(world_of(packages, 10, &files));
    let group = world.groups.iter().find(|group| !group.files.is_empty());
    let camera = Camera::in_front_of(group.unwrap().thing.id.clone());
    let rows = written(&world, &camera, None, vec2(3000.0, 2400.0));
    let mut texts: Vec<_> = rows.into_iter().map(|row| row.text).collect();
    texts.sort_unstable();
    texts
}

#[test]
fn a_file_with_another_of_its_name_at_the_root_has_its_folder() {
    let packages = [("app", "app", 900)];
    assert_eq!(
        called(&packages, &["README.md", "docs/README.md"]),
        ["README.md", "docs/README.md"]
    );
}

#[test]
fn a_file_whose_end_is_part_of_a_word_needs_no_folder() {
    let packages = [("app", "app", 900)];
    let paths = ["app/pay/mod.rs", "app/src/xmod.rs", "app/src/xpay/mod.rs"];
    assert_eq!(
        called(&packages, &paths),
        ["pay/mod.rs", "xmod.rs", "xpay/mod.rs"]
    );
}

/// The File belongs to the inner Package, and has no other of its name there.
#[test]
fn a_file_of_a_package_in_another_needs_no_folder() {
    let packages = [("shop", "shop", 900), ("shop/wasm", "shop-wasm", 900)];
    assert_eq!(
        called(&packages, &["shop/src/lib.rs", "shop/wasm/src/lib.rs"]),
        ["lib.rs", "lib.rs", "shop", "shop-wasm"]
    );
}

/// A cube is 15 wide on the System's floor, and one of that floor is 0.94 of the pane's 580 by 112.
#[test]
fn a_narrow_thing_has_a_name_if_it_changed() {
    let of = |world: &Arc<World>, width: f64| {
        let size = width / (15.0 * 0.94 * 580.0 / 112.0);
        let camera = Camera {
            size,
            ..Camera::in_front_of(BlockId::system())
        };
        joined(&written(world, &camera, None, PANE))
    };
    let file = MadeFile::new("app/a.rs", Edit::Changed, &[]);
    let small = Arc::new(world_of(&[("app", "app", 900)], 10, &[file]));
    assert_eq!([15.5, 16.5].map(|width| of(&small, width)), ["", "app"]);
    let [narrow, wide] = [39.5, 40.5].map(|width| of(&OF_565, width));
    // Only the root and Counterpoint are changed, and the longer name has no room.
    assert_eq!(narrow, "(root)");
    assert!(
        wide.contains("(root)") && wide.contains("Fermata"),
        "{wide}"
    );
}

/// Its 63 sheets are narrower than 40. Three of the six changed Files find room for their names,
/// and they come before the Packages'.
#[test]
fn a_large_application_has_the_names_of_what_changed() {
    let rows = written(&OF_565, &on("group:named:counterpoint"), None, PANE);
    let texts: Vec<_> = rows.iter().map(|row| row.text.as_str()).collect();
    let expected = [
        "calls.rs",
        "acceptance.test.ts",
        "calls_behaviour.rs",
        "counterpoint-wasm",
        "@polyphony/counterpoint",
    ];
    assert_eq!(texts, expected);
}

/// Sixty blocks, each about 35 wide. In the front row, where there is room for all names, only the
/// changed one has its name.
#[test]
fn a_narrow_function_has_a_name_if_it_changed() {
    let names: Vec<_> = (0..60).map(|at| format!("f{at}")).collect();
    let edit = |at| if at == 58 { Edit::Changed } else { Edit::Same };
    let functions = names.iter().enumerate();
    let functions: Vec<_> = functions
        .map(|(at, name)| (name.as_str(), edit(at)))
        .collect();
    let file = MadeFile::new("app/src/a.rs", Edit::Changed, &functions);
    let world = Arc::new(world_of(&[("app", "app", 900)], 10, &[file]));
    let width = world.groups[0].files[0].functions[0].thing.place.width;
    let camera = Camera {
        size: 35.0 / (0.94 * 580.0 / 112.0 * width),
        ..on("file:app/src/a.rs")
    };
    let rows = written(&world, &camera, None, PANE);
    assert_eq!(joined(&rows), "f58");
}

/// The blank between two words that each fill a row stands on none.
#[test]
fn a_name_has_no_empty_row() {
    let name = format!("{} {}", "a".repeat(9), "b".repeat(9));
    let names: Vec<_> = (0..19).map(|at| format!("f{at}")).collect();
    let mut functions: Vec<_> = names
        .iter()
        .map(|name| (name.as_str(), Edit::Same))
        .collect();
    functions.push((&name, Edit::Changed));
    let file = MadeFile::new("app/src/a.rs", Edit::Changed, &functions);
    let world = Arc::new(world_of(&[("app", "app", 900)], 10, &[file]));
    let mut rows = written(&world, &on("file:app/src/a.rs"), None, PANE);
    rows.retain(|row| row.text.starts_with(['a', 'b', ' ']) || row.text.is_empty());
    let texts: Vec<_> = rows.iter().map(|row| row.text.as_str()).collect();
    assert_eq!(texts, ["a".repeat(9), "b".repeat(9)]);
    assert!(rows[1].at.top() - rows[0].at.bottom() < 1.0, "{rows:?}");
}

/// A row of 120 has room for 19 letters at 10. A narrow sheet has the whole name or none, and a
/// wide one without room for all of it the start.
#[test]
fn a_changed_file_has_a_wide_row_for_a_whole_name() {
    let at = |letters: usize, size: f64, edit| {
        let name = format!("{}.rs", "x".repeat(letters - 3));
        let others = (0..40).map(|at| format!("app/f{at}.rs"));
        let others = others.map(|path| MadeFile::new(&path, Edit::Same, &[("f", Edit::Same)]));
        let mut files: Vec<_> = others.collect();
        files.push(MadeFile::new("README.md", Edit::Changed, &[]));
        files.push(MadeFile::new(&format!("app/{name}"), edit, &[("f", edit)]));
        let world = Arc::new(world_of(&[("app", "app", 900)], 10, &files));
        let mut files = world.groups[0].files.iter();
        let file = files.find(|file| file.path.to_string().ends_with(&name));
        let place = file.unwrap().thing.place;
        // As wide on screen as asked, in the middle of the pane.
        let camera = Camera {
            size: size / (0.94 * 580.0 / 112.0 * 0.97 * place.width),
            x: place.x + place.width / 2.0,
            y: place.y + place.depth,
            ..Camera::in_front_of(world.groups[0].thing.id.clone())
        };
        let rows = written(&world, &camera, None, PANE);
        let its = rows.iter().find(|row| row.text.starts_with('x'));
        its.map(|row| (row.text.clone(), row.size))
            .unwrap_or_default()
    };
    let size_of = |letters, size, edit| at(letters, size, edit).1;
    let of = |letters, size, edit| at(letters, size, edit).0;
    let whole = |letters: usize| format!("{}.rs", "x".repeat(letters - 3));
    assert_eq!(
        [19, 20].map(|letters| of(letters, 30.0, Edit::Changed)),
        [whole(19), String::new()]
    );
    let cut = format!("{}…", "x".repeat(10));
    assert_eq!(
        [19, 20].map(|letters| of(letters, 60.0, Edit::Changed)),
        [whole(19), cut.clone()]
    );
    assert_eq!(of(19, 60.0, Edit::Same), cut);
    // On a wide sheet the row is as wide as any other's, so the name isn't smaller for the change.
    let [changed, same] = [Edit::Changed, Edit::Same].map(|edit| size_of(19, 150.0, edit));
    assert_eq!([changed, same], [13.0, 13.0]);
}

/// The full name, wherever the thing is drawn: a File's with its folders, a Function's with what
/// it belongs to.
#[test]
fn the_selected_thing_has_its_whole_name() {
    for world in [&*OF_565, &*OF_538] {
        let mut seen = 0;
        for camera in cameras(world) {
            let (all, screen) = solids(world, &camera, PANE);
            let (opening, whole) = standing(world, &all);
            let pane = Rect::from_min_size(Pos2::ZERO, PANE);
            let in_pane =
                |it: &&&Solid| screen.top(it).iter().any(|at| pane.contains(*at)) && it.size > 0.02;
            let whole: Vec<_> = whole.iter().filter(in_pane).map(|it| &it.id).collect();
            // Those that are open on the way to the camera too.
            let mut picked: Vec<_> = whole.iter().step_by(17).copied().collect();
            picked.extend(opening.iter().filter(|it| in_pane(&it)).map(|it| &it.id));
            if camera.on != BlockId::system() {
                picked.push(&camera.on);
            }
            for it in picked {
                let (rows, _) = of_selected(world, &camera, it, PANE);
                assert_eq!(
                    joined(&rows).replace(' ', ""),
                    full_name(world, it),
                    "{camera:?}"
                );
                assert!(rows.iter().all(|row| row.size == 13.0) && rows.len() <= 6);
                seen += 1;
            }
        }
        assert!(seen > 60, "{seen}");
    }
}

/// Without its spaces, since one at the end of a row isn't drawn.
fn full_name(world: &World, id: &BlockId) -> String {
    let groups = world.groups.iter();
    let name = groups
        .clone()
        .find(|group| group.thing.id == *id)
        .map(|it| it.name.clone());
    let mut files = groups.flat_map(|group| &group.files);
    let name = name.or_else(|| {
        files.find_map(|file| {
            let mut functions = file.functions.iter();
            let function = functions.find(|function| function.thing.id == *id);
            let is_it = file.thing.id == *id;
            function
                .map(|it| it.name.to_string())
                .or(is_it.then(|| file.path.to_string()))
        })
    });
    name.unwrap().replace(' ', "")
}

#[test]
fn a_selected_name_has_an_end() {
    let long = "x".repeat(100_000);
    let of = |name: &str| {
        let file = MadeFile::new("app/src/a.rs", Edit::Changed, &[(name, Edit::Changed)]);
        Arc::new(world_of(&[("app", "app", 900)], 10, &[file]))
    };
    let world = of(&long);
    let function = &world.groups[0].files[0].functions[0].thing.id;
    let (rows, _) = of_selected(&world, &on("file:app/src/a.rs"), function, PANE);
    assert_eq!(rows.len(), 6);
    assert!(joined(&rows).ends_with("x…"), "{rows:?}");
    // As wide as the pane, but for 12 on each side.
    assert!(rows.iter().all(|row| row.at.width() <= 556.0));
    assert!(rows[0].at.width() > 540.0);

    // A pane without room for a letter and an end has none.
    let world = of("x");
    let function = &world.groups[0].files[0].functions[0].thing.id;
    for width in [20.0, 28.0, 31.0] {
        let pane = vec2(width, 600.0);
        let (rows, _) = of_selected(&world, &on("file:app/src/a.rs"), function, pane);
        assert!(rows.is_empty(), "{width} {rows:?}");
    }

    // Whole on three rows.
    let long = "x".repeat(180);
    let world = of(&long);
    let function = &world.groups[0].files[0].functions[0].thing.id;
    let (rows, _) = of_selected(&world, &on("file:app/src/a.rs"), function, PANE);
    assert_eq!((rows.len(), joined(&rows)), (3, long));
}

/// Its place is below the pane, or beside it.
#[test]
fn a_selected_name_stays_in_the_pane() {
    let selected = id("group:named:counterpoint");
    for (x, y, size) in [(50.0, -20.0, 1.0), (130.0, 30.0, 1.0), (50.0, 10.0, 5.0)] {
        let camera = Camera {
            x,
            y,
            size,
            ..Camera::in_front_of(selected.clone())
        };
        let (rows, _) = of_selected(&OF_565, &camera, &selected, PANE);
        assert_eq!(rows.len(), 1, "{camera:?}");
    }
    let nowhere = Camera {
        x: 900.0,
        ..Camera::in_front_of(selected.clone())
    };
    assert!(of_selected(&OF_565, &nowhere, &selected, PANE).0.is_empty());
}

/// A character that can't be drawn or seen stands as its number, underlined (D-95).
#[test]
fn an_odd_name_is_written_with_numbers() {
    for (name, expected) in [
        ("a\u{202E}b", "a[U+202E]b"),
        ("a\u{200D}b", "a[U+200D]b"),
        ("a\nb", "a[U+000A]b"),
        ("a\u{A0}b", "a[U+00A0]b"),
        ("a\u{2003}b", "a[U+2003]b"),
        ("a\u{AD}b", "a[U+00AD]b"),
        ("a\u{FE0F}b", "a[U+FE0F]b"),
        ("e\u{301}", "e[U+0301]"),
        ("a\tb", "a[U+0009]b"),
        ("a\u{10FFFD}b", "a[U+10FFFD]b"),
        ("\u{3000}\u{3000}", "[U+3000]…"),
        (" ", "[U+0020]"),
        ("   ", "[U+0020]…"),
        ("größe", "größe"),
    ] {
        let file = MadeFile::new("app/src/a.rs", Edit::Changed, &[(name, Edit::Changed)]);
        let world = Arc::new(world_of(&[("app", "app", 900)], 10, &[file]));
        let camera = on("file:app/src/a.rs");
        let rows = written(&world, &camera, None, vec2(1200.0, 1000.0));
        assert_eq!(joined(&rows), expected, "{name:?}");
        let lined: String = rows.iter().map(|row| row.underlined.as_str()).collect();
        let number = expected
            .find('[')
            .and_then(|from| expected.get(from..=expected.find(']')?));
        assert_eq!(lined, number.unwrap_or_default(), "{name:?}");
        let id = &world.groups[0].files[0].functions[0].thing.id;
        let (rows, _) = of_selected(&world, &camera, id, PANE);
        assert_eq!(joined(&rows), expected, "{name:?} selected");
    }
}

/// A function's name is the last part of it.
#[test]
fn a_function_has_the_last_part_of_its_name() {
    let functions = [
        "Cart.pay",
        "Cart.#total",
        "Cart::empty",
        "Cart.on:click",
        "/a/:id",
        "plain",
        "odd.",
    ]
    .map(|name| (name, Edit::Same));
    let files = [
        MadeFile::new("app/src/a.rs", Edit::Same, &functions),
        MadeFile::new("app/src/b.rs", Edit::Changed, &[]),
    ];
    let world = Arc::new(world_of(&[("app", "app", 900)], 10, &files));
    let rows = written(&world, &on("file:app/src/a.rs"), None, PANE);
    let texts: Vec<_> = rows.iter().map(|row| row.text.as_str()).collect();
    assert_eq!(
        texts,
        [
            "pay", "#total", "empty", "on:click", "/a/:id", "plain", "odd."
        ]
    );
}

/// The names of Files and Functions come first: that of a Package gives way to them.
#[test]
fn the_name_of_a_package_comes_last() {
    let camera = Camera {
        x: 78.0,
        y: 40.0,
        size: 1.5,
        ..on("group:named:counterpoint")
    };
    let rows = written(&OF_565, &camera, None, PANE);
    let at = rows
        .iter()
        .position(|row| row.text == "counterpoint-wasm")
        .unwrap();
    let files = rows.iter().rposition(|row| row.text.contains(['.', '…']));
    assert!(files.unwrap() < at, "{rows:?}");
}

/// The blank at the end of a row counts for nothing: both rows have their middles under each other.
#[test]
fn a_name_on_two_rows_is_in_the_middle() {
    let rows = written(&OF_565, &Camera::in_front_of(BlockId::system()), None, PANE);
    let of = |text: &str| rows.iter().find(|row| row.text == text).unwrap();
    let [upper, lower] = [of("Shared").at, of("packages").at];
    assert!(
        (upper.center().x - lower.center().x).abs() < 0.6,
        "{upper} {lower}"
    );
}
