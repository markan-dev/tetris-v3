use core::time::Duration;
use std::time::Instant;

use tetris_v3::time::Time;

#[derive(Debug, Clone)]
pub struct SystemTimeImpl {
    last_update_time: Instant,
}

impl SystemTimeImpl {
    #[must_use]
    pub fn new() -> Self {
        Self {
            last_update_time: Instant::now(),
        }
    }
}

impl Time for SystemTimeImpl {
    fn elapsed_time(&mut self) -> Duration {
        let new_time = Instant::now();
        let time_elapsed = self.last_update_time.elapsed();
        self.last_update_time = new_time;
        time_elapsed
    }
}
