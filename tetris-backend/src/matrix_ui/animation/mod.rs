use core::time::Duration;

use tetris_core::time::Timer;

pub struct Animation {
    frame_count: usize,
    frame_index: Option<usize>,
    timer: Timer,
}

impl Animation {
    #[must_use]
    pub const fn new(frame_count: usize, duration: Duration) -> Self {
        Self {
            frame_count,
            frame_index: None,
            timer: Timer::new(duration / frame_count as u32),
        }
    }

    pub const fn restart(&mut self) {
        self.timer.reset();
        self.frame_index = Some(0);
    }

    pub fn frame_index(&mut self, delta: Duration) -> Option<usize> {
        if let Some(mut index) = self.frame_index {
            if self.timer.timeout(delta) {
                index += 1;
            }
            if index >= self.frame_count {
                self.frame_index = None;
            } else {
                self.frame_index = Some(index);
            }
        }
        self.frame_index
    }
}
