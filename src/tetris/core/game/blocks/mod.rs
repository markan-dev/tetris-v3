use super::{BlockName, FallingBlock};

#[derive(Debug, PartialEq, Eq)]
pub struct GameBlocks<const S: usize, const N: usize> {
    pub falling_block: FallingBlock<S>,
    pub next_block_names: [BlockName; N],
    pub hold_block_name: Option<BlockName>,
}

impl<const S: usize, const N: usize> Default for GameBlocks<S, N> {
    fn default() -> Self {
        Self {
            falling_block: FallingBlock::default(),
            next_block_names: [BlockName::default(); N],
            hold_block_name: None,
        }
    }
}
