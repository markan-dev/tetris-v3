use core::time::Duration;

use tetris_core::time::Time;

#[derive(Debug, Clone)]
pub struct TimeMock {
    elapsed_time: Duration,
}

impl TimeMock {
    #[must_use]
    pub const fn new(elapsed_time: Duration) -> Self {
        Self { elapsed_time }
    }
}

impl Time for TimeMock {
    fn elapsed_time(&mut self) -> Duration {
        self.elapsed_time
    }
}
