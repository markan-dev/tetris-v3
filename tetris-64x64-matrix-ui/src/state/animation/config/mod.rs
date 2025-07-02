mod duration;
mod frames;

pub use duration::*;
pub use frames::*;

pub struct AnimationsConfig {
    pub duration: AnimationDurationConfig,
    pub frames: AnimationFramesConfig,
}
