//! The settings hold other servers' keys. Nothing of them is shown, and nothing is changed: each
//! look in these tests compares the folder before and after (`World::look`).

use std::fs::{self, File, Permissions};
use std::os::unix::fs::{PermissionsExt, symlink};
use std::os::unix::net::UnixListener;

use proptest::prelude::*;
use serde_json::{Value, json};

use super::world::World;

/// Everything that is somebody's has KEY or 4242 in it, the wrong entry for Orrery too.
fn with_keys() -> String {
    json!({
        "KEY top": "KEY value", "number": 4242, "list": ["KEY", {"KEY": 42.42}],
        "mcpServers": {
            "KEY name": {"command": "KEY", "args": ["--KEY"], "env": {"KEY_é": "KEY \"\\\n"}},
            "orrery": {"command": "/KEY/x", "args": ["KEY"], "env": {"KEY": "KEY"}, "KEY": "KEY"},
        },
        "other KEY": null,
    })
    .to_string()
}

fn shows_none(world: &World, settings: &[u8]) {
    let report = world.check(settings);
    let said = report.to_string().replace(&world.path(""), "");
    assert!(!said.contains("KEY") && !said.contains("42"), "{said}");
    assert!(!report.is_ready());
}

#[test]
fn given_keys_in_the_settings_when_checked_then_no_name_and_no_value_is_shown() {
    let world = World::new();
    let whole = with_keys();
    shows_none(&world, whole.as_bytes());
    let said = world.check(&whole).to_string();
    assert!(said.contains("\nOther servers in them: 1\n"), "{said}");
    shows_none(&world, whole.replace("/KEY/x", "KEY").as_bytes());
    for wrong in ["\"KEY\"", "[\"KEY\"]", "4242"] {
        let entry = format!("{{\"mcpServers\": {{\"orrery\": {wrong}}}}}");
        shows_none(&world, entry.as_bytes());
        shows_none(&world, format!("{{\"mcpServers\": {wrong}}}").as_bytes());
        shows_none(&world, wrong.as_bytes());
    }
}

#[test]
fn given_settings_broken_at_any_place_when_checked_then_nothing_of_them_is_shown() {
    let world = World::new();
    let whole = with_keys().into_bytes();
    // A column can be 42 as well, so here only the words are looked for.
    let shows_no_word = |settings: &[u8]| {
        let said = world.check(settings).to_string();
        assert!(!said.contains("KEY"), "{said}");
    };
    for at in 0..whole.len() {
        shows_no_word(&whole[..at]);
        for byte in *b"\"{}:,\\\n\xffK" {
            let mut broken = whole.clone();
            broken[at] = byte;
            shows_no_word(&broken);
        }
    }
}

#[test]
fn given_something_else_than_a_file_when_checked_then_it_says_so_and_ends() {
    let not_a_file = "\n\n1. What is there is no ordinary file, so it was not opened. Find out \
                      what it is before you change it.\n\nPut that right first, then run this \
                      again.\n";
    let world = World::new();
    fs::create_dir(&world.settings).unwrap();
    assert!(world.look().to_string().ends_with(not_a_file));

    let world = World::new();
    let _socket = UnixListener::bind(&world.settings).unwrap();
    assert!(world.look().to_string().ends_with(not_a_file));

    // To read this one never ends, as with a pipe.
    let world = World::new();
    symlink("/dev/zero", &world.settings).unwrap();
    assert!(world.look().to_string().ends_with(not_a_file));

    let world = World::new();
    symlink(world.folder.join("nowhere"), &world.settings).unwrap();
    let said = world.look().to_string();
    assert!(said.contains("1. There is no settings file."), "{said}");

    // A link to a file is followed, as the app does.
    let world = World::new();
    fs::write(world.folder.join("real"), "").unwrap();
    symlink(world.folder.join("real"), &world.settings).unwrap();
    let said = world.look().to_string();
    assert!(said.contains("1. The file is empty."), "{said}");
}

#[test]
fn given_settings_that_can_not_be_read_when_checked_then_it_says_why() {
    let world = World::new();
    fs::write(&world.settings, "{}").unwrap();
    fs::set_permissions(&world.settings, Permissions::from_mode(0o000)).unwrap();
    // Nothing stops the superuser.
    if File::open(&world.settings).is_err() {
        let said = world.look().to_string();
        let sentence = "1. The file can't be read: permission denied. See who may read it with \
                        ls -l.\n";
        assert!(said.contains(sentence), "{said}");
    }

    // This one stops the superuser too: a link to itself.
    let world = World::new();
    symlink(&world.settings, &world.settings).unwrap();
    let said = world.look().to_string();
    assert!(said.contains("1. The file can't be read: "), "{said}");
}

