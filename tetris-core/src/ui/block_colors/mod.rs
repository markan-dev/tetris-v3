use core::ops::Index;

use crate::block::BlockId;
use crate::ui::Rgba;

#[derive(Clone, Debug)]
pub struct BlockColors<const N: usize> {
    colors: [Rgba; N],
}

impl<const N: usize> BlockColors<N> {
    #[must_use]
    pub const fn new(colors: [Rgba; N]) -> Self {
        Self { colors }
    }
}

impl<const N: usize> const Index<BlockId> for BlockColors<N> {
    type Output = Rgba;

    fn index(&self, index: BlockId) -> &Self::Output {
        &self.colors[index.0]
    }
}
