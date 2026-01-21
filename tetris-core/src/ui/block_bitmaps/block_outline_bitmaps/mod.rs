use crate::block::BlockId;
use crate::const_for;
use crate::constants::ROTATION_C;
use crate::math::Point;
use crate::ui::bitmap::Bitmap;
use crate::ui::block_bitmaps::FilledBlockBitmaps;

#[derive(Debug, Clone)]
pub struct BlockOutlineBitmaps<const S: usize, const C: usize> {
    blocks: [[(Bitmap<S>, Point); ROTATION_C]; C],
}

impl<const S: usize, const C: usize> BlockOutlineBitmaps<S, C> {
    const EMPTY_BLOCK: (Bitmap<S>, Point) = (Bitmap::EMPTY, Point::ZERO);
    const EMPTY_BLOCKS: [(Bitmap<S>, Point); ROTATION_C] =
        [Self::EMPTY_BLOCK; _];

    #[must_use]
    pub const fn new(filled_blocks: &FilledBlockBitmaps<S, C>) -> Self {
        let mut blocks = [Self::EMPTY_BLOCKS; _];
        const_for!(i in 0..C => {
            const_for!(rotation in 0..ROTATION_C => {
                let id = BlockId(i);
                let (block_bmp, offset) = filled_blocks.get(id, rotation);
                blocks[i][rotation] = (block_bmp.outline(), offset);
            });

        });
        Self { blocks }
    }

    #[must_use]
    pub const fn get(
        &self,
        id: BlockId,
        rotation: usize,
    ) -> (&Bitmap<S>, Point) {
        let (bitmap, offset) = &self.blocks[id.0][rotation];
        (bitmap, *offset)
    }
}
