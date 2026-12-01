use core::time::Duration;

use esp_hal::time::Instant;
use tetris::core::Time;

pub struct Esp32s3Time;

impl Time for Esp32s3Time {
    fn now(&self) -> Duration {
        Duration::from_micros(Instant::now().duration_since_epoch().as_micros())
    }
}
