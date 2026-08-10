use core::time::Duration;

use esp_hal::delay::Delay;
use tetris_v3::input_source::{InputEvent, InputSource};

pub struct ButtonMatrixInputSourceImpl {
    delay: Delay,
    pool_duration: Duration,
}

impl ButtonMatrixInputSourceImpl {
    #[must_use]
    pub const fn new(pool_duration: Duration) -> Self {
        Self {
            delay: Delay::new(),
            pool_duration,
        }
    }
}

impl InputSource for ButtonMatrixInputSourceImpl {
    fn read(&mut self) -> Option<InputEvent> {
        self.delay
            .delay_millis(self.pool_duration.as_millis() as u32);
        None
    }
}
