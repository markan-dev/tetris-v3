use core::time::Duration;

pub struct LinearAnimationConfig {
    pub frame_duration: Duration,
    pub step: i16,
    pub max: usize,
}
