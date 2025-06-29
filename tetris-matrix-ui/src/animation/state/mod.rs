use crate::animation::UiAnimationConfig;
use crate::animation::linear::LinearAnimation;
use crate::constants::{
    UI_LINES_ANIMATION_LENGTH,
    UI_LINES_BAR_ANIMATION_LENGTH,
};

pub struct UiAnimationState<'a> {
    pub lines: LinearAnimation<'a, UI_LINES_ANIMATION_LENGTH>,
    pub lines_bar: LinearAnimation<'a, UI_LINES_BAR_ANIMATION_LENGTH>,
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
