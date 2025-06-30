mod duration;
mod frames;

pub use duration::*;
pub use frames::*;

pub struct UiAnimationConfig {
    pub duration: AnimationDurationConfig,
    pub frames: AnimationFramesConfig,
}
