use crate::core::BlocksBag;
use crate::core::block::BlockId;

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
        let id = BlockId(self.index as u8);
        self.index += 1;
        id
    }
}
