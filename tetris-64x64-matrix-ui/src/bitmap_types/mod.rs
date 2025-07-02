use tetris_core::features::bitmap::Bitmap;

use crate::constants::{
    UI_BLOCK_SIZE,
    UI_LINES_ANIMATION_FRAME_HEIGHT,
    UI_LINES_ANIMATION_FRAME_WIDTH,
    UI_LINES_BAR_ANIMATION_FRAME_HEIGHT,
    UI_LINES_BAR_ANIMATION_FRAME_WIDTH,
    UI_LINES_BAR_ANIMATION_LENGTH,
    UI_MATRIX_SIZE,
    UI_MODAL_HEIGHT,
    UI_MODAL_WIDTH,
};

pub type BlockBitmap = Bitmap<UI_BLOCK_SIZE>;
pub type ModalBitmap = Bitmap<UI_MODAL_WIDTH, UI_MODAL_HEIGHT>;
pub type BackgroundBitmap = Bitmap<UI_MATRIX_SIZE>;

pub type LinesBarAnimationFrameBitmap = Bitmap<
    UI_LINES_BAR_ANIMATION_FRAME_WIDTH,
    UI_LINES_BAR_ANIMATION_FRAME_HEIGHT,
>;
pub type LinesBarAnimationMaskBitmap =
    Bitmap<UI_LINES_BAR_ANIMATION_FRAME_WIDTH, UI_LINES_BAR_ANIMATION_LENGTH>;

pub type LinesAnimationFrameBitmap =
    Bitmap<UI_LINES_ANIMATION_FRAME_WIDTH, UI_LINES_ANIMATION_FRAME_HEIGHT>;
