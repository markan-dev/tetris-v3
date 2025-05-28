use crate::core::game::components::timer::Timer;

pub struct TimerMock {
    tick_every: u32,
    count: u32,
}

impl TimerMock {
    #[must_use]
    pub const fn new(tick_every: u32) -> Self {
        Self {
            tick_every,
            count: 0,
        }
    }
}

impl Timer for TimerMock {
    fn update(&mut self) -> bool {
        self.count = (self.count + 1) % self.tick_every;
        self.count == 0
    }

    fn reset(&mut self) {}

    fn set_tick_duration(&mut self, _level: u32) {}
}
