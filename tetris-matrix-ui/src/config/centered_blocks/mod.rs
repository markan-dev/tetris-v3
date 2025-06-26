use tetris_core::Vec2I;
use tetris_core::block::{BlockId, BlockShape};
use tetris_core::const_for::const_for;

use crate::bitmap::CenteredBlockBitmap;

pub struct UiCenteredBlocks<const N: usize> {
    blocks: [CenteredBlockBitmap; N],
}

impl<const N: usize> UiCenteredBlocks<N> {
    #[must_use]
    pub const fn new<const S: usize>(shapes: &[BlockShape<S>; N]) -> Self {
        let mut blocks = [CenteredBlockBitmap::new(); N];
        const_for!(i in 0..N => {
            blocks[i] = Self::create_block(&shapes[i].points);
        });
        Self { blocks }
    }

    const fn create_block(points: &[Vec2I]) -> CenteredBlockBitmap {
        CenteredBlockBitmap::new()
    }

    #[must_use]
    pub const fn block(&self, id: BlockId) -> &CenteredBlockBitmap {
        &self.blocks[id.0]
    }
}
