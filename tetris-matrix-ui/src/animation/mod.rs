mod config;

use core::time::Duration;

pub use config::*;

pub mod state;

use tetris_core::TickTimer;
use tetris_core::arrayvec::ArrayVec;

pub struct LinearAnimation<const N: usize> {
    timer: TickTimer,
    cur: usize,
    end: usize,
    active: bool,
}

impl<const N: usize> LinearAnimation<N> {
    #[must_use]
    pub const fn new(config: &LinearAnimationConfig) -> Self {
        Self {
            timer: TickTimer::new(config.frame_duration),
            cur: 0,
            end: 0,
            active: false,
        }
    }

    pub const fn start(&mut self, from: usize, to: usize) {
        let from = if self.active { self.cur } else { from };
        self.start_new(from, to);
    }

    pub const fn start_new(&mut self, from: usize, to: usize) {
        self.cur = from;
        self.end = to;
        self.active = true;
        self.timer.reset();
    }

    pub fn frame_indices(&mut self, delta: Duration) -> ArrayVec<usize, N> {
        let mut positions = ArrayVec::new();
        if !self.active {
            return positions;
        }
        for _ in 0..self.timer.tick_count(delta) {
            positions.push(self.cur);
            if self.cur == self.end {
                self.active = false;
                break;
            }
            self.cur = (self.cur as i16 + 1) as usize % N;
        }
        positions
    }

    #[must_use]
    pub const fn active(&self) -> bool {
        self.active
    }
}
