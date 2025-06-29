use crate::UiOptions;
use crate::animation::{UiAnimationConfig, UiAnimationState};

pub struct UiState<'a> {
    pub animation: UiAnimationState<'a>,
    pub changed: bool,
    pub animation_enabled: bool,
}

impl<'a> UiState<'a> {
    #[must_use]
    pub const fn new(
        config: &'a UiAnimationConfig,
        options: &UiOptions,
    ) -> Self {
        Self {
            animation: UiAnimationState::new(config),
            changed: true,
            animation_enabled: options.animations_enabled,
        }
    }
}
