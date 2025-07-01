use tetris_core::Vec2I;
use tetris_core::ui::bitmap::Bitmap;

use crate::bitmap_types::BlockBitmap;

#[derive(Debug, Default)]
pub struct UiBlock {
    pub filled: BlockBitmap,
    pub outline: BlockBitmap,
    pub offset: Vec2I,
}

impl UiBlock {
    pub const EMPTY: Self =
        Self::new(Bitmap::EMPTY, Bitmap::EMPTY, Vec2I::ZERO);

    #[must_use]
    pub const fn new(
        filled: BlockBitmap,
        outline: BlockBitmap,
        offset: Vec2I,
    ) -> Self {
        Self {
            filled,
            outline,
            offset,
        }
    }
}
