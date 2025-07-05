pub mod animation;

use crate::UiOptions;
use crate::state::animation::UiAnimations;
use crate::state::animation::config::AnimationDurationConfig;

#[derive(Debug, Clone)]
pub struct UiState<
    const LINES_ANIM_MAX_FRAME_C: usize,
    const LINES_BAR_ANIM_MAX_FRAME_C: usize,
> {
    pub animations:
        UiAnimations<LINES_ANIM_MAX_FRAME_C, LINES_BAR_ANIM_MAX_FRAME_C>,
    pub top_layer_changed: bool,
    pub animation_enabled: bool,
}

impl<
    'a,
    const LINES_ANIM_MAX_FRAME_C: usize,
    const LINES_BAR_ANIM_MAX_FRAME_C: usize,
> UiState<LINES_ANIM_MAX_FRAME_C, LINES_BAR_ANIM_MAX_FRAME_C>
{
    #[must_use]
    pub const fn new(
        durations: &'a AnimationDurationConfig,
        options: UiOptions,
    ) -> Self {
        Self {
            animations: UiAnimations::new(durations),
            top_layer_changed: false,
            animation_enabled: options.animations_enabled,
        }
    }
}
