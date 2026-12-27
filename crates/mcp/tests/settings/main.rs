//! What `orrery-mcp check` says of the Claude app's settings (MCP-0004). Every file is made up.
#![cfg(test)]

mod security;
mod world;

use std::os::unix::fs::symlink;

use mcp::settings::{Report, SETTINGS};
use serde_json::{Value, json};
use world::World;

/// The lines to paste, which come last.
fn lines(report: &Report) -> String {
    let said = report.to_string();
    let (before, lines) = said.split_once(":\n\n").unwrap();
    assert!(before.contains("\nPaste this ") || before.contains("\nPut this "));
    lines.trim_end_matches('\n').to_owned()
}

fn entry(command: &str) -> Value {
    json!({"mcpServers": {"orrery": {"command": command}}})
}

#[test]
fn given_the_entry_of_this_program_when_checked_then_it_is_ready() {
    let world = World::new();
    let (program, settings) = (&world.program, world.settings.display());
    let report = world.check(entry(program).to_string());
    assert!(report.is_ready());
    assert_eq!(
        report.to_string(),
        format!(
            "Ready. The Claude app's settings: {settings}\n\
             Other servers in them: 0\n\
             They start this program: {program}\n"
        )
    );

    symlink(program, world.folder.join("link")).unwrap();
    let mut all = entry(&world.path("link"));
    all["mcpServers"]["orrery"]["args"] = json!([]);
    all["mcpServers"]["orrery"]["env"] = json!({});
    all["mcpServers"]["a"] = json!({"command": "a", "args": ["b"]});
    all["mcpServers"]["b"] = json!({});
    all["preferences"] = json!({"mcpServers": {"orrery": 1}, "n": [1, -1, 0.5, true, null]});
    let report = world.check(serde_json::to_string_pretty(&all).unwrap());
    assert!(report.is_ready());
    assert!(
        report
            .to_string()
            .contains("\nOther servers in them: 2\nThey")
    );
}

#[test]
fn given_no_settings_file_when_checked_then_it_says_how_the_app_makes_one() {
    let world = World::new();
    let report = world.look();
    assert!(!report.is_ready());
    assert_eq!(
        report.to_string(),
        format!(
            "Not ready. The Claude app's settings: {}\n\n\
             1. There is no settings file. The Claude app makes one: in the app, open Settings, \
             then Developer, then Edit Config. Quit the app after that.\n\n\
             Put that right first, then run this again.\n",
            world.settings.display()
        )
    );
}

#[test]
fn each_gap_of_the_file_has_its_sentence_and_nothing_to_paste() {
    let world = World::new();
    let not_json = |line: u32, column: u32| {
        format!(
            "The file is not valid JSON, at or just before line {line}, column {column}. Often a \
             comma is missing there, or there is one too many. Nothing else can be checked until \
             that is put right."
        )
    };
    let object = "The file holds no JSON object. It has to start with { and end with }.";
    let mark = "The file starts with a byte order mark, which JSON doesn't allow. Save it as \
                UTF-8 without one.";
    let large = "The file is over 10 MB, which no settings are. Look at what it is before you \
                 change it.";
    for (settings, sentence) in [
        (b"{".to_vec(), not_json(1, 1)),
        ("{\n  \"é\": 1,\n}".into(), not_json(3, 1)),
        // Three characters before it, of two bytes each.
        ("{\"ééé\" 1}".into(), not_json(1, 8)),
        ("{} {}".into(), not_json(1, 4)),
        // Right after a newline there is no character before it.
        ("{\"a\":\n".into(), not_json(2, 1)),
        (b"{\"a\": \"\xff\"}".to_vec(), not_json(1, 8)),
        ("[".repeat(10_000).into(), not_json(1, 128)),
        ("[]".into(), object.to_owned()),
        ("null".into(), object.to_owned()),
        ("\"mcpServers\"".into(), object.to_owned()),
        ("\u{feff}{}".into(), mark.to_owned()),
        (vec![b' '; 10_000_001], large.to_owned()),
    ] {
        assert_eq!(
            world.gaps(settings),
            format!("1. {sentence}\n\nPut that right first, then run this again.\n")
        );
    }
    let blank = vec![b' '; 10_000_000];
    assert!(world.gaps(blank).starts_with("1. The file is empty.\n"));
}

