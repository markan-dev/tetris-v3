use tetris_core::features::bitmap::block::{
    BlockOutlineBitmaps,
    CenteredBlockBitmaps,
    FilledBlockBitmaps,
};
use tetris_core::features::bitmap::{Bitmap, DigitBitmaps};

use crate::config::{BitmapPositions, ModalBitmaps};
use crate::constants::{
    UI_BLOCK_CUBE_SIZE,
    UI_BLOCK_SIZE,
    UI_CENTERED_BLOCK_HEIGHT,
    UI_CENTERED_BLOCK_WIDTH,
    UI_DIGIT_HEIGHT,
    UI_DIGIT_WIDTH,
    UI_DISPLAY_SIZE,
};

#[derive(Debug, Clone)]
pub struct UiBitmaps<const BLOCK_COUNT: usize> {
    pub digits: DigitBitmaps<UI_DIGIT_WIDTH, UI_DIGIT_HEIGHT>,
    pub blocks: FilledBlockBitmaps<UI_BLOCK_SIZE, UI_BLOCK_SIZE, BLOCK_COUNT>,
    pub block_outlines:
        BlockOutlineBitmaps<UI_BLOCK_SIZE, UI_BLOCK_SIZE, BLOCK_COUNT>,
    pub centered_blocks: CenteredBlockBitmaps<
        UI_CENTERED_BLOCK_WIDTH,
        UI_CENTERED_BLOCK_HEIGHT,
        BLOCK_COUNT,
    >,
    pub modals: ModalBitmaps,
    pub bg: Bitmap<UI_DISPLAY_SIZE>,
    pub block_cube: Bitmap<UI_BLOCK_CUBE_SIZE>,
    pub positions: BitmapPositions,
}
