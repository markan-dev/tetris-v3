use tetris_core::Vec2I;
use tetris_core::block::{BlockId, BlockPoints};
use tetris_core::const_for::const_for;
use tetris_core::constants::MAX_BLOCK_ROTATION;

use crate::bitmap::BlockBitmap;

pub struct UiBlocks<const N: usize> {
    blocks: [[BlockBitmap; MAX_BLOCK_ROTATION]; N],
}

impl<const N: usize> UiBlocks<N> {
    #[must_use]
    pub const fn new<const S: usize>(points: &BlockPoints<S, N>) -> Self {
        let mut blocks = [[BlockBitmap::new(); MAX_BLOCK_ROTATION]; N];
        const_for!(i in 0..N => {
            const_for!(rotation in 0..MAX_BLOCK_ROTATION => {
                let points = points.points(BlockId(i), rotation);
                blocks[i][rotation] = Self::create_block(points);
            });
        });
        Self { blocks }
    }

    const fn create_block(points: &[Vec2I]) -> BlockBitmap {
        BlockBitmap::new()
    }

    #[must_use]
    pub const fn block(&self, id: BlockId, rotation: usize) -> &BlockBitmap {
        &self.blocks[id.0][rotation]
    }
}