#[test]
fn each_gap_of_the_entry_has_its_sentence_and_the_right_entry() {
    let world = World::new();
    let (this, other) = (&world.program, world.path("other"));
    let (missing, below) = (world.path("missing"), world.path("other/x"));
    let object = "The entry for Orrery is no JSON object.";
    let command = "The entry for Orrery has no \"command\" that is a text.";
    let full = "The \"command\" of Orrery is not a full path, which starts with /.";
    let there = "The \"command\" of Orrery names a program that can't be found.";
    let another = "The \"command\" of Orrery names another program than this one.";
    let args = "The entry for Orrery has \"args\" that are not an empty list. The server takes \
                none.";
    let env = "The entry for Orrery has an \"env\" that is not empty. The server needs none.";
    let more = "The entry for Orrery has a field that it doesn't need, or one more than once.";
    let quoted = json!(this);
    for (wrong, sentence) in [
        ("null".to_owned(), object),
        ("[]".to_owned(), object),
        (json!(this).to_string(), object),
        ("{}".to_owned(), command),
        (json!({"command": 1}).to_string(), command),
        (json!({"command": [this]}).to_string(), command),
        (json!({"command": ""}).to_string(), full),
        (json!({"command": "orrery-mcp"}).to_string(), full),
        (json!({"command": "~/orrery-mcp"}).to_string(), full),
        (json!({"command": missing}).to_string(), there),
        (json!({"command": below}).to_string(), there),
        (json!({"command": format!("{this}\0")}).to_string(), there),
        (json!({"command": other}).to_string(), another),
        (json!({"command": world.folder}).to_string(), another),
        (
            json!({"command": this, "args": ["check"]}).to_string(),
            args,
        ),
        (json!({"command": this, "args": null}).to_string(), args),
        (json!({"command": this, "args": {}}).to_string(), args),
        (json!({"command": this, "args": ""}).to_string(), args),
        (json!({"command": this, "env": {"A": "b"}}).to_string(), env),
        (json!({"command": this, "env": []}).to_string(), env),
        (json!({"command": this, "url": "x"}).to_string(), more),
        (json!({"command": this, "Command": this}).to_string(), more),
        (
            format!("{{\"command\": \"x\", \"command\": {quoted}}}"),
            more,
        ),
        (
            format!("{{\"command\": {quoted}, \"args\": [], \"args\": []}}"),
            more,
        ),
    ] {
        let settings = format!("{{\"mcpServers\": {{\"orrery\": {wrong}, \"a\": {{}}}}}}");
        let said = world.gaps(&settings);
        let expected = format!(
            "1. {sentence}\n\n\
             Put this in place of the whole entry for Orrery, and leave the comma after it if \
             there is one:\n\n    \
             \"orrery\": {{\n      \"command\": {quoted}\n    }}\n\n"
        );
        assert_eq!(said, expected, "{settings}");
    }
}

#[test]
fn given_several_gaps_when_checked_then_all_are_listed_at_once() {
    let world = World::new();
    assert_eq!(
        world.gaps(
            r#"{"orrery": {}, "mcpServers": [],
            "mcpServers": {"orrery": {}, "orrery": {"command": "x", "args": [1], "env": 1, "b": 1}}}"#
        ),
        "1. \"mcpServers\" stands there more than once, and only the last one counts. Move all \
         servers into one.\n\
         2. \"mcpServers\" is no JSON object. After its colon there have to be { and }, with the \
         servers between them.\n\
         3. An \"orrery\" stands beside \"mcpServers\", where the app doesn't look. Take it out.\n\
         4. There is more than one entry for Orrery. Keep one.\n\
         5. The \"command\" of Orrery is not a full path, which starts with /.\n\
         6. The entry for Orrery has \"args\" that are not an empty list. The server takes none.\n\
         7. The entry for Orrery has an \"env\" that is not empty. The server needs none.\n\
         8. The entry for Orrery has a field that it doesn't need, or one more than once.\n\n\
         Put that right first, then run this again.\n"
    );
}

