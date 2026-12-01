use esp_hal::time::Instant;
use tetris::core::Time;

pub struct Esp32s3Time;

impl Time for Esp32s3Time {
    fn now_micros(&self) -> u64 {
        Instant::now().duration_since_epoch().as_micros()
    }
}
