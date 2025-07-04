use crate::block::BlockId;
use crate::constants::ROTATION_COUNT;
use crate::features::bitmap::block::FilledBlockBitmaps;
use crate::features::bitmap::{Bitmap, PositionedBitmap};
use crate::range_for;

#[derive(Debug, Clone)]
pub struct BlockOutlineBitmaps<const X: usize, const Y: usize, const N: usize> {
    blocks: [[Bitmap<X, Y>; ROTATION_COUNT]; N],
}

impl<const X: usize, const Y: usize, const N: usize>
    BlockOutlineBitmaps<X, Y, N>
{
    const EMPTY_BLOCKS: [Bitmap<X, Y>; ROTATION_COUNT] =
        [Bitmap::EMPTY; ROTATION_COUNT];

    #[must_use]
    pub const fn new(filled_blocks: &FilledBlockBitmaps<X, Y, N>) -> Self {
        let mut blocks = [Self::EMPTY_BLOCKS; N];
        range_for!(i in 0..N => {
            range_for!(rotation in 0..ROTATION_COUNT => {
                let positioned = filled_blocks.get(BlockId(i), rotation);
                let PositionedBitmap { bitmap, .. } = positioned;
                blocks[i][rotation] = bitmap.outline();
            });

        });
        Self { blocks }
    }

    #[must_use]
    pub const fn get(&self, id: BlockId, rotation: usize) -> &Bitmap<X, Y> {
        &self.blocks[id.0][rotation]
    }
}
