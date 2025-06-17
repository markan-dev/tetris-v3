use crate::core::BlocksBag;
use crate::core::block::BlockId;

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
        let id = BlockId(self.index as u8);
        self.index = (self.index + 1) % self.blocks_count;
        id
    }
}
