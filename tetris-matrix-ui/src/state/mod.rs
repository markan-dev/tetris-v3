use crate::UiOptions;
use crate::animation::state::{UiAnimationConfig, UiAnimationState};

pub struct UiState {
    pub animation: UiAnimationState,
    pub changed: bool,
    pub animation_enabled: bool,
}

impl<'a> UiState {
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
