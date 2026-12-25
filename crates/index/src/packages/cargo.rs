//! What a `Cargo.toml` says about Packages.

use toml::de::{DeTable, DeValue};

use super::folders::Listed;
use super::problems::Reason;
use super::text_of;
use crate::deep_stack::on_a_stack_of;

/// The stack a `Cargo.toml` is read on. `toml` lets a table be some 6,600 levels deep, and letting go
/// of one calls itself for each level. The deepest found took at most 6 MB, in a debug build (D-87).
const STACK: usize = 32 << 20;

/// The parts of a `Cargo.toml` that matter here.
#[derive(Debug)]
pub(super) struct CargoManifest {
    pub(super) workspace: Option<CargoWorkspace>,
    /// None too if it is no text.
    pub(super) name: Option<String>,
}

/// Its `[workspace]` table.
#[derive(Debug)]
pub(super) struct CargoWorkspace {
    /// None if the members are no list. One that is not there is an empty one.
    pub(super) members: Option<Listed>,
    /// How many entries `exclude` has.
    pub(super) excluded: usize,
}

pub(super) fn read(bytes: Option<&[u8]>) -> Result<CargoManifest, Reason> {
    let text = text_of(bytes)?;
    // The table is made and let go on that stack. Only what is wanted of it comes back.
    let read = on_a_stack_of(STACK, || {
        let table = DeTable::parse(text).map_err(|_| Reason::NotParsed)?;
        Ok(manifest(table.get_ref()))
    });
    read.unwrap_or(Err(Reason::NotRead))
}

fn manifest(table: &DeTable<'_>) -> CargoManifest {
    let package = table.get("package").and_then(|p| p.get_ref().as_table());
    let name = package.and_then(|package| package.get("name"));
    CargoManifest {
        workspace: table.get("workspace").map(|w| workspace(w.get_ref())),
        name: name.and_then(|n| n.get_ref().as_str()).map(str::to_owned),
    }
}

fn workspace(value: &DeValue<'_>) -> CargoWorkspace {
    let Some(table) = value.as_table() else {
        return CargoWorkspace {
            members: None,
            excluded: 0,
        };
    };
    let excluded = match table.get("exclude").map(|e| e.get_ref()) {
        None => 0,
        Some(DeValue::Array(entries)) => entries.len(),
        Some(_) => 1,
    };
    let members = match table.get("members").map(|m| m.get_ref()) {
        None => Some(Listed::default()),
        Some(DeValue::Array(entries)) => {
            let mut listed = Listed::default();
            for entry in entries {
                match entry.get_ref().as_str() {
                    Some(text) => listed.patterns.push(text.to_owned()),
                    None => listed.not_text += 1,
                }
            }
            Some(listed)
        }
        Some(_) => None,
    };
    CargoWorkspace { members, excluded }
}
