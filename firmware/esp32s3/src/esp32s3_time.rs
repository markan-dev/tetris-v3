use core::time::Duration;

use esp_hal::time::Instant;
use tetris::core::Timer;

#[derive(Debug, Clone)]
pub struct Esp32s3Time {
    last_update_time: Instant,
}

impl Esp32s3Time {
    #[must_use]
    pub fn new() -> Self {
        Self {
            last_update_time: Instant::now(),
        }
    }
}

impl Timer for Esp32s3Time {
    fn elapsed_time(&mut self) -> Duration {
        let new_time = Instant::now();
        let time_elapsed = self.last_update_time.elapsed();
        self.last_update_time = new_time;
        core::time::Duration::from_micros(time_elapsed.as_micros())
    }
}
