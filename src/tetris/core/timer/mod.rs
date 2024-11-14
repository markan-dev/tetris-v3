use std::time::Duration;

use crate::tetris::config::TimerConfig;

#[derive(Debug, PartialEq, Eq)]
pub enum TimerError {
    BadTime,
}

pub struct Timer {
    tick_duration: Duration,
    min: Duration,
    last_update_time: Duration,
    time_elapsed: Duration,
}

impl Timer {
    pub fn new(config: &'static TimerConfig) -> Self {
        Self {
            tick_duration: config.tick_duration,
            min: config.min,
            last_update_time: Duration::ZERO,
            time_elapsed: Duration::ZERO,
        }
    }

    pub fn reset(&mut self, current_time: Duration) {
        self.last_update_time = current_time;
    }

    pub fn update(&mut self, new_time: Duration) -> Result<bool, TimerError> {
        if new_time < self.last_update_time {
            return Err(TimerError::BadTime);
        }
        self.time_elapsed += new_time - self.last_update_time;
        self.last_update_time = new_time;
        Ok(if self.time_elapsed >= self.tick_duration {
            self.time_elapsed -= self.tick_duration;
            true
        } else {
            false
        })
    }

    pub fn decrement_tick_duration(&mut self, by: Duration) {
        if (by + self.min < self.tick_duration) {
            self.tick_duration -= by;
        } else {
            self.tick_duration = self.min;
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    use core::time;
    use pretty_assertions::assert_eq;
    use test_case::test_case;

    const fn duration(duration: u64) -> Duration {
        Duration::from_millis(duration)
    }

    #[test]
    fn test_start() {
        todo!()
    }

    #[test_case([
        (duration(3), Ok(false)),
        (duration(6), Ok(false)),
        (duration(9), Ok(false)),
    ]; "not enough")]
    #[test_case([
        (duration(4), Ok(false)),
        (duration(10), Ok(true)),
    ]; "just enough")]
    #[test_case([
        (duration(3), Ok(false)),
        (duration(8), Ok(false)),
        (duration(15), Ok(true)),
    ]; "enough with overflow")]
    #[test_case([
        (duration(1), Ok(false)),
        (duration(11), Ok(true)),
        (duration(17), Ok(false)),
        (duration(20), Ok(true)),
    ]; "two times")]
    #[test_case([
        (duration(7), Ok(false)),
        (duration(2), Err(TimerError::BadTime)),
    ]; "smaller new time")]
    fn test_update<const N: usize>(
        durations_and_expected: [(Duration, Result<bool, TimerError>); N],
    ) {
        const CONFIG: TimerConfig = TimerConfig {
            tick_duration: duration(10),
            min: duration(10),
        };

        let mut timer = Timer::new(&CONFIG);

        for (duration, expected) in durations_and_expected {
            assert_eq!(timer.update(duration), expected);
        }
    }

    #[test_case(duration(6), duration(4); "to more than min")]
    #[test_case(duration(8), duration(2); "to min")]
    #[test_case(duration(10), duration(2); "to less than min")]
    fn test_decrement_tick_duration(
        by: Duration,
        expected_tick_duration: Duration,
    ) {
        const CONFIG: TimerConfig = TimerConfig {
            tick_duration: duration(10),
            min: duration(2),
        };

        let mut timer = Timer::new(&CONFIG);
        timer.decrement_tick_duration(by);

        assert_eq!(timer.tick_duration, expected_tick_duration);
    }
}
