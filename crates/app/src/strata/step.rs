//! Which Blocks are in the current Step (D-111).

use std::collections::BTreeSet;

use service::map::{Block, BlockId, BlockState, Kind, Scene};
use service::steps::StepNumber;

use super::CurrentStep;

/// The current Step on the map: its number, and its Files with their Functions and the Packages
/// they are in. It goes by the parents that the Scene gives (D-61).
#[derive(Debug, Clone, PartialEq, Eq)]
pub(super) struct InStep {
    pub(super) number: StepNumber,
    blocks: BTreeSet<BlockId>,
    /// Those that you read changed code of. A Package can be in the Step for its tests alone.
    read: BTreeSet<BlockId>,
}

impl InStep {
    pub(super) fn new(scene: &Scene, step: &CurrentStep) -> Self {
        let files: BTreeSet<_> = step.files.iter().collect();
        let (mut blocks, mut read) = (BTreeSet::new(), BTreeSet::new());
        for block in &scene.blocks {
            let parent = block.parent.as_ref();
            if files.contains(&block.id) {
                blocks.extend(parent.cloned());
                if matches!(
                    block.state,
                    BlockState::File {
                        kind: Kind::Code,
                        ..
                    }
                ) {
                    read.extend(parent.cloned());
                }
            } else if !parent.is_some_and(|parent| files.contains(parent)) {
                continue;
            }
            blocks.insert(block.id.clone());
            read.insert(block.id.clone());
        }
        Self {
            number: step.number,
            blocks,
            read,
        }
    }

    /// Whether this Block is in the Step.
    pub(super) fn has(&self, block: &Block) -> bool {
        self.blocks.contains(&block.id)
    }

    /// Whether you read this File or Function in the Step, or changed code of this Package.
    pub(super) fn is_read(&self, block: &Block) -> bool {
        self.read.contains(&block.id)
    }
}

#[cfg(test)]
mod tests;
