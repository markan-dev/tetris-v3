use rand::RngCore;

use crate::core::block::{BlockGenerator, BlockName, FallingBlock, HoldBlock};

pub struct GameBlocks<
    'a,
    const BLOCK_QUEUE_SIZE: usize,
    const BLOCK_SIZE: usize,
> {
    pub generator: BlockGenerator<'a, BLOCK_QUEUE_SIZE>,
    pub falling: FallingBlock<BLOCK_SIZE>,
    pub hold: HoldBlock,
}

impl<'a, const BLOCK_QUEUE_SIZE: usize, const BLOCK_SIZE: usize>
    GameBlocks<'a, BLOCK_QUEUE_SIZE, BLOCK_SIZE>
{
    #[must_use]
    pub fn new(block_names: &'a [BlockName], rng: Box<dyn RngCore>) -> Self {
        Self {
            generator: BlockGenerator::new(block_names, rng),
            falling: FallingBlock::default(),
            hold: HoldBlock::new(),
        }
    }
}
