use std::array::IntoIter;

use crate::core::game::block::BlockId;
use crate::core::game::blocks_bag::BlocksBag;

pub struct BlocksBagMock<const N: usize> {
    block_ids: IntoIter<BlockId, N>,
}

impl<const N: usize> BlocksBagMock<N> {
    #[must_use]
    pub fn new(block_ids: [BlockId; N]) -> Self {
        Self {
            block_ids: block_ids.into_iter(),
        }
    }
}

impl<const N: usize> BlocksBag for BlocksBagMock<N> {
    fn next(&mut self) -> BlockId {
        self.block_ids.next().unwrap_or_default()
    }
}
