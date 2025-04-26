use crate::core::game::block::BlockId;
use crate::core::game::blocks_bag::BlocksBag;

pub struct BlocksBagMock {
    index: usize,
}

impl BlocksBagMock {
    #[must_use]
    pub const fn new() -> Self {
        Self { index: 0 }
    }
}

impl Default for BlocksBagMock {
    fn default() -> Self {
        Self::new()
    }
}

impl BlocksBag for BlocksBagMock {
    fn next(&mut self) -> BlockId {
        let id = BlockId(self.index);
        self.index += 1;
        id
    }
}
