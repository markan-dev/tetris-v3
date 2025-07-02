use tetris_core::features::bitmap::Bitmap;

use crate::constants::{
    UI_LINES_ANIMATION_FRAME_HEIGHT,
    UI_LINES_ANIMATION_FRAME_WIDTH,
    UI_LINES_BAR_ANIMATION_FRAME_HEIGHT,
    UI_LINES_BAR_ANIMATION_FRAME_WIDTH,
    UI_LINES_BAR_ANIMATION_LENGTH,
};

type LinesBarFrame = Bitmap<
    UI_LINES_BAR_ANIMATION_FRAME_WIDTH,
    UI_LINES_BAR_ANIMATION_FRAME_HEIGHT,
>;
type LinesFrame =
    Bitmap<UI_LINES_ANIMATION_FRAME_WIDTH, UI_LINES_ANIMATION_FRAME_HEIGHT>;
type LinesBarMask =
    Bitmap<UI_LINES_BAR_ANIMATION_FRAME_WIDTH, UI_LINES_BAR_ANIMATION_LENGTH>;

pub struct AnimationFramesConfig {
    pub lines: LinesFrame,
    pub lines_bar_mask: LinesBarMask,
    pub lines_bar_segment: LinesBarFrame,
    pub lines_bar_segment_mask: LinesBarFrame,
}
