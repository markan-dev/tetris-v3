mod frames;

pub use frames::*;

use crate::animation::linear::LinearAnimationConfig;

pub struct UiAnimationConfig {
    pub lines: LinearAnimationConfig,
    pub lines_bar: LinearAnimationConfig,
    pub frames: AnimationFramesConfig,
}
