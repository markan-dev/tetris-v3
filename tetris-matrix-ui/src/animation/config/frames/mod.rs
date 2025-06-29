use crate::bitmap::{
    LinesAnimationFrameBitmap,
    LinesBarAnimationFrameBitmap,
    LinesBarAnimationMaskBitmap,
};

pub struct AnimationFramesConfig {
    pub lines: LinesAnimationFrameBitmap,
    pub lines_bar: LinesBarAnimationFrameBitmap,
    pub lines_bar_mask: LinesBarAnimationMaskBitmap,
}
