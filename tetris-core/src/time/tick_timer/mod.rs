use core::time::Duration;

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct TickTimer {
    duration: Duration,
    elapsed_time: Duration,
}

impl TickTimer {
    #[must_use]
    pub const fn new(duration: Duration) -> Self {
        Self {
            duration: match duration {
                Duration::ZERO => Duration::from_millis(1),
                duration => duration,
            },
            elapsed_time: Duration::ZERO,
        }
    }

    pub const fn update(&mut self, delta: Duration) {
        while self.elapsed_time.as_millis() >= self.duration.as_millis() {
            self.elapsed_time -= self.duration;
        }
        self.elapsed_time += delta;
    }

    pub const fn set_duration(&mut self, duration: Duration) {
        self.duration = match duration {
            Duration::ZERO => Duration::from_millis(1),
            duration => duration,
        };
    }

    #[must_use]
    pub const fn tick_count(&self) -> u32 {
        (self.elapsed_time.as_millis() / self.duration.as_millis()) as u32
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

    #[test]
    fn test_new() {
        let timer = TickTimer::new(Duration::from_millis(1));
        let expected = TickTimer {
            duration: Duration::from_millis(1),
            elapsed_time: Duration::ZERO,
        };

        assert_eq!(timer, expected);
    }

    #[test_case(Duration::from_millis(0), 0; "delta_0")]
    #[test_case(Duration::from_millis(1), 0; "delta_1")]
    #[test_case(Duration::from_millis(2), 1; "delta_2")]
    #[test_case(Duration::from_millis(5), 2; "delta_5")]
    fn test_tick_count(delta: Duration, tick_count: u32) {
        let mut timer = TickTimer::new(Duration::from_millis(2));
        timer.update(delta);

        assert_eq!(timer.tick_count(), tick_count);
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
