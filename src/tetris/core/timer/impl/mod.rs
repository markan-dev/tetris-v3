use std::time::{Duration, SystemTime};

use thiserror::Error;

use crate::tetris::TimerConfig;

use super::Timer;

#[derive(Error, Debug, PartialEq, Eq)]
pub enum TimerError {
    #[error("Current Time ({0:?}) is earlier than previous time ({1:?})")]
    BadTime(SystemTime, SystemTime),
}

pub struct TimerImpl {
    tick_duration: Duration,
    min_duration: Duration,
    last_update_time: SystemTime,
    time_elapsed: Duration,
    get_time: Box<dyn FnMut() -> SystemTime>,
}

impl TimerImpl {
    pub fn new(
        config: &'static TimerConfig,
        get_time: Box<dyn FnMut() -> SystemTime>,
    ) -> Self {
        Self {
            tick_duration: config.tick_duration,
            min_duration: config.min_duration,
            last_update_time: SystemTime::UNIX_EPOCH,
            time_elapsed: Duration::ZERO,
            get_time,
        }
    }

    fn update_elapsed_time(&mut self) -> Result<(), TimerError> {
        let new_time = (self.get_time)();
        self.time_elapsed += new_time
            .duration_since(self.last_update_time)
            .map_err(|_| {
                TimerError::BadTime(new_time, self.last_update_time)
            })?;
        self.last_update_time = new_time;
        Ok(())
    }

    fn is_tick(&mut self) -> bool {
        if self.time_elapsed >= self.tick_duration {
            self.time_elapsed -= self.tick_duration;
            return true;
        }
        false
    }
}

impl Timer for TimerImpl {
    fn update(&mut self) -> bool {
        self.update_elapsed_time().unwrap();
        self.is_tick()
    }

    fn reset(&mut self) {
        self.last_update_time = (self.get_time)();
        self.time_elapsed = Duration::ZERO;
    }

    fn decrement_tick_duration(&mut self, by: Duration) {
        if self.tick_duration >= self.min_duration + by {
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
    use test_case::test_case;

    const CONFIG: TimerConfig = TimerConfig {
        tick_duration: duration(10),
        min_duration: duration(2),
    };

    const fn duration(milis: u64) -> Duration {
        Duration::from_millis(milis)
    }

    fn create_get_time(duration_step: u64) -> Box<dyn FnMut() -> SystemTime> {
        let mut tick_duration = 0;
        Box::new(move || {
            let time = SystemTime::UNIX_EPOCH + duration(tick_duration);
            tick_duration += duration_step;
            time
        })
    }

    #[test_case(
        3,
        &[false, false, false, false, true, false, false, true, false];
        "with overflow"
    )]
    #[test_case(
        5,
        &[false, false, true, false, true, false];
        "without overflow"
    )]
    fn test_update(duration_step: u64, expected: &[bool]) {
        let mut timer = TimerImpl::new(&CONFIG, create_get_time(duration_step));

        for expected_value in expected {
            assert_eq!(timer.update(), *expected_value);
        }
    }

    #[test]
    fn test_reset() {
        let update_indexes = &[2];
        let expected = &[false, false, false, false, true, false, true, false];

        let mut timer = TimerImpl::new(&CONFIG, create_get_time(4));

        for (i, expected_value) in expected.iter().enumerate() {
            if update_indexes.contains(&i) {
                timer.reset();
            }
            assert_eq!(timer.update(), *expected_value);
        }
    }

    #[test_case(3, 7; "more than min")]
    #[test_case(8, 2; "exactly min")]
    #[test_case(10, 2; "less than min")]
    fn test_decrement_tick_duration(by: u64, expected: u64) {
        let mut timer = TimerImpl::new(&CONFIG, create_get_time(4));

        timer.decrement_tick_duration(duration(by));

        assert_eq!(timer.tick_duration, duration(expected))
    }
}