#[test]
fn given_a_program_with_any_path_when_its_lines_are_pasted_then_they_name_it() {
    let mut world = World::new();
    world.program = world.path("a \"b\" \\ \n\u{1b}[2J é, \"x\": {");
    File::create(&world.program).unwrap();
    let said = world.check("").to_string();
    let (before, lines) = said.split_once(":\n\n").unwrap();
    assert!(!before.contains('\u{1b}') && !lines.contains('\u{1b}'));
    let settings: Value = serde_json::from_str(lines).unwrap();
    let command = &settings["mcpServers"]["orrery"]["command"];
    assert_eq!(command, &json!(world.program));
    let ready = world.check(lines);
    assert!(ready.is_ready());
    assert!(!ready.to_string().contains('\u{1b}'));
}

/// One field of an entry, or none.
fn field(name: &'static str, values: &'static [&'static str]) -> impl Strategy<Value = String> {
    let value = prop::sample::select(values);
    let field = value.prop_map(move |value| format!("\"{name}\": {value}"));
    prop_oneof![3 => field, 1 => Just(String::new())]
}

fn an_entry() -> impl Strategy<Value = String> {
    let field = prop_oneof![
        3 => field("command", &["THIS", "THIS", "THIS", "\"/KEY\"", "null"]),
        1 => field("args", &["[]", "[]", "[\"KEY\"]", "[[]]", "null", "{}"]),
        1 => field("env", &["{}", "{}", "{\"ORRERY_DATA_FOLDER\": \"/KEY\"}", "[]"]),
        1 => field("url", &["\"KEY\""]),
    ];
    prop::collection::vec(field, 0..4).prop_map(|mut fields| {
        fields.retain(|field| !field.is_empty());
        format!("{{{}}}", fields.join(", "))
    })
}

fn some_settings() -> impl Strategy<Value = String> {
    let name = prop::sample::select(&["orrery", "orrery", "orrery", "KEY", "Orrery"][..]);
    let server = (name, an_entry()).prop_map(|(name, entry)| format!("\"{name}\": {entry}"));
    let servers = prop::collection::vec(server, 0..3);
    let name = prop::sample::select(&["mcpServers", "mcpServers", "mcpServers", "KEY"][..]);
    let block =
        (name, servers).prop_map(|(name, all)| format!("\"{name}\": {{{}}}", all.join(",")));
    prop::collection::vec(block, 0..3).prop_map(|blocks| format!("{{{}}}", blocks.join(",")))
}

const PIECES: &[&[u8]] = &[
    b"{",
    b"}",
    b"[",
    b"]",
    b":",
    b",",
    b"\"KEY\"",
    b"\"mcpServers\"",
    b"\"orrery\"",
    b"\"command\"",
    b"KEY",
    b"4",
    b"null",
    b"\"",
    b"\\",
    b"\n",
    b"\xc3",
    b"\xef\xbb\xbf",
];

proptest! {
    /// `Value` keeps the last of two with one name, as the app's own parser does.
    #[test]
    fn whatever_is_ready_starts_this_program_and_nothing_is_shown(settings in some_settings()) {
        let world = World::new();
        let settings = settings.replace("THIS", &json!(world.program).to_string());
        let report = world.check(&settings);
        prop_assert!(!report.to_string().contains("KEY"));
        let seen: Value = serde_json::from_str(&settings).unwrap();
        let entry = &seen["mcpServers"]["orrery"];
        let nothing = |field: &str| match &entry[field] {
            Value::Null => true,
            Value::Array(all) => all.is_empty(),
            Value::Object(all) => all.is_empty(),
            _ => false,
        };
        if report.is_ready() {
            prop_assert_eq!(&entry["command"], &json!(world.program));
            prop_assert!(nothing("args") && nothing("env") && nothing("url"));
        }
    }

    #[test]
    fn no_bytes_are_shown_or_changed(
        pieces in prop::collection::vec(prop::sample::select(PIECES), 0..12),
    ) {
        let said = World::new().check(pieces.concat()).to_string();
        prop_assert!(!said.contains("KEY"));
    }
}
