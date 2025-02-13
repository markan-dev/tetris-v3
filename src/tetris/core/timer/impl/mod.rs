use std::time::{Duration, SystemTime};

use thiserror::Error;

use super::Timer;

#[derive(Error, Debug, PartialEq, Eq)]
pub enum TimerError {
    #[error("Current Time ({0:?}) is earlier than previous time ({1:?})")]
    BadTime(SystemTime, SystemTime),
}

pub struct TimerImpl {
    tick_duration: Duration,
    last_update_time: SystemTime,
    time_elapsed: Duration,
    time_getter: Box<dyn FnMut() -> SystemTime>,
    duration_computer: Box<dyn Fn(usize) -> Duration>,
}

impl TimerImpl {
    #[must_use]
    pub fn new(
        initial_level: usize,
        time_getter: Box<dyn FnMut() -> SystemTime>,
        duration_computer: Box<dyn Fn(usize) -> Duration>,
    ) -> Self {
        Self {
            tick_duration: (duration_computer)(initial_level),
            last_update_time: SystemTime::UNIX_EPOCH,
            time_elapsed: Duration::ZERO,
            time_getter,
            duration_computer,
        }
    }

    fn update_elapsed_time(&mut self) -> Result<(), TimerError> {
        let new_time = (self.time_getter)();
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
        self.last_update_time = (self.time_getter)();
        self.time_elapsed = Duration::ZERO;
    }

    fn set_tick_duration(&mut self, level: usize) {
        self.tick_duration = (self.duration_computer)(level);
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    use pretty_assertions::assert_eq;
    use test_case::test_case;

    fn create_tick_delay_computer() -> Box<dyn Fn(usize) -> Duration> {
        Box::new(|initial_level| Duration::from_millis(initial_level as u64))
    }

    fn create_time_getter(
        duration_step: u64,
    ) -> Box<dyn FnMut() -> SystemTime> {
        let mut tick_duration = 0;
        Box::new(move || {
            let time =
                SystemTime::UNIX_EPOCH + Duration::from_millis(tick_duration);
            tick_duration += duration_step;
            time
        })
    }

    #[test_case(
        3,
        [false, false, false, false, true, false, false, true, false];
        "with overflow"
    )]
    #[test_case(
        5,
        [false, false, true, false, true, false];
        "without overflow"
    )]
    fn test_update<const N: usize>(duration_step: u64, expected: [bool; N]) {
        let mut timer = TimerImpl::new(
            10,
            create_time_getter(duration_step),
            create_tick_delay_computer(),
        );
        let mut actual = [false; N];
        actual.fill_with(|| timer.update());

        assert_eq!(actual, expected);
    }

    #[test]
    fn test_reset() {
        let update_indexes = [2];
        let expected = [false, false, false, false, true, false, true, false];

        let mut timer = TimerImpl::new(
            10,
            create_time_getter(4),
            create_tick_delay_computer(),
        );

        let mut actual = [false; 8];
        for (i, item) in actual.iter_mut().enumerate() {
            if update_indexes.contains(&i) {
                timer.reset();
            }
            *item = timer.update();
        }

        assert_eq!(actual, expected);
    }

    #[test_case(3, Duration::from_millis(3))]
    #[test_case(8, Duration::from_millis(8))]
    #[test_case(10, Duration::from_millis(10))]
    fn test_set_tick_duration(level: usize, expected: Duration) {
        let mut timer = TimerImpl::new(
            1,
            create_time_getter(4),
            create_tick_delay_computer(),
        );
        timer.set_tick_duration(level);

        assert_eq!(timer.tick_duration, expected);
    }
}
