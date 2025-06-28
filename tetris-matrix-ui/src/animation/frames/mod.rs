use crate::bitmap::{LinesAnimationFrameBitmap, LinesBarAnimationFrameBitmap};

#[derive(Default)]
pub struct UiAnimationFrames {
    pub lines: LinesAnimationFrameBitmap,
    pub lines_bar: LinesBarAnimationFrameBitmap,
}
