pub mod config;

use crate::animation::Animation;
use crate::animation::state::config::UiAnimationConfig;
use crate::constants::{
    UI_LINES_ANIMATION_LENGTH,
    UI_LINES_BAR_ANIMATION_LENGTH,
    UI_SCORE_ANIMATION_LENGTH,
};

pub struct UiAnimationState {
    pub lines: Animation<UI_LINES_ANIMATION_LENGTH>,
    pub lines_bar: Animation<UI_LINES_BAR_ANIMATION_LENGTH>,
    pub score: Animation<UI_SCORE_ANIMATION_LENGTH>,
}

impl UiAnimationState {
    #[must_use]
    pub const fn new(config: &UiAnimationConfig) -> Self {
        Self {
            lines: Animation::new(config.duration.lines),
            lines_bar: Animation::new(config.duration.lines_bar),
            score: Animation::new(config.duration.score),
        }
    }
}
