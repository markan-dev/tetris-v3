use std::slice::Iter;

use crate::core::game::{block::BlockName, blocks_bag::BlocksBag};

pub struct BagMock<'a> {
    block_names: Iter<'a, BlockName>,
}

impl<'a> BagMock<'a> {
    #[must_use]
    pub fn new(block_names: &'a [BlockName]) -> Self {
        Self {
            block_names: block_names.iter(),
        }
    }
}

impl BlocksBag for BagMock<'_> {
    fn next(&mut self) -> BlockName {
        self.block_names.next().copied().unwrap_or_default()
    }
}
