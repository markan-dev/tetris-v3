use crate::tetris::Timer;

pub struct TimerMock {}

impl TimerMock {
    pub fn new() -> Self {
        Self {}
    }
}

impl Timer for TimerMock {
    fn update(&mut self) -> bool {
        unimplemented!()
    }

    fn reset(&mut self) {
        unimplemented!()
    }

    fn decrement_tick_duration(&mut self, by: std::time::Duration) {
        unimplemented!()
    }
}
