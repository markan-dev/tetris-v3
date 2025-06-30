mod config;

pub use config::*;

use crate::animation::LinearAnimation;
use crate::constants::{
    UI_LINES_ANIMATION_LENGTH,
    UI_LINES_BAR_ANIMATION_LENGTH,
    UI_SCORE_ANIMATION_LENGTH,
};

pub struct UiAnimationState {
    pub lines: LinearAnimation<UI_LINES_ANIMATION_LENGTH>,
    pub lines_bar: LinearAnimation<UI_LINES_BAR_ANIMATION_LENGTH>,
    pub score: LinearAnimation<UI_SCORE_ANIMATION_LENGTH>,
}

impl UiAnimationState {
    #[must_use]
    pub const fn new(config: &UiAnimationConfig) -> Self {
        Self {
            lines_bar: LinearAnimation::new(&config.lines_bar),
            lines: LinearAnimation::new(&config.lines),
            score: LinearAnimation::new(&config.score),
        }
    }
}
