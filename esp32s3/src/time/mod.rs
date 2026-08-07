use core::time::Duration;

use esp_hal::time::Instant;
use tetris_v3::time::Time;

#[derive(Debug, Clone)]
pub struct Esp32TimeImpl {
    last_update_time: Instant,
}

impl Esp32TimeImpl {
    #[must_use]
    pub fn new() -> Self {
        Self {
            last_update_time: Instant::now(),
        }
    }
}

impl Time for Esp32TimeImpl {
    fn elapsed_time(&mut self) -> Duration {
        let new_time = Instant::now();
        let time_elapsed = self.last_update_time.elapsed();
        self.last_update_time = new_time;
        core::time::Duration::from_micros(time_elapsed.as_micros())
    }
}
