//! What Stephen runs: `setup`, `check` and `remove`, on a folder that stands for the app's.
#![cfg(test)]

mod folder;

use std::fs;
use std::os::unix::fs::PermissionsExt;

use folder::Folder;
use orrery_ping::log::{Entry, Event, read, summary};
use orrery_ping::steps::{Places, check, remove, setup};
use serde_json::{Value, json};

const OTHERS: &str = r#"{
  "zeta": 1,
  "mcpServers": {
    "notes": { "command": "/opt/notes", "env": { "KEY": "s3cret" } },
    "files": { "command": "npx", "args": ["-y", "files"] },
    "mail": { "command": "mail" }
  },
  "alpha": { "theme": "dark" }
}"#;

fn places(folder: &Folder) -> Places {
    fs::create_dir_all(folder.path("Claude")).unwrap();
    Places {
        settings: folder.path("Claude/claude_desktop_config.json"),
        log: folder.path("ping-log.txt"),
        program: folder.path("orrery-ping"),
    }
}

fn with_settings(folder: &Folder, text: &str) -> Places {
    let places = places(folder);
    fs::write(&places.settings, text).unwrap();
    places
}

fn settings(places: &Places) -> Value {
    serde_json::from_str(&fs::read_to_string(&places.settings).unwrap()).unwrap()
}

fn write_log(places: &Places, entries: &[(u64, &str, Event)]) {
    let lines = entries.iter().map(|(at_ms, copy, event)| {
        serde_json::to_string(&Entry {
            at_ms: *at_ms,
            copy: (*copy).into(),
            event: event.clone(),
        })
        .unwrap()
            + "\n"
    });
    fs::write(&places.log, lines.collect::<String>()).unwrap();
}

fn connected() -> Event {
    Event::Connected {
        app: "claude".into(),
        version: "1.2".into(),
        protocol: "2025-11-25".into(),
    }
}

fn names(folder: &Folder) -> Vec<String> {
    let mut names: Vec<_> = fs::read_dir(folder.path("Claude"))
        .unwrap()
        .map(|f| f.unwrap().file_name().into_string().unwrap())
        .collect();
    names.sort();
    names
}

#[test]
fn given_other_servers_when_set_up_then_ours_is_added_and_everything_else_stays_in_its_order() {
    let folder = Folder::new();
    let places = with_settings(&folder, OTHERS);
    setup(&places).unwrap();
    let mut expected: Value = serde_json::from_str(OTHERS).unwrap();
    expected["mcpServers"]["orrery-ping"] =
        json!({"command": places.program, "args": ["serve", places.log]});
    // As text, since two objects are equal in any order.
    assert_eq!(settings(&places).to_string(), expected.to_string());
}

#[test]
fn given_a_setup_when_removed_then_the_settings_are_as_before_and_the_copy_is_gone() {
    let folder = Folder::new();
    let places = with_settings(&folder, OTHERS);
    setup(&places).unwrap();
    assert_eq!(fs::read_to_string(places.copy()).unwrap(), OTHERS);
    remove(&places).unwrap();
    let before: Value = serde_json::from_str(OTHERS).unwrap();
    assert_eq!(settings(&places).to_string(), before.to_string());
    assert_eq!(names(&folder), ["claude_desktop_config.json"]);
}

#[test]
fn given_what_the_app_changed_since_when_removed_then_only_our_server_goes() {
    let folder = Folder::new();
    let places = with_settings(&folder, OTHERS);
    setup(&places).unwrap();
    let mut changed = settings(&places);
    changed["later"] = json!(true);
    changed["mcpServers"]["newer"] = json!({"command": "newer"});
    fs::write(&places.settings, changed.to_string()).unwrap();
    remove(&places).unwrap();
    changed["mcpServers"]
        .as_object_mut()
        .unwrap()
        .shift_remove("orrery-ping");
    assert_eq!(settings(&places).to_string(), changed.to_string());
}

