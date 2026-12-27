//! The whole System, and the way in it to a Function.

use std::sync::Arc;

use core_rules::map::BlockId;
use core_rules::model::PullRequestId;
use core_rules::world::{File, Function, Group, World};

use super::ReadError;
use crate::api::Service;

/// The whole System of a Pull request.
#[derive(Debug, Clone, PartialEq)]
pub struct WorldAnswer {
    /// Of which Pull request.
    pub pull_request: PullRequestId,
    /// Everything in its place. Each answer about the same opening shares the same one (D-145).
    pub world: Arc<World>,
}

/// A Function in the World, and what it stands in.
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct FoundFunction<'a> {
    /// On the System's floor.
    pub group: &'a Group,
    /// On the floor of the group.
    pub file: &'a File,
    /// On the floor of the File.
    pub function: &'a Function,
}

impl WorldAnswer {
    /// The Function with this id, which is the same as that of its Block in the Scene, if it has
    /// one there. None for any other id, and for a Function that isn't drawn.
    pub fn function(&self, id: &BlockId) -> Option<FoundFunction<'_>> {
        let files = self.world.groups.iter().flat_map(|group| {
            let files = group.files.iter();
            files.map(move |file| (group, file))
        });
        let mut functions = files.flat_map(|(group, file)| {
            let functions = file.functions.iter();
            functions.map(move |function| FoundFunction {
                group,
                file,
                function,
            })
        });
        functions.find(|found| found.function.thing.id == *id)
    }
}

impl Service {
    /// The whole System of the open Pull request. It was made when that was opened, so this works
    /// nothing out.
    pub fn world(&self) -> Result<WorldAnswer, ReadError> {
        let state = self.pull_request().ok_or(ReadError::NotOpen)?;
        Ok(WorldAnswer {
            pull_request: state.id().clone(),
            world: state.opened.world.clone(),
        })
    }
}
