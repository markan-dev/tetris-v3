use crate::animation::linear::LinearAnimationConfig;
use crate::bitmap::{
    LinesAnimationFrameSegmentBitmap,
    LinesBarAnimationFrameBitmap,
};

pub struct UiAnimationConfig {
    pub lines: LinearAnimationConfig,
    pub lines_frame_segment: LinesAnimationFrameSegmentBitmap,
    pub lines_bar: LinearAnimationConfig,
    pub lines_bar_frame: LinesBarAnimationFrameBitmap,
}
