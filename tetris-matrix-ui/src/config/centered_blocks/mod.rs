use tetris_core::block::{BlockId, BlockShape};
use tetris_core::const_for::const_for;
use tetris_core::ui::ColorId;
use tetris_core::ui::bitmap::Bitmap;

use crate::BlockBitmap;
use crate::bitmap_types::CenteredBlockBitmap;
use crate::constants::UI_BLOCK_CUBE_SIZE;

#[derive(Debug)]
pub struct UiCenteredBlocks<const N: usize> {
    blocks: [CenteredBlockBitmap; N],
}

impl<const N: usize> UiCenteredBlocks<N> {
    #[must_use]
    pub const fn new<const S: usize>(
        shapes: &[BlockShape<S>; N],
        block_colors: &[ColorId; N],
    ) -> Self {
        let mut blocks = [Bitmap::EMPTY; N];
        const_for!(i in 0..N => {
            let points = &shapes[i].points;
            let color_id = block_colors[i];
            let (bitmap, _) = BlockBitmap::block(points, color_id);
            let scaled_bitmap: BlockBitmap = bitmap.scaled(UI_BLOCK_CUBE_SIZE);
            blocks[i] = CenteredBlockBitmap::filled(ColorId::BLACK)
                .insert_centered(&scaled_bitmap);
        });
        Self { blocks }
    }

    #[must_use]
    pub const fn block(&self, id: BlockId) -> &CenteredBlockBitmap {
        &self.blocks[id.0]
    }
}
