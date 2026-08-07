use core::time::Duration;

use esp_hal::delay::Delay;
use tetris_v3::event_emitter::{EventEmitter, InputEvent};

pub struct Esp32EventEmitterImpl {
    delay: Delay,
    pool_duration: Duration,
}

impl Esp32EventEmitterImpl {
    #[must_use]
    pub const fn new(pool_duration: Duration) -> Self {
        Self {
            delay: Delay::new(),
            pool_duration,
        }
    }
}

impl EventEmitter for Esp32EventEmitterImpl {
    fn read(&mut self) -> Option<InputEvent> {
        self.delay
            .delay_millis(self.pool_duration.as_millis() as u32);
        None
    }
}
