mod duration;
mod frames;

pub use duration::*;
pub use frames::*;

#[derive(Debug, Clone)]
pub struct AnimationsConfig {
    pub duration: AnimationDurations,
    pub frames: AnimationFrames,
}
