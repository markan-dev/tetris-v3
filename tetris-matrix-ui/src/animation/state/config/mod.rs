mod frames;

pub use frames::*;

use crate::animation::LinearAnimationConfig;

pub struct UiAnimationConfig {
    pub lines: LinearAnimationConfig,
    pub lines_bar: LinearAnimationConfig,
    pub score: LinearAnimationConfig,
    pub frames: AnimationFramesConfig,
}
