mod config;

use core::time::Duration;

pub use config::*;
use tetris_core::TickTimer;
use tetris_core::arrayvec::ArrayVec;

use crate::animation::Animation;

pub struct LinearAnimation<'a, const N: usize> {
    config: &'a LinearAnimationConfig,
    timer: TickTimer,
    cur: usize,
    end: usize,
}

impl<'a, const N: usize> LinearAnimation<'a, N> {
    #[must_use]
    pub const fn new(config: &'a LinearAnimationConfig) -> Self {
        Self {
            config,
            timer: TickTimer::new(config.frame_duration),
            cur: 0,
            end: 0,
        }
    }

    pub const fn start(&mut self, start: usize, end: usize) {
        self.cur = start;
        self.end = end;
    }
}

impl<const N: usize> Animation<N> for LinearAnimation<'_, N> {
    fn frame_positions(&mut self, delta: Duration) -> ArrayVec<usize, N> {
        let mut positions = ArrayVec::new();
        if self.active() {
            let frame_count = self.timer.tick_count(delta);
            for _ in 0..frame_count {
                positions.push(self.cur);
                self.cur = ((self.cur + self.config.max) as i16
                    + self.config.step) as usize
                    % self.config.max;
                if self.cur == self.end {
                    self.timer.reset();
                    break;
                }
            }
        }
        positions
    }

    fn active(&self) -> bool {
        self.cur != self.end
    }
}
