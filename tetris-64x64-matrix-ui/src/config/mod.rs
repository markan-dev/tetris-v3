mod bitmap_positions;
mod modals;

pub use bitmap_positions::*;
pub use modals::*;
use tetris_core::features::bitmap::block_bitmaps::{
    BlockOutlineBitmaps,
    CenteredBlockBitmaps,
    FilledBlockBitmaps,
};
use tetris_core::features::bitmap::{Bitmap, Digits};
use tetris_core::ui::ColorId;

use crate::constants::{
    UI_BLOCK_CUBE_SIZE,
    UI_BLOCK_SIZE,
    UI_CENTERED_BLOCK_HEIGHT,
    UI_CENTERED_BLOCK_WIDTH,
    UI_DIGIT_HEIGHT,
    UI_DIGIT_WIDTH,
    UI_MATRIX_SIZE,
};
use crate::state::animation::config::AnimationsConfig;

pub struct UiConfig<'a, const BLOCK_COUNT: usize> {
    pub animations: AnimationsConfig,
    pub block_colors: &'a [ColorId; BLOCK_COUNT],
    pub digits: &'a Digits<UI_DIGIT_WIDTH, UI_DIGIT_HEIGHT>,
    pub blocks: FilledBlockBitmaps<UI_BLOCK_SIZE, UI_BLOCK_SIZE, BLOCK_COUNT>,
    pub block_outlines:
        BlockOutlineBitmaps<UI_BLOCK_SIZE, UI_BLOCK_SIZE, BLOCK_COUNT>,
    pub centered_blocks: CenteredBlockBitmaps<
        UI_CENTERED_BLOCK_WIDTH,
        UI_CENTERED_BLOCK_HEIGHT,
        BLOCK_COUNT,
    >,
    pub modals: ModalsConfig,
    pub bg: Bitmap<UI_MATRIX_SIZE>,
    pub block_cube: &'a Bitmap<UI_BLOCK_CUBE_SIZE>,
    pub positions: BitmapPositions,
}
