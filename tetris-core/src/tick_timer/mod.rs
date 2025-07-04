use core::time::Duration;

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct TickTimer {
    pub duration: Duration,
    pub elapsed_time: Duration,
}

impl TickTimer {
    #[must_use]
    pub const fn new(duration: Duration) -> Self {
        Self {
            duration,
            elapsed_time: Duration::ZERO,
        }
    }

    pub fn tick_count(&mut self, delta: Duration) -> u64 {
        if self.duration == Duration::ZERO {
            return 1;
        }
        self.elapsed_time += delta;
        let mut tick_count = 0;
        if delta > Duration::ZERO {
            while self.elapsed_time >= self.duration {
                tick_count += 1;
                self.elapsed_time -= self.duration;
            }
        }
        tick_count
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

    #[test_case(Duration::from_millis(1), 0; "tick_count_0")]
    #[test_case(Duration::from_millis(2), 1; "tick_count_1")]
    #[test_case(Duration::from_millis(5), 2; "tick_count_2")]
    fn test_tick_count(delta: Duration, tick_count: u64) {
        let mut timer = TickTimer::new(Duration::from_millis(2));

        assert_eq!(timer.tick_count(delta), tick_count);
    }

    #[test]
    fn test_tick_count_zero_duration() {
        let mut timer = TickTimer::new(Duration::ZERO);

        assert_eq!(timer.tick_count(Duration::from_millis(0)), 1);
        assert_eq!(timer.tick_count(Duration::from_millis(100)), 1);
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
