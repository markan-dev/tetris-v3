use tetris_core::block::{BlockId, FallingBlock};
use tetris_core::features::block::HoldBlock;

#[derive(Debug, Clone)]
pub struct GameBlocks<const BLOCK_QUEUE_L: usize> {
    pub queue: [BlockId; BLOCK_QUEUE_L],
    pub falling: FallingBlock,
    pub hold: HoldBlock,
}

impl<const BLOCK_QUEUE_L: usize> GameBlocks<BLOCK_QUEUE_L> {
    #[must_use]
    pub fn new() -> Self {
        Self {
            queue: [BlockId::default(); BLOCK_QUEUE_L],
            falling: FallingBlock::default(),
            hold: HoldBlock::new(),
        }
    }
}

impl<const BLOCK_QUEUE_L: usize> Default for GameBlocks<BLOCK_QUEUE_L> {
    fn default() -> Self {
        Self::new()
    }
}
