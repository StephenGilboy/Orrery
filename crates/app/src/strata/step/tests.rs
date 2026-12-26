//! Which Blocks are in a Step, and which of them you read, without a window.

use service::map::PackageState;

use super::super::scenes;
use super::*;

/// The Step with these Files of #565 on this Scene: the full names of its Blocks, and those of
/// the ones that you read.
fn step(scene: &Scene, paths: &[&str]) -> [Vec<String>; 2] {
    let step = CurrentStep {
        number: StepNumber::new(1).unwrap(),
        files: paths.iter().map(|path| scenes::file_id(path)).collect(),
    };
    let step = InStep::new(scene, &step);
    let names = |is_it: &dyn Fn(&Block) -> bool| {
        let blocks = scene.blocks.iter().filter(|block| is_it(block));
        blocks.map(|block| block.label.full().to_owned()).collect()
    };
    [
        names(&|block| step.has(block)),
        names(&|block| step.is_read(block)),
    ]
}

const CALLS: &str = "crates/counterpoint/src/calls.rs";
const CALLS_BEHAVIOUR: &str = "crates/counterpoint/tests/calls_behaviour.rs";

#[test]
fn of_a_package_with_changed_code_you_read_code_only_in_the_step_with_the_code() {
    let mut scene = scenes::pull_request_565();
    let mut packages = scene.blocks.iter();
    let package = packages.find(|block| block.label.full() == "counterpoint");
    let BlockState::Package(PackageState::Changed(kinds)) = package.unwrap().state else {
        panic!("it has changed");
    };
    assert_eq!(kinds.first(), Kind::Code);
    let with_code = [
        "counterpoint",
        CALLS,
        "claims_for_call",
        "claims_for_routed",
    ];
    assert_eq!(step(&scene, &[CALLS]), [with_code, with_code]);
    for other in [Kind::PaperTrail, Kind::Tests] {
        for block in &mut scene.blocks {
            if let BlockState::File { kind, .. } = &mut block.state
                && block.label.full() == CALLS_BEHAVIOUR
            {
                *kind = other;
            }
        }
        let [is_in, is_read] = step(&scene, &[CALLS_BEHAVIOUR]);
        assert_eq!(is_in[..2], ["counterpoint", CALLS_BEHAVIOUR]);
        assert_eq!(is_read, is_in[1..], "{other:?}");
    }
    // With both in one Step it is as with the code.
    let [is_in, is_read] = step(&scene, &[CALLS_BEHAVIOUR, CALLS]);
    assert!(is_in.contains(&"claims_for_call".to_owned()));
    assert_eq!(is_read, is_in);
}

#[test]
fn a_removed_file_of_code_is_read_and_so_is_its_package() {
    let mut scene = scenes::pull_request_565();
    for block in &mut scene.blocks {
        if let BlockState::File { is_removed, .. } = &mut block.state {
            *is_removed = true;
        }
    }
    let [is_in, is_read] = step(&scene, &[CALLS]);
    assert_eq!(is_in[..2], ["counterpoint", CALLS]);
    assert_eq!(is_read, is_in);
}

#[test]
fn a_step_without_files_or_with_one_that_is_not_on_the_map_has_nothing() {
    let scene = scenes::pull_request_565();
    for files in [&[][..], &["elsewhere.rs"]] {
        assert_eq!(step(&scene, files), [[""; 0], [""; 0]]);
    }
}
