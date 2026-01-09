use crate::game::block::{BlockBag, BlockId};

#[derive(Debug, Clone)]
pub struct BlockBagMock {
    index: usize,
    blocks_count: usize,
}

impl BlockBagMock {
    #[must_use]
    pub const fn new(blocks_count: usize) -> Self {
        Self {
            index: 0,
            blocks_count,
        }
    }
}

impl BlockBag for BlockBagMock {
    fn next(&mut self) -> BlockId {
        let id = BlockId(self.index);
        if self.blocks_count > 0 {
            self.index = (self.index + 1) % self.blocks_count;
        }
        id
    }
}
