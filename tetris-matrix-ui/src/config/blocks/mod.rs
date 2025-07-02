use tetris_core::block::{BlockId, BlockPoints};
use tetris_core::const_for::const_for;
use tetris_core::constants::MAX_BLOCK_ROTATION;
use tetris_core::ui::ColorId;

use crate::bitmap_types::BlockBitmap;
use crate::config::UiBlock;
use crate::constants::UI_BLOCK_CUBE_SIZE;

#[derive(Debug)]
pub struct UiBlocks<const N: usize> {
    blocks: [[UiBlock; MAX_BLOCK_ROTATION]; N],
}

impl<const N: usize> UiBlocks<N> {
    const EMPTY_BLOCK: [UiBlock; MAX_BLOCK_ROTATION] =
        [UiBlock::EMPTY; MAX_BLOCK_ROTATION];

    #[must_use]
    pub const fn new<const S: usize>(
        points: &BlockPoints<S, N>,
        block_colors: &[ColorId; N],
    ) -> Self {
        let mut blocks = [Self::EMPTY_BLOCK; N];
        const_for!(i in 0..N => {
            const_for!(rotation in 0..MAX_BLOCK_ROTATION => {
                let points = points.points(BlockId(i), rotation);
                let color_id = block_colors[i];
                let (bitmap, offset) = BlockBitmap::block(points, color_id);
                let scaled_bitmap = bitmap.scaled(UI_BLOCK_CUBE_SIZE);
                let scaled_offset = offset.scaled(UI_BLOCK_CUBE_SIZE as i16);
                let outline = scaled_bitmap.outline();
                let ui_block = UiBlock::new(scaled_bitmap, outline, scaled_offset);
                blocks[i][rotation] = ui_block;
            });
        });
        Self { blocks }
    }

    #[must_use]
    pub const fn block(&self, id: BlockId, rotation: usize) -> &UiBlock {
        &self.blocks[id.0][rotation]
    }
}
