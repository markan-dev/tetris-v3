use rand::RngCore;

use crate::tetris::{BlockGenerator, BlockName, FallingBlock, HoldBlock};

pub struct GameBlocks<const BLOCK_QUEUE_SIZE: usize, const BLOCK_SIZE: usize> {
    pub generator: BlockGenerator<BLOCK_QUEUE_SIZE>,
    pub falling: FallingBlock<BLOCK_SIZE>,
    pub hold: HoldBlock,
}

impl<const BLOCK_QUEUE_SIZE: usize, const BLOCK_SIZE: usize>
    GameBlocks<BLOCK_QUEUE_SIZE, BLOCK_SIZE>
{
    pub fn new(
        block_names: &'static [BlockName],
        rng: Box<dyn RngCore>,
    ) -> Self {
        Self {
            generator: BlockGenerator::new(block_names, rng),
            falling: FallingBlock::default(),
            hold: HoldBlock::new(),
        }
    }
}
