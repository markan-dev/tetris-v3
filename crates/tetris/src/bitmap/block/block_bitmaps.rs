use tetris_core::block::BlockId;
use tetris_core::math::Point;
use crate::bitmap::Bitmap;

pub const trait BlockBitmaps<const S: usize> {
    #[must_use]
    fn get(&self, id: BlockId, rotation: usize) -> (&Bitmap<S>, Point);
}
