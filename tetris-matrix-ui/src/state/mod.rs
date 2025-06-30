use crate::UiOptions;
use crate::animation::state::UiAnimationState;
use crate::animation::state::config::UiAnimationConfig;

pub struct UiState {
    pub animation: UiAnimationState,
    pub top_layer_changed: bool,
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
            top_layer_changed: false,
            animation_enabled: options.animations_enabled,
        }
    }
}