#[test]
fn given_no_one_place_for_the_entry_when_checked_then_nothing_is_printed_to_paste() {
    let world = World::new();
    let none = "There is no entry for Orrery in \"mcpServers\".";
    let twice = "\"mcpServers\" stands there more than once, and only the last one counts. Move \
                 all servers into one.";
    let object = "\"mcpServers\" is no JSON object. After its colon there have to be { and }, \
                  with the servers between them.";
    let stray = "An \"orrery\" stands beside \"mcpServers\", where the app doesn't look. Take it \
                 out.";
    let another = "The name of another server stands there more than once, and only the last one \
                   counts. Rename one of them, or take out the one you don't need.";
    let missing = "There is no \"mcpServers\", and so no entry for Orrery.";
    let quoted = json!(world.program);
    let right = format!("{{\"orrery\": {{\"command\": {quoted}}}}}");
    for (settings, sentences) in [
        (r#"{"mcpServers": null}"#.to_owned(), vec![object]),
        (r#"{"mcpServers": []}"#.to_owned(), vec![object]),
        (
            r#"{"mcpServers": {}, "mcpServers": {}}"#.to_owned(),
            vec![twice, none],
        ),
        // An entry in either is one, since they have to become one anyway.
        (
            format!("{{\"mcpServers\": {right}, \"mcpServers\": {{}}}}"),
            vec![twice],
        ),
        // The app reads the last, and here that one is right.
        (
            format!(
                "{{\"mcpServers\": {{\"orrery\": {{}}, {}}}}}",
                &right[1..right.len() - 1]
            ),
            vec!["There is more than one entry for Orrery. Keep one."],
        ),
        (r#"{"orrery": {}}"#.to_owned(), vec![missing, stray]),
        // The second is written otherwise, and is the same name.
        (
            r#"{"mcpServers": {"abc": {}, "\u0061bc": {}}}"#.to_owned(),
            vec![none, another],
        ),
        (
            format!(
                "{{\"mcpServers\": {{\"a\": 1, \"a\": 1, {}}}}}",
                &right[1..right.len() - 1]
            ),
            vec![another],
        ),
        // Moved into one, these two would be one.
        (
            format!(
                "{{\"mcpServers\": {{\"a\": 1}}, \"mcpServers\": {{\"a\": 1, {}}}}}",
                &right[1..right.len() - 1]
            ),
            vec![twice, another],
        ),
        (
            r#"{"orrery": {}, "mcpServers": {}}"#.to_owned(),
            vec![stray, none],
        ),
        (
            format!("{{\"orrery\": {{}}, \"mcpServers\": {right}}}"),
            vec![stray],
        ),
    ] {
        let mut expected = String::new();
        for (number, sentence) in (1..).zip(&sentences) {
            expected += &format!("{number}. {sentence}\n");
        }
        expected += "\nPut that right first, then run this again.\n";
        assert_eq!(world.gaps(&settings), expected, "{settings}");
    }
}

/// `▮` stands where the text says to paste, and twice around what is to be replaced.
#[test]
fn given_one_place_for_it_when_the_lines_are_pasted_there_then_the_next_check_is_ready() {
    let world = World::new();
    let whole = "Paste this into the file:";
    let first = "Paste this right after the first {, as it is:";
    let after = "Paste this right after the { that follows the outermost \"mcpServers\":, as it \
                 is:";
    let replace = "Put this in place of the whole entry for Orrery, and leave the comma after it \
                   if there is one:";
    for (settings, place, others) in [
        ("▮", whole, 0),
        (" \n\t▮\r\n", whole, 0),
        ("{▮}", first, 0),
        ("{▮\n}\n", first, 0),
        (r#"{▮"preferences": {"a": [1, 2]}}"#, first, 0),
        (
            "{▮\n  \"preferences\": {\n    \"mcpServers\": {}\n  }\n}",
            first,
            0,
        ),
        (r#"{"mcpServers": {▮}}"#, after, 0),
        (r#"{"mcpServers": {▮}, "b": 1}"#, after, 0),
        (r#"{"mcpServers":{▮"a":{"command":"x"}}}"#, after, 1),
        // Another name, for the app too.
        (
            r#"{"mcpServers": {▮"Orrery": {}}, "MCPServers": 1}"#,
            after,
            1,
        ),
        (
            "{\n  \"a\": {\"mcpServers\": {}},\n  \"mcpServers\": {▮\n    \"a\": {\"env\": {\"K\": \
             \"v\"}},\n    \"b\": {}\n  }\n}\n",
            after,
            2,
        ),
        (
            r#"{"mcpServers": {"a": {}, ▮"orrery": {"url": "x"}▮, "b": {}}}"#,
            replace,
            2,
        ),
        (r#"{"mcpServers": {"a": {}, ▮"orrery": 1▮}}"#, replace, 1),
        (r#"{"mcpServers": {▮"orrery": {}▮}, "c": 2}"#, replace, 0),
    ] {
        let pieces: Vec<_> = settings.split('▮').collect();
        let before = settings.replace('▮', "");
        let report = world.check(&before);
        let said = report.to_string();
        assert!(!report.is_ready());
        assert!(said.contains(&format!("\n\n{place}\n\n")), "{said}");
        let count = format!("\nOther servers in them: {others}\n\n1. ");
        assert!(said.contains(&count), "{said}");
        let after = [pieces[0], &lines(&report), pieces[pieces.len() - 1]].concat();
        let report = world.check(&after);
        assert!(report.is_ready(), "{after}\n{report}");
        let others = format!("\nOther servers in them: {others}\n");
        assert!(report.to_string().contains(&others), "{report}");

        // All that was there is there still.
        let mut after: Value = serde_json::from_str(&after).unwrap();
        let mut before: Value = serde_json::from_str(&before).unwrap_or_else(|_| json!({}));
        assert_eq!(
            after["mcpServers"]["orrery"],
            json!({"command": world.program})
        );
        for settings in [&mut after, &mut before] {
            let servers = settings["mcpServers"].as_object_mut();
            let empty = servers.is_none_or(|servers| {
                servers.remove("orrery");
                servers.is_empty()
            });
            if empty {
                settings.as_object_mut().unwrap().remove("mcpServers");
            }
        }
        assert_eq!(after, before);
    }
}

#[test]
fn the_lines_to_paste_are_as_people_write_them() {
    let world = World::new();
    let program = json!(world.program);
    let whole = format!(
        "{{\n  \"mcpServers\": {{\n    \"orrery\": {{\n      \"command\": {program}\n    }}\n  \
         }}\n}}"
    );
    assert_eq!(lines(&world.check("")), whole);
    let section = format!(
        "  \"mcpServers\": {{\n    \"orrery\": {{\n      \"command\": {program}\n    }}\n  }}"
    );
    assert_eq!(lines(&world.check("{}")), section);
    assert_eq!(lines(&world.check("{\"a\": 1}")), format!("{section},"));
    let entry = format!("    \"orrery\": {{\n      \"command\": {program}\n    }}");
    assert_eq!(lines(&world.check("{\"mcpServers\": {}}")), entry);
    let others = "{\"mcpServers\": {\"a\": {}}}";
    assert_eq!(lines(&world.check(others)), format!("{entry},"));
}

/// The page for Stephen, and what it must share with the program and with D-126.
#[test]
fn the_page_says_what_the_program_and_the_decision_say() {
    let page = include_str!("../../../../development/connect-claude.md");
    let decision =
        include_str!("../../../../development/decisions/D-0126-an-explanation-to-remember.md");
    let message = |text: &str| -> Vec<String> {
        let quotes = text.lines().filter_map(|line| line.strip_prefix("> "));
        quotes.map(str::to_owned).collect()
    };
    // The first of the two quotes there is what you say. It is one line, and the next line is ours.
    let said = message(decision);
    let mut from = decision.lines().skip_while(|line| !line.starts_with("> "));
    assert_eq!(from.nth(1), Some(""));
    assert!(said[0].starts_with("Explain the pull request that is open in Orrery, "));
    assert_eq!(message(page).last(), Some(&said[0]));
    let open = r#"if pgrep -a -x Claude > /dev/null; then echo "The Claude app is still open"; "#;
    let copy = r#"elif [ -e "$copy" ]; then echo "There is a copy already: see step 1"; "#;
    let copy = format!("{open}{copy}else cp -p \"$settings\" \"$copy\" && echo \"Copied\"; fi");
    let back = format!("{open}elif [ -L \"$settings\" ]; then ");
    for shared in [SETTINGS, "**Ready**", "orrery-mcp check", &copy, &back] {
        assert!(page.contains(shared), "{shared}");
    }
}
