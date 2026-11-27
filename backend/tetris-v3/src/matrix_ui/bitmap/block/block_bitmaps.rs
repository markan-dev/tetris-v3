use crate::core::block::BlockId;
use crate::core::math::Point;
use crate::matrix_ui::bitmap::Bitmap;

pub const trait BlockBitmaps<const S: usize> {
    #[must_use]
    fn get(&self, id: BlockId, rotation: usize) -> (&Bitmap<S>, Point);
}
