use tetris_core::block::{BlockId, BlocksBag};

#[derive(Debug, Clone)]
pub struct BlocksBagMock {
    index: usize,
    blocks_count: usize,
}

impl BlocksBagMock {
    #[must_use]
    pub const fn new(blocks_count: usize) -> Self {
        Self {
            index: 0,
            blocks_count,
        }
    }
}

impl BlocksBag for BlocksBagMock {
    fn next(&mut self) -> BlockId {
        let id = BlockId(self.index);
        self.index = (self.index + 1) % self.blocks_count;
        id
    }
}
