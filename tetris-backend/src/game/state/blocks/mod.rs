use tetris_core::block::{BlockId, FallingBlock};
use tetris_core::features::block::HoldBlock;

#[derive(Debug, Clone)]
pub struct GameBlocks<const BLOCK_QUEUE_LENGTH: usize> {
    pub queue: [BlockId; BLOCK_QUEUE_LENGTH],
    pub falling: FallingBlock,
    pub hold: HoldBlock,
}

impl<const BLOCK_QUEUE_LENGTH: usize> GameBlocks<BLOCK_QUEUE_LENGTH> {
    #[must_use]
    pub fn new() -> Self {
        Self {
            queue: [BlockId::default(); BLOCK_QUEUE_LENGTH],
            falling: FallingBlock::default(),
            hold: HoldBlock::new(),
        }
    }
}

impl<const BLOCK_QUEUE_LENGTH: usize> Default
    for GameBlocks<BLOCK_QUEUE_LENGTH>
{
    fn default() -> Self {
        Self::new()
    }
}
