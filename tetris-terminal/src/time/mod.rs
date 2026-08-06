use core::time::Duration;
use std::time::Instant;

use tetris_backend::core::time::Time;

#[derive(Debug, Clone)]
pub struct TerminalTimeImpl {
    last_update_time: Instant,
}

impl TerminalTimeImpl {
    #[must_use]
    pub fn new() -> Self {
        Self {
            last_update_time: Instant::now(),
        }
    }
}

impl Time for TerminalTimeImpl {
    fn elapsed_time(&mut self) -> Duration {
        let new_time = Instant::now();
        let time_elapsed = self.last_update_time.elapsed();
        self.last_update_time = new_time;
        time_elapsed
    }
}
