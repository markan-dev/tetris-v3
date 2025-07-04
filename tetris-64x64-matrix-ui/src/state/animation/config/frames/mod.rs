use tetris_core::features::bitmap::Bitmap;

use crate::constants::{
    UI_BLOCK_CUBE_SIZE,
    UI_LINES_ANIMATION_FRAME_WIDTH,
    UI_LINES_BAR_ANIMATION_FRAME_HEIGHT,
    UI_LINES_BAR_ANIMATION_FRAME_WIDTH,
};

#[derive(Debug, Clone)]
pub struct AnimationFrames {
    pub lines: Bitmap<UI_LINES_ANIMATION_FRAME_WIDTH, UI_BLOCK_CUBE_SIZE>,
    pub lines_bar: Bitmap<
        UI_LINES_BAR_ANIMATION_FRAME_WIDTH,
        UI_LINES_BAR_ANIMATION_FRAME_HEIGHT,
    >,
}
