use tetris_core::block::{BlockId, FallingBlock, HoldBlock};

pub struct GameBlocks<
    const BLOCK_QUEUE_LENGTH: usize,
    const BLOCK_CUBE_COUNT: usize,
> {
    pub queue: [BlockId; BLOCK_QUEUE_LENGTH],
    pub falling: FallingBlock<BLOCK_CUBE_COUNT>,
    pub hold: HoldBlock,
}

impl<const BLOCK_QUEUE_LENGTH: usize, const BLOCK_CUBE_COUNT: usize>
    GameBlocks<BLOCK_QUEUE_LENGTH, BLOCK_CUBE_COUNT>
{
    #[must_use]
    pub fn new() -> Self {
        Self {
            queue: [BlockId::default(); BLOCK_QUEUE_LENGTH],
            falling: FallingBlock::default(),
            hold: HoldBlock::new(),
        }
    }
}

impl<const BLOCK_QUEUE_LENGTH: usize, const BLOCK_CUBE_COUNT: usize> Default
    for GameBlocks<BLOCK_QUEUE_LENGTH, BLOCK_CUBE_COUNT>
{
    fn default() -> Self {
        Self::new()
    }
}
