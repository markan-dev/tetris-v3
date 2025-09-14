use core::time::Duration;
use std::time::{SystemTime, SystemTimeError};

use tetris_backend::core::time::Time;
use thiserror::Error;

#[derive(Error, Debug)]
enum TimeError {
    #[error(transparent)]
    BadTime(#[from] SystemTimeError),
}

#[derive(Debug, Clone)]
pub struct TerminalTimeImpl {
    last_update_time: SystemTime,
}

impl TerminalTimeImpl {
    #[must_use]
    pub fn new() -> Self {
        Self {
            last_update_time: SystemTime::now(),
        }
    }
}

impl Time for TerminalTimeImpl {
    fn elapsed_time(&mut self) -> Duration {
        let new_time = SystemTime::now();
        let time_elapsed = new_time
            .duration_since(self.last_update_time)
            .map_err(TimeError::BadTime)
            .unwrap();
        self.last_update_time = new_time;
        time_elapsed
    }
}
