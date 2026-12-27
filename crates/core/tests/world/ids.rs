use super::*;
use core_rules::map::MapError;
use core_rules::model::ModelError;
use proptest::prelude::*;

fn alone(folder: &str) -> BlockId {
    BlockId::group(&GroupId::Alone(path(folder)))
}

#[test]
fn the_system_and_each_group_have_an_id_that_reads_back_from_its_text() {
    for (id, text) in [
        (BlockId::system(), "system:"),
        (named("fugue"), "group:named:fugue"),
        (named("a:b/c d"), "group:named:a:b/c d"),
        (alone("crates/x"), "group:alone:crates/x"),
        (alone("named:x"), "group:alone:named:x"),
        (BlockId::group(&GroupId::Shared), "group:shared"),
        (BlockId::group(&GroupId::Root), "group:root"),
    ] {
        assert_eq!(id.to_string(), text);
        assert_eq!(BlockId::parse(text), Ok(id));
    }
}

#[test]
fn text_that_is_no_id_of_a_group_or_the_system_is_refused() {
    for text in [
        "system",
        "system:x",
        "System:",
        "group",
        "group:",
        "group:fugue",
        "group:named",
        "group:named:",
        "group:alone",
        "group:alone:",
        "group:alone:../x",
        "group:alone:a//b",
        "group:shared:",
        "group:shared:x",
        "group:root:",
        "group:Shared",
        "group:package:x",
    ] {
        let error = MapError::NotABlockId(text.to_owned());
        assert_eq!(BlockId::parse(text), Err(error), "{text:?}");
    }
}

#[test]
fn nothing_else_has_the_id_of_a_group_whatever_it_is_called() {
    let mut ids = vec![
        BlockId::system(),
        BlockId::group(&GroupId::Shared),
        BlockId::group(&GroupId::Root),
        package_id(""),
    ];
    for name in ["shared", "root", "system", "named", "group"] {
        ids.extend([
            named(name),
            alone(name),
            package_id(name),
            BlockId::file(&path(name)),
        ]);
    }
    let texts: Vec<String> = ids.iter().map(BlockId::to_string).collect();
    for (at, (id, text)) in ids.iter().zip(&texts).enumerate() {
        assert!(!ids[..at].contains(id), "{text}");
        assert!(!texts[..at].contains(text), "{text}");
    }
}

#[test]
fn a_short_name_is_any_text_but_none() {
    assert_eq!(ShortName::new("fugue-core").unwrap().as_str(), "fugue-core");
    assert_eq!(ShortName::new(""), Err(ModelError::EmptyName));
}

proptest! {
    #![proptest_config(ProptestConfig { failure_persistence: None, ..Default::default() })]

    #[test]
    fn any_name_and_folder_come_back_from_the_id_of_their_group(name in "[ab/:.\n -]{1,8}") {
        let mut ids = vec![named(&name)];
        if let Ok(folder) = RepoPath::new(&name) {
            ids.push(BlockId::group(&GroupId::Alone(folder)));
        }
        for id in ids {
            prop_assert_eq!(BlockId::parse(&id.to_string()), Ok(id));
        }
    }
}
