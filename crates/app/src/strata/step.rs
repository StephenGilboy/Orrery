//! Which Blocks are in the current Step (D-111).

use std::collections::BTreeSet;

use service::map::{Block, BlockId, Scene};
use service::steps::StepNumber;

use super::CurrentStep;

/// The current Step on the map: its number, and its Files with their Functions and the Packages
/// they are in. It goes by the parents that the Scene gives (D-61).
#[derive(Debug, Clone, PartialEq, Eq)]
pub(super) struct InStep {
    pub(super) number: StepNumber,
    blocks: BTreeSet<BlockId>,
}

impl InStep {
    pub(super) fn new(scene: &Scene, step: &CurrentStep) -> Self {
        let files: BTreeSet<_> = step.files.iter().collect();
        let mut blocks = BTreeSet::new();
        for block in &scene.blocks {
            let parent = block.parent.as_ref();
            if files.contains(&block.id) {
                blocks.extend(parent.cloned());
                blocks.insert(block.id.clone());
            } else if parent.is_some_and(|parent| files.contains(parent)) {
                blocks.insert(block.id.clone());
            }
        }
        Self {
            number: step.number,
            blocks,
        }
    }

    /// Whether this Block is in the Step.
    pub(super) fn has(&self, block: &Block) -> bool {
        self.blocks.contains(&block.id)
    }
}