#[test]
fn given_settings_without_servers_when_set_up_then_ours_is_there() {
    for text in [
        None,
        Some(""),
        Some(" \n"),
        Some("{}"),
        Some(r#"{"theme":"dark"}"#),
    ] {
        let folder = Folder::new();
        let places = places(&folder);
        if let Some(text) = text {
            fs::write(&places.settings, text).unwrap();
        }
        let said = setup(&places).unwrap();
        assert_eq!(
            settings(&places)["mcpServers"].as_object().unwrap().len(),
            1,
            "{text:?}"
        );
        assert_eq!(places.copy().exists(), text.is_some());
        assert_eq!(said.contains("cp "), text.is_some(), "{said}");
        remove(&places).unwrap();
        assert_eq!(settings(&places)["mcpServers"], json!({}));
        assert_eq!(names(&folder), ["claude_desktop_config.json"]);
    }
}

#[test]
fn given_a_setup_when_set_up_again_then_the_settings_and_the_first_copy_stay() {
    let folder = Folder::new();
    let places = with_settings(&folder, OTHERS);
    setup(&places).unwrap();
    let after = fs::read_to_string(&places.settings).unwrap();
    setup(&places).unwrap();
    assert_eq!(fs::read_to_string(&places.settings).unwrap(), after);
    assert_eq!(fs::read_to_string(places.copy()).unwrap(), OTHERS);
}

#[test]
fn given_a_copy_left_from_long_ago_when_set_up_then_the_copy_is_of_the_settings_now() {
    let folder = Folder::new();
    let places = with_settings(&folder, OTHERS);
    fs::write(places.copy(), "old").unwrap();
    setup(&places).unwrap();
    assert_eq!(fs::read_to_string(places.copy()).unwrap(), OTHERS);
}

#[test]
fn given_settings_we_do_not_understand_when_set_up_or_removed_then_nothing_is_written_and_no_key_is_shown()
 {
    let other = r#"{"mcpServers":{"orrery-ping":{"command":"/else","args":["s3cret"]}}}"#;
    for text in [
        r#"{"KEY":"s3cret",}"#,
        r#"["s3cret"]"#,
        r#"{"mcpServers":["s3cret"]}"#,
        other,
    ] {
        let folder = Folder::new();
        let places = with_settings(&folder, text);
        fs::write(&places.log, "before\n").unwrap();
        for step in [setup, remove] {
            let said = step(&places).unwrap_err();
            assert!(!said.contains("s3cret"), "{said}");
            assert_eq!(fs::read_to_string(&places.settings).unwrap(), text);
            assert_eq!(names(&folder), ["claude_desktop_config.json"]);
            assert_eq!(fs::read_to_string(&places.log).unwrap(), "before\n");
        }
    }
}

#[test]
fn given_several_gaps_when_set_up_then_all_are_listed_and_nothing_is_changed() {
    let folder = Folder::new();
    let mut places = with_settings(&folder, "[]");
    places.log = folder.path("missing/ping-log.txt");
    fs::create_dir(folder.path("Claude/claude_desktop_config.json.new")).unwrap();
    let said = setup(&places).unwrap_err();
    assert_eq!(said.matches("\n- ").count(), 3, "{said}");
    assert!(said.contains("Nothing was changed"), "{said}");
    assert_eq!(fs::read_to_string(&places.settings).unwrap(), "[]");
}

#[test]
fn given_no_folder_of_the_app_when_set_up_then_it_says_so_and_makes_none() {
    let folder = Folder::new();
    let places = places(&folder);
    fs::remove_dir(folder.path("Claude")).unwrap();
    assert!(setup(&places).unwrap_err().contains("Claude app"));
    assert!(!folder.path("Claude").exists());
}

#[test]
fn given_a_copy_that_cannot_be_made_when_set_up_then_the_settings_stay_as_they_are() {
    let folder = Folder::new();
    let places = with_settings(&folder, OTHERS);
    fs::create_dir(places.copy()).unwrap();
    setup(&places).unwrap_err();
    assert_eq!(fs::read_to_string(&places.settings).unwrap(), OTHERS);
    assert_eq!(names(&folder).len(), 2);
}

#[test]
fn given_settings_that_cannot_be_written_when_removed_then_the_copy_stays_and_is_named() {
    let folder = Folder::new();
    let places = with_settings(&folder, OTHERS);
    setup(&places).unwrap();
    let after = fs::read_to_string(&places.settings).unwrap();
    fs::create_dir(folder.path("Claude/claude_desktop_config.json.new")).unwrap();
    let said = remove(&places).unwrap_err();
    assert!(said.contains(places.copy().to_str().unwrap()), "{said}");
    assert_eq!(fs::read_to_string(&places.settings).unwrap(), after);
    assert_eq!(fs::read_to_string(places.copy()).unwrap(), OTHERS);
}

#[test]
fn given_private_settings_behind_a_link_when_set_up_and_removed_then_they_stay_private_and_the_link_stays()
 {
    let folder = Folder::new();
    let places = places(&folder);
    let real = folder.path("real.json");
    fs::write(&real, OTHERS).unwrap();
    fs::set_permissions(&real, fs::Permissions::from_mode(0o600)).unwrap();
    std::os::unix::fs::symlink(&real, &places.settings).unwrap();
    let mode = |path: &std::path::Path| fs::metadata(path).unwrap().permissions().mode() & 0o777;
    setup(&places).unwrap();
    assert_eq!((mode(&real), mode(&places.copy())), (0o600, 0o600));
    assert!(fs::read_to_string(&real).unwrap().contains("orrery-ping"));
    remove(&places).unwrap();
    assert_eq!(mode(&real), 0o600);
    assert!(places.settings.is_symlink());
}

#[test]
fn given_lines_of_an_earlier_try_when_set_up_then_check_does_not_count_them() {
    let folder = Folder::new();
    let places = with_settings(&folder, OTHERS);
    write_log(&places, &[(1, "a", Event::Started), (2, "a", connected())]);
    setup(&places).unwrap();
    assert!(check(&places).unwrap_err().contains("has not started"));
}

#[test]
fn given_each_state_of_the_run_when_checked_then_it_says_how_far_it_came() {
    let folder = Folder::new();
    let places = with_settings(&folder, OTHERS);
    assert!(check(&places).unwrap_err().contains("setup"));
    setup(&places).unwrap();
    write_log(&places, &[(1, "a", Event::Started)]);
    assert!(check(&places).unwrap_err().contains("did not connect"));
    write_log(&places, &[(1, "a", Event::Started), (2, "a", connected())]);
    assert!(check(&places).unwrap().contains("It works"));
    fs::write(&places.settings, OTHERS).unwrap();
    assert!(check(&places).unwrap_err().contains("no longer in"));
}

#[test]
fn given_an_empty_log_when_removed_then_it_names_the_apps_own_log() {
    let folder = Folder::new();
    let places = with_settings(&folder, OTHERS);
    setup(&places).unwrap();
    assert!(
        remove(&places)
            .unwrap()
            .contains("Library/Logs/Claude/mcp-server-orrery-ping.log")
    );
}

#[test]
fn given_two_copies_and_three_calls_when_summed_up_then_each_call_has_its_copy_and_how_many_ran() {
    let folder = Folder::new();
    let places = with_settings(&folder, OTHERS);
    setup(&places).unwrap();
    let called = |call, seconds, bytes| Event::Called {
        call,
        seconds,
        bytes,
    };
    write_log(
        &places,
        &[
            (1_000, "a", Event::Started),
            (1_100, "b", Event::Started),
            (1_200, "a", connected()),
            (1_300, "a", Event::ToolsListed),
            (5_000, "a", called(1, 0, 0)),
            (
                5_002,
                "a",
                Event::Answered {
                    call: 1,
                    after_ms: 2,
                },
            ),
            (6_000, "b", Event::StdinClosed),
            (7_000, "a", called(2, 90, 0)),
            (8_000, "c", Event::Started),
            (9_000, "c", called(1, 1, 0)),
            (
                10_000,
                "c",
                Event::Answered {
                    call: 1,
                    after_ms: 1_000,
                },
            ),
            (
                67_000,
                "a",
                Event::Cancelled {
                    call: 2,
                    after_ms: 60_000,
                },
            ),
            (70_000, "c", Event::Terminated),
        ],
    );
    let expected = "\
Copies started: 3
Copy 1: from 0.0 s, no line for its end
  0.2 s: connected, claude 1.2, protocol 2025-11-25
  0.3 s: asked for the list of tools
  4.0 s: call with 0 seconds and 0 bytes, 2 copies running: answered after 0.0 s
  6.0 s: call with 90 seconds and 0 bytes, 1 copy running: cancelled after 60.0 s
Copy 2: from 0.1 s to 5.0 s, its stdin was closed
Copy 3: from 7.0 s to 69.0 s, by SIGTERM
  8.0 s: call with 1 seconds and 0 bytes, 2 copies running: answered after 1.0 s
";
    assert_eq!(summary(&read(&places.log).unwrap()), expected);
    assert!(remove(&places).unwrap().contains(expected));
}

#[test]
fn given_a_call_without_an_end_when_summed_up_then_it_says_so() {
    let entry = |at_ms, event| Entry {
        at_ms,
        copy: "a".into(),
        event,
    };
    let entries = [
        entry(0, Event::Started),
        entry(
            1_000,
            Event::Called {
                call: 1,
                seconds: 90,
                bytes: 7,
            },
        ),
    ];
    assert!(
        summary(&entries).contains("90 seconds and 7 bytes, 1 copy running: no answer in the log")
    );
}
