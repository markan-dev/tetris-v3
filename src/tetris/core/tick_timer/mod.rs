use std::time::Duration;

#[derive(Debug, PartialEq, Eq)]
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

    pub fn tick_count(&mut self, delta: Duration) -> u32 {
        if self.duration == Duration::ZERO {
            return 1;
        }
        self.elapsed_time += delta;
        let mut tick_count = 0;
        while self.elapsed_time > self.duration {
            tick_count += 1;
            self.elapsed_time -= self.duration;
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

    use super::*;

    #[test]
    fn test_new() {
        panic!()
    }

    #[test]
    fn test_tick() {
        panic!()
    }

    #[test]
    fn test_reset() {
        panic!()
    }
}
