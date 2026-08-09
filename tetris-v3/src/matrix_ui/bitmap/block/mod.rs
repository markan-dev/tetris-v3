mod filled;
mod outline;

pub use filled::*;
pub use outline::*;

use crate::block::BlockId;
use crate::math::Point;
use crate::matrix_ui::bitmap::Bitmap;

pub const trait BlockBitmaps<const S: usize> {
    #[must_use]
    fn get(&self, id: BlockId, rotation: usize) -> (&Bitmap<S>, Point);
}
