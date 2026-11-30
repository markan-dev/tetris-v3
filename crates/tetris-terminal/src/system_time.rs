use core::time::Duration;
use std::time::Instant;

use tetris::core::Timer;

#[derive(Debug, Clone)]
pub struct SystemTime {
    last_update_time: Instant,
}

impl SystemTime {
    #[must_use]
    pub fn new() -> Self {
        Self {
            last_update_time: Instant::now(),
        }
    }
}

impl Timer for SystemTime {
    fn elapsed_time(&mut self) -> Duration {
        let new_time = Instant::now();
        let time_elapsed = self.last_update_time.elapsed();
        self.last_update_time = new_time;
        time_elapsed
    }
}
