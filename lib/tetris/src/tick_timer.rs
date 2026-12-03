use core::time::Duration;

#[derive(Debug, Clone)]
pub struct TickTimer {
    duration: Duration,
    elapsed_time: Duration,
}

impl TickTimer {
    #[must_use]
    pub fn new(duration: Duration) -> Self {
        Self {
            duration: Self::clamp_duration(duration),
            elapsed_time: Duration::ZERO,
        }
    }

    #[allow(clippy::missing_const_for_fn)]
    fn clamp_duration(duration: Duration) -> Duration {
        duration.max(Duration::from_millis(1))
    }

    pub fn set_duration(&mut self, duration: Duration) {
        self.duration = Self::clamp_duration(duration);
    }

    #[must_use]
    #[allow(clippy::missing_const_for_fn)]
    pub fn tick_count(&mut self, delta: Duration) -> usize {
        self.elapsed_time += delta;
        let mut timeout = 0;
        while self.elapsed_time >= self.duration {
            self.elapsed_time -= self.duration;
            timeout += 1;
        }
        timeout
    }

    pub const fn reset(&mut self) {
        self.elapsed_time = Duration::ZERO;
    }
}

#[cfg(test)]
mod tests {
    use pretty_assertions::assert_eq;
    use test_case::test_case;

    use super::*;

    #[test_case(0, 1; "duration clamping")]
    #[test_case(1, 1; "mininal duration")]
    #[test_case(10, 10; "larger duration")]
    fn test_new(duration: u64, expected: u64) {
        let timer = TickTimer::new(Duration::from_millis(duration));

        assert_eq!(timer.duration, Duration::from_millis(expected));
        assert_eq!(timer.elapsed_time, Duration::ZERO);
    }

    #[test_case(Duration::from_millis(0), 0; "delta_0")]
    #[test_case(Duration::from_millis(1), 0; "delta_1")]
    #[test_case(Duration::from_millis(2), 1; "delta_2")]
    #[test_case(Duration::from_millis(5), 2; "delta_5")]
    fn test_tick_count(delta: Duration, tick_count: usize) {
        let mut timer = TickTimer::new(Duration::from_millis(2));

        assert_eq!(timer.tick_count(delta), tick_count);
    }

    #[test]
    fn test_reset() {
        let mut timer = TickTimer {
            duration: Duration::ZERO,
            elapsed_time: Duration::from_millis(100),
        };
        timer.reset();

        assert_eq!(timer.elapsed_time, Duration::ZERO);
    }
}
