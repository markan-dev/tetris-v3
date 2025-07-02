mod duration;
mod frames;

pub use duration::*;
pub use frames::*;

pub struct AnimationsConfig {
    pub duration: AnimationDurations,
    pub frames: AnimationFrames,
}
