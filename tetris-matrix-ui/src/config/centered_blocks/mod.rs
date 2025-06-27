use tetris_core::block::{BlockId, BlockShape};
use tetris_core::const_for::const_for;
use tetris_core::ui::ColorId;

use crate::bitmap::CenteredBlockBitmap;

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
        let mut blocks = [CenteredBlockBitmap::EMPTY; N];
        const_for!(i in 0..N => {
            let points = &shapes[i].points;
            let color_id = block_colors[i];
            let (bitmap, _) = CenteredBlockBitmap::block(points, color_id);
            blocks[i] = bitmap.center().fill(ColorId::BLACK);
        });
        Self { blocks }
    }

    #[must_use]
    pub const fn block(&self, id: BlockId) -> &CenteredBlockBitmap {
        &self.blocks[id.0]
    }
}
