use crate::animation::UiAnimationConfig;
use crate::animation::linear::LinearAnimation;
use crate::constants::{
    UI_LINES_ANIMATION_MAX_FRAME_COUNT,
    UI_LINES_BAR_ANIMATION_MAX_FRAME_COUNT,
};

pub struct UiAnimationState<'a> {
    pub lines: LinearAnimation<'a, UI_LINES_ANIMATION_MAX_FRAME_COUNT>,
    pub lines_bar: LinearAnimation<'a, UI_LINES_BAR_ANIMATION_MAX_FRAME_COUNT>,
}

impl<'a> UiAnimationState<'a> {
    #[must_use]
    pub const fn new(config: &'a UiAnimationConfig) -> Self {
        Self {
            lines_bar: LinearAnimation::new(&config.lines_bar),
            lines: LinearAnimation::new(&config.lines),
        }
    }
}
