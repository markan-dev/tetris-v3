use std::time::{Duration, SystemTime, SystemTimeError};

use thiserror::Error;

use super::Time;

#[derive(Error, Debug)]
enum TimeError {
    #[error(transparent)]
    BadTime(#[from] SystemTimeError),
}

pub struct TimeImpl {
    last_update_time: SystemTime,
    time_getter: Box<dyn FnMut() -> SystemTime>,
}

impl TimeImpl {
    #[must_use]
    pub fn new(time_getter: Box<dyn FnMut() -> SystemTime>) -> Self {
        Self {
            last_update_time: SystemTime::UNIX_EPOCH,
            time_getter,
        }
    }
}

impl Time for TimeImpl {
    fn elapsed_time(&mut self) -> Duration {
        let new_time = (self.time_getter)();
        let time_elapsed = new_time
            .duration_since(self.last_update_time)
            .map_err(TimeError::BadTime)
            .unwrap();
        self.last_update_time = new_time;
        time_elapsed
    }
}

#[cfg(test)]
mod tests {
    use pretty_assertions::assert_eq;

    use super::*;

    #[test]
    fn test_time_elapsed() {
        let mut time = SystemTime::UNIX_EPOCH;
        let time_getter = move || {
            time += Duration::from_millis(1);
            time
        };
        let mut time = TimeImpl::new(Box::new(time_getter));

        let actual = [(); 10].map(|()| time.elapsed_time());
        let expected = [Duration::from_millis(1); 10];

        assert_eq!(actual, expected);
    }
}
