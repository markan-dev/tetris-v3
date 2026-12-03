use core::time::Duration;

use tetris_core::{Time, Timer};

#[derive(Debug, Clone)]
pub struct DeltaTimer<T> {
    time: T,
    last_update: Duration,
}

impl<T: Time> DeltaTimer<T> {
    #[must_use]
    pub fn new(time: T) -> Self {
        let last_update = time.now();
        Self { time, last_update }
    }
}

impl<T> Timer for DeltaTimer<T>
where
    T: Time,
{
    fn elapsed_time(&mut self) -> Duration {
        let now = self.time.now();
        let elapsed_micros = now.saturating_sub(self.last_update);
        self.last_update = now;
        elapsed_micros
    }
}
