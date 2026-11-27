use core::ops::Index;

use crate::core::block::BlockId;
use crate::matrix_ui::color::Color;

#[derive(Clone, Debug)]
pub struct BlockColors<const N: usize> {
    colors: [Color; N],
}

impl<const N: usize> BlockColors<N> {
    #[must_use]
    pub const fn new(colors: [Color; N]) -> Self {
        Self { colors }
    }
}

const impl<const N: usize> Index<BlockId> for BlockColors<N> {
    type Output = Color;

    fn index(&self, index: BlockId) -> &Self::Output {
        &self.colors[index.0]
    }
}
