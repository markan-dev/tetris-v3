use super::Timer;

pub struct TimerImpl<const INITIAL: u64, const MIN: u64> {
    tick_duration: u64,
    time_elapsed: u64,
}

impl<const INITIAL: u64, const MIN: u64> TimerImpl<INITIAL, MIN> {
    pub fn new() -> Self {
        Self {
            tick_duration: INITIAL,
            time_elapsed: 0,
        }
    }
}

impl<const INITIAL: u64, const MIN: u64> Timer for TimerImpl<INITIAL, MIN> {
    fn update(&mut self, delta_time: u64) -> bool {
        self.time_elapsed += delta_time;
        if self.time_elapsed >= self.tick_duration {
            self.tick_duration -= self.time_elapsed;
            true
        } else {
            false
        }
    }

    fn decrement_tick_duration(&mut self, by: u64) {
        if (by + MIN < self.tick_duration) {
            self.tick_duration -= by;
        } else {
            self.tick_duration = MIN;
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    use pretty_assertions::assert_eq;
    use test_case::test_case;

    #[test]
    fn test_update() {
        let mut timer = TimerImpl::<10, 2>::new();

        assert_eq!(timer.update(0), false);
        assert_eq!(timer.update(3), false);
        assert_eq!(timer.update(6), false);
        assert_eq!(timer.update(1), true);
    }

    #[test_case(6, 4; "to more than min")]
    #[test_case(8, 2; "to min")]
    #[test_case(10, 2; "to less than min")]
    fn test_decrement_tick_duration(by: u64, expected_tick_duration: u64) {
        let mut timer = TimerImpl::<10, 2>::new();

        timer.decrement_tick_duration(by);
        assert_eq!(timer.tick_duration, expected_tick_duration);
    }
}
