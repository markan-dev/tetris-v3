pub mod animation;

use crate::UiOptions;
use crate::state::animation::UiAnimations;
use crate::state::animation::config::AnimationsConfig;

#[derive(Debug, Clone)]
pub struct UiState {
    pub animations: UiAnimations,
    pub top_layer_changed: bool,
    pub animation_enabled: bool,
}

impl<'a> UiState {
    #[must_use]
    pub const fn new(config: &'a AnimationsConfig, options: UiOptions) -> Self {
        Self {
            animations: UiAnimations::new(config),
            top_layer_changed: false,
            animation_enabled: options.animations_enabled,
        }
    }
}
