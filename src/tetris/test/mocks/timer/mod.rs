use std::time::Duration;

use crate::core::game::components::timer::Timer;

pub struct TimerMock {
    elapsed_time: Duration,
}

impl TimerMock {
    #[must_use]
    pub const fn new(elapsed_time: Duration) -> Self {
        Self { elapsed_time }
    }
}

impl Timer for TimerMock {
    fn elapsed_time(&mut self) -> Duration {
        self.elapsed_time
    }
}
