use crate::bitmap_types::{
    LinesAnimationFrameBitmap,
    LinesBarAnimationFrameBitmap,
    LinesBarAnimationMaskBitmap,
};

pub struct AnimationFramesConfig {
    pub lines: LinesAnimationFrameBitmap,
    pub lines_bar_mask: LinesBarAnimationMaskBitmap,
    pub lines_bar_segment: LinesBarAnimationFrameBitmap,
    pub lines_bar_segment_mask: LinesBarAnimationFrameBitmap,
}
