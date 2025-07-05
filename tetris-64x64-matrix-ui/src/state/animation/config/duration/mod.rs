use core::time::Duration;

#[derive(Debug, Clone)]
pub struct AnimationDurationConfig {
    pub lines: Duration,
    pub lines_bar: Duration,
    pub score: Duration,
}
