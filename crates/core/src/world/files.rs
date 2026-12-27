use std::collections::BTreeMap;

use super::floor::{Rectangle, areas, file_places, function_places};
use super::functions::{PairedFunction, drawn_functions};
use super::pairs::{LeftOutAs, PairedFile};
use super::{Area, Changed, File, Function, LeftOut, Place, Thing};
use crate::map::BlockId;
use crate::model::{
    FunctionChange, FunctionEdit, Kind, LineCount, Package, PackageGroup, PackageRoot,
};

/// The Files of each Package: those that are drawn, by path, and how many are not.
pub(super) struct Contents<'a>(BTreeMap<&'a PackageRoot, (Vec<PairedFile<'a>>, LeftOut)>);

/// What is on the floor of a group.
#[derive(Default)]
pub(super) struct Inside {
    pub(super) left_out: LeftOut,
    pub(super) areas: Vec<Area>,
    pub(super) files: Vec<File>,
}

impl<'a> Contents<'a> {
    pub(super) fn of(files: Vec<PairedFile<'a>>) -> Self {
        let mut by_package: BTreeMap<_, (Vec<_>, LeftOut)> = BTreeMap::new();
        for file in files {
            let (drawn, left_out) = by_package.entry(file.package).or_default();
            match file.left_out() {
                None => drawn.push(file),
                Some(LeftOutAs::Tests) => left_out.tests += 1,
                Some(LeftOutAs::WithoutFunctions) => left_out.without_functions += 1,
            }
        }
        Self(by_package)
    }

    /// The Files of a group in their places. They are taken out of here.
    pub(super) fn take(&mut self, group: &PackageGroup) -> Inside {
        let mut inside = Inside::default();
        let mut drawn = Vec::new();
        for package in group.packages() {
            let (files, left_out) = self.0.remove(package.root()).unwrap_or_default();
            inside.left_out.tests += left_out.tests;
            inside.left_out.without_functions += left_out.without_functions;
            drawn.push((package, files));
        }

        let counts: Vec<usize> = drawn.iter().map(|(_, files)| files.len()).collect();
        for ((package, files), room) in drawn.into_iter().zip(areas(&counts)) {
            let its_area = room.area.map(|rectangle| area(package, rectangle));
            inside.areas.extend(its_area);
            let places = file_places(files.len(), room.files);
            let files = files.iter().zip(places);
            inside
                .files
                .extend(files.map(|(one, place)| file(one, place)));
        }
        inside
    }
}

fn area(package: &Package, rectangle: Rectangle) -> Area {
    Area {
        package: package.root().clone(),
        name: package.name().to_owned(),
        rectangle,
    }
}

fn file(file: &PairedFile<'_>, place: Place) -> File {
    let (functions, tests_left_out) = drawn_functions(file);
    let lines: Vec<u64> = functions.iter().map(lines_of).collect();
    let functions = functions.iter().zip(function_places(&lines));
    File {
        thing: Thing {
            id: BlockId::file(file.path),
            place,
            presence: file.presence,
            changed: changed_in(file),
            steps: file.step.iter().map(|(number, _)| *number).collect(),
        },
        path: file.path.clone(),
        kind: file.kind,
        tests_left_out,
        functions: functions
            .map(|(one, place)| function(file, one, place))
            .collect(),
    }
}

fn lines_of(one: &PairedFunction<'_>) -> u64 {
    let lines = one.function.lines;
    u64::from(lines.last().get() - lines.first().get()) + 1
}

fn function(file: &PairedFile<'_>, one: &PairedFunction<'_>, place: Place) -> Function {
    let name = &one.function.id.name;
    let changed = one
        .change
        .map_or(Changed::Nothing, |change| changed_by(file, change));
    let step = file.step.filter(|_| one.change.is_some());
    Function {
        thing: Thing {
            id: BlockId::function(file.path, name),
            place,
            presence: one.presence,
            changed,
            steps: step.iter().map(|(number, _)| *number).collect(),
        },
        name: name.clone(),
        is_test: one.is_test,
    }
}

/// What changed in a File. A changed line that is in no Function is code, whatever it says: the
/// Snapshot doesn't know a comment from an import.
fn changed_in(file: &PairedFile<'_>) -> Changed {
    let Some((_, changed)) = file.step else {
        return Changed::Nothing;
    };
    let functions = changed.functions();
    let outside = [functions.added_outside(), functions.removed_outside()];
    let is_outside =
        file.kind == Kind::Code && outside.iter().any(|lines| *lines != LineCount::ZERO);
    let of_functions = functions
        .changes()
        .iter()
        .map(|change| changed_by(file, change));
    let least = if is_outside {
        Changed::Code
    } else {
        Changed::NotCode
    };
    of_functions.fold(least, Changed::max)
}

/// What a change of a Function in this File is.
fn changed_by(file: &PairedFile<'_>, change: &FunctionChange) -> Changed {
    let is_code =
        file.kind == Kind::Code && !change.is_test() && change.edit() != FunctionEdit::DocOnly;
    if is_code {
        Changed::Code
    } else {
        Changed::NotCode
    }
}
