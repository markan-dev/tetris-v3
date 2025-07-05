use crate::block::BlockId;
use crate::constants::ROTATION_C;
use crate::features::bitmap::block::FilledBlockBitmaps;
use crate::features::bitmap::{Bitmap, PositionedBitmap};
use crate::range_for;

#[derive(Debug, Clone)]
pub struct BlockOutlineBitmaps<const BMP_S: usize, const BMP_C: usize> {
    blocks: [[Bitmap<BMP_S>; ROTATION_C]; BMP_C],
}

impl<const BMP_S: usize, const BMP_C: usize> BlockOutlineBitmaps<BMP_S, BMP_C> {
    const EMPTY_BLOCKS: [Bitmap<BMP_S>; ROTATION_C] =
        [Bitmap::EMPTY; ROTATION_C];

    #[must_use]
    pub const fn new(filled_blocks: &FilledBlockBitmaps<BMP_S, BMP_C>) -> Self {
        let mut blocks = [Self::EMPTY_BLOCKS; BMP_C];
        range_for!(i in 0..BMP_C => {
            range_for!(rotation in 0..ROTATION_C => {
                let positioned = filled_blocks.get(BlockId(i), rotation);
                let PositionedBitmap { bitmap, .. } = positioned;
                blocks[i][rotation] = bitmap.outline();
            });

        });
        Self { blocks }
    }

    #[must_use]
    pub const fn get(&self, id: BlockId, rotation: usize) -> &Bitmap<BMP_S> {
        &self.blocks[id.0][rotation]
    }
}
