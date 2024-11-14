use std::time::{Duration, SystemTime};

use crate::tetris::TimerConfig;

use super::Timer;

pub struct TimerImpl {
    tick_duration: Duration,
    min_duration: Duration,
    last_update_time: SystemTime,
    time_elapsed: Duration,
}

impl TimerImpl {
    pub fn new(config: &'static TimerConfig) -> Self {
        Self {
            tick_duration: config.tick_duration,
            min_duration: config.min_duration,
            last_update_time: SystemTime::now(),
            time_elapsed: Duration::ZERO,
        }
    }
}

impl Timer for TimerImpl {
    fn update(&mut self) -> bool {
        self.time_elapsed += self.last_update_time.elapsed().unwrap();
        self.last_update_time = SystemTime::now();
        if self.time_elapsed >= self.tick_duration {
            self.time_elapsed -= self.tick_duration;
            true
        } else {
            false
        }
    }

    fn reset(&mut self) {
        self.last_update_time = SystemTime::now();
        self.time_elapsed = Duration::ZERO;
    }

    fn decrement_tick_duration(&mut self, by: Duration) {
        if self.min_duration + by >= self.tick_duration {
            self.tick_duration -= by;
        } else {
            self.tick_duration = self.min_duration;
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    use pretty_assertions::assert_eq;

    #[test]
    fn test_update() {
        todo!()
    }

    #[test]
    fn test_reset() {
        todo!()
    }

    #[test]
    fn test_decrement_tick_duration() {
        todo!()
    }
}
