use std::array::IntoIter;

use crate::core::game::block::BlockName;
use crate::core::game::blocks_bag::BlocksBag;

pub struct BlocksBagMock<const N: usize> {
    block_names: IntoIter<BlockName, N>,
}

impl<const N: usize> BlocksBagMock<N> {
    #[must_use]
    pub fn new(block_names: [BlockName; N]) -> Self {
        Self {
            block_names: block_names.into_iter(),
        }
    }
}

impl<const N: usize> BlocksBag for BlocksBagMock<N> {
    fn next(&mut self) -> BlockName {
        self.block_names.next().unwrap_or_default()
    }
}
