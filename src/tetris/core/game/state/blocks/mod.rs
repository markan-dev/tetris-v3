use crate::core::block::{
    BlockId,
    FallingBlock,
    HoldBlock,
};

pub struct GameBlocks<const BLOCK_QUEUE_SIZE: usize, const BLOCK_SIZE: usize> {
    pub queue: [BlockId; BLOCK_QUEUE_SIZE],
    pub falling: FallingBlock<BLOCK_SIZE>,
    pub hold: HoldBlock,
}

impl<const BLOCK_QUEUE_SIZE: usize, const BLOCK_SIZE: usize>
    GameBlocks<BLOCK_QUEUE_SIZE, BLOCK_SIZE>
{
    #[must_use]
    pub fn new() -> Self {
        Self {
            queue: [BlockId::default(); BLOCK_QUEUE_SIZE],
            falling: FallingBlock::default(),
            hold: HoldBlock::new(),
        }
    }
}

impl<const BLOCK_QUEUE_SIZE: usize, const BLOCK_SIZE: usize> Default
    for GameBlocks<BLOCK_QUEUE_SIZE, BLOCK_SIZE>
{
    fn default() -> Self {
        Self::new()
    }
}
