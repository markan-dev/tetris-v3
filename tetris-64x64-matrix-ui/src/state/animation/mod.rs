pub mod config;

use tetris_core::constants::DIGIT_C;

use crate::Animation;
use crate::state::animation::config::AnimationDurationConfig;

#[derive(Debug, Clone)]
pub struct UiAnimations<
    const LINES_ANIM_MAX_FRAME_C: usize,
    const LINES_BAR_ANIM_MAX_FRAME_C: usize,
> {
    pub lines: Animation<LINES_ANIM_MAX_FRAME_C>,
    pub lines_bar: Animation<LINES_BAR_ANIM_MAX_FRAME_C>,
    pub score: Animation<DIGIT_C>,
}

impl<
    const LINES_ANIM_MAX_FRAME_C: usize,
    const LINES_BAR_ANIM_MAX_FRAME_C: usize,
> UiAnimations<LINES_ANIM_MAX_FRAME_C, LINES_BAR_ANIM_MAX_FRAME_C>
{
    #[must_use]
    pub const fn new(config: &AnimationDurationConfig) -> Self {
        Self {
            lines: Animation::new(config.lines),
            lines_bar: Animation::new(config.lines_bar),
            score: Animation::new(config.score),
        }
    }
}
