use crate::app::game::block::BlockId;
use crate::constants::ROTATION_C;
use crate::features::bitmap::block::FilledBlockBitmaps;
use crate::features::bitmap::{Bitmap, PositionedBitmap};
use crate::range_for;

#[derive(Debug, Clone)]
pub struct BlockOutlineBitmaps<const S: usize, const C: usize> {
    blocks: [[Bitmap<S>; ROTATION_C]; C],
}

impl<const S: usize, const C: usize> BlockOutlineBitmaps<S, C> {
    const EMPTY_BLOCKS: [Bitmap<S>; ROTATION_C] = [Bitmap::EMPTY; _];

    #[must_use]
    pub const fn new(filled_blocks: &FilledBlockBitmaps<S, C>) -> Self {
        let mut blocks = [Self::EMPTY_BLOCKS; _];
        range_for!(i in 0..C => {
            range_for!(rotation in 0..ROTATION_C => {
                let positioned = filled_blocks.get(BlockId(i), rotation);
                let PositionedBitmap { bitmap, .. } = positioned;
                blocks[i][rotation] = bitmap.outline();
            });

        });
        Self { blocks }
    }

    #[must_use]
    pub const fn get(&self, id: BlockId, rotation: usize) -> &Bitmap<S> {
        &self.blocks[id.0][rotation]
    }
}
