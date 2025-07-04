use core::time::Duration;
use std::time::{SystemTime, SystemTimeError};

use tetris_backend::core::ui::Time;
use thiserror::Error;

#[derive(Error, Debug)]
enum TimeError {
    #[error(transparent)]
    BadTime(#[from] SystemTimeError),
}

#[derive(Debug, Clone)]
pub struct ConsoleTimeImpl {
    last_update_time: SystemTime,
    time_getter: fn() -> SystemTime,
}

impl ConsoleTimeImpl {
    #[must_use]
    pub fn new(time_getter: fn() -> SystemTime) -> Self {
        Self {
            last_update_time: time_getter(),
            time_getter,
        }
    }
}

impl Time for ConsoleTimeImpl {
    fn elapsed_time(&mut self) -> Duration {
        let new_time = (self.time_getter)();
        let time_elapsed = new_time
            .duration_since(self.last_update_time)
            .map_err(TimeError::BadTime)
            .unwrap();
        self.last_update_time = new_time;
        time_elapsed
    }
}
