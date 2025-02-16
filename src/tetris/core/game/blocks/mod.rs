use crate::core::block::{BlocksBag, BlockGenerator, FallingBlock, HoldBlock};

pub struct GameBlocks<const BLOCK_QUEUE_SIZE: usize, const BLOCK_SIZE: usize> {
    pub generator: BlockGenerator<BLOCK_QUEUE_SIZE>,
    pub falling: FallingBlock<BLOCK_SIZE>,
    pub hold: HoldBlock,
}

impl<const BLOCK_QUEUE_SIZE: usize, const BLOCK_SIZE: usize>
    GameBlocks<BLOCK_QUEUE_SIZE, BLOCK_SIZE>
{
    #[must_use]
    pub fn new(bag: Box<dyn BlocksBag>) -> Self {
        Self {
            generator: BlockGenerator::new(bag),
            falling: FallingBlock::default(),
            hold: HoldBlock::new(),
        }
    }
}
