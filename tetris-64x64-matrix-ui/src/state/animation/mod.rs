pub mod config;

use crate::Animation;
use crate::constants::{
    UI_LINES_ANIMATION_LENGTH,
    UI_LINES_BAR_ANIMATION_LENGTH,
    UI_SCORE_ANIMATION_LENGTH,
};
use crate::state::animation::config::AnimationsConfig;

pub struct UiAnimations {
    pub lines: Animation<UI_LINES_ANIMATION_LENGTH>,
    pub lines_bar: Animation<UI_LINES_BAR_ANIMATION_LENGTH>,
    pub score: Animation<UI_SCORE_ANIMATION_LENGTH>,
}

impl UiAnimations {
    #[must_use]
    pub const fn new(config: &AnimationsConfig) -> Self {
        Self {
            lines: Animation::new(config.duration.lines),
            lines_bar: Animation::new(config.duration.lines_bar),
            score: Animation::new(config.duration.score),
        }
    }
}
