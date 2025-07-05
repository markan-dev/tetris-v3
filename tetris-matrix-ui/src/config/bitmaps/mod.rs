use tetris_core::features::bitmap::Bitmap;
use tetris_core::features::bitmap::block::{
    BlockOutlineBitmaps,
    CenteredBlockBitmaps,
    FilledBlockBitmaps,
};
use tetris_core::features::bitmap::digits::DigitBitmaps;

use crate::config::{BitmapPositions, ModalBitmaps};

#[derive(Debug, Clone)]
pub struct UiBitmaps<
    const DISPLAY_X: usize,
    const DISPLAY_Y: usize,
    const BLOCK_BMP_S: usize,
    const CENTERED_BLOCK_BMP_X: usize,
    const CENTERED_BLOCK_BMP_Y: usize,
    const DIGIT_BMP_X: usize,
    const DIGIT_BMP_Y: usize,
    const BLOCK_CUBE_BMP_S: usize,
    const BLOCK_C: usize,
> {
    pub digits: DigitBitmaps<DIGIT_BMP_X, DIGIT_BMP_Y>,
    pub blocks: FilledBlockBitmaps<BLOCK_BMP_S, BLOCK_C>,
    pub block_outlines: BlockOutlineBitmaps<BLOCK_BMP_S, BLOCK_C>,
    pub centered_blocks: CenteredBlockBitmaps<
        CENTERED_BLOCK_BMP_X,
        CENTERED_BLOCK_BMP_Y,
        BLOCK_C,
    >,
    pub modals: ModalBitmaps<DISPLAY_X, DISPLAY_Y>,
    pub bg: Bitmap<DISPLAY_X, DISPLAY_Y>,
    pub block_cube: Bitmap<BLOCK_CUBE_BMP_S>,
    pub positions: BitmapPositions,
}
