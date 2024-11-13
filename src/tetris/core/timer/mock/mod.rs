use super::Timer;

pub struct TimerMock<const INIT: u64> {
    tick_on_update: bool,
    duration: u64,
}

impl<const INIT: u64> TimerMock<INIT> {
    pub fn new() -> Self {
        Self {
            tick_on_update: false,
            duration: INIT,
        }
    }

    pub fn tick_on_next_update(&mut self) {
        self.tick_on_update = true
    }
}

impl<const INIT: u64> Timer for TimerMock<INIT> {
    fn update(&mut self, delta_time: u64) -> bool {
        let tick = self.tick_on_update;
        self.tick_on_update = false;
        tick
    }

    fn decrement_tick_duration(&mut self, by: u64) {
        self.duration -= by;
    }
}
