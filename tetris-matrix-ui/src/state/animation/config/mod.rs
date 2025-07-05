mod duration;
mod frame;

pub use duration::*;
pub use frame::*;

#[derive(Debug, Clone)]
pub struct AnimationsConfig {
    pub duration: AnimationDurationConfig,
    pub frame: AnimationFrameConfig,
}
