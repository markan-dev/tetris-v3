use core::ops::Index;

use crate::block::BlockId;
use crate::ui::ColorId;

#[derive(Clone, Debug)]
pub struct BlockColors<const N: usize> {
    colors: [ColorId; N],
}

impl<const N: usize> BlockColors<N> {
    #[must_use]
    pub const fn new(colors: [ColorId; N]) -> Self {
        Self { colors }
    }
}

impl<const N: usize> const Index<BlockId> for BlockColors<N> {
    type Output = ColorId;

    fn index(&self, index: BlockId) -> &Self::Output {
        &self.colors[index.0]
    }
}
