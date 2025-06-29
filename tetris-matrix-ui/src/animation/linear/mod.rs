mod config;

use core::time::Duration;

pub use config::*;
use tetris_core::arrayvec::ArrayVec;
use tetris_core::{TickTimer, Vec2I};

use crate::animation::Animation;

pub struct LinearAnimation<'a, const N: usize> {
    config: &'a LinearAnimationConfig,
    timer: TickTimer,
    cur: usize,
    end: usize,
    active: bool,
}

impl<'a, const N: usize> LinearAnimation<'a, N> {
    #[must_use]
    pub const fn new(config: &'a LinearAnimationConfig) -> Self {
        Self {
            config,
            timer: TickTimer::new(config.frame_duration),
            cur: 0,
            end: 0,
            active: false,
        }
    }

    pub const fn start(&mut self, from: usize, to: usize) {
        if !self.active {
            self.cur = from;
        }
        self.end = to;
        self.active = true;
    }
}

impl<const N: usize> Animation<N> for LinearAnimation<'_, N> {
    fn frame_positions(&mut self, delta: Duration) -> ArrayVec<Vec2I, N> {
        let mut positions = ArrayVec::new();
        if !self.active {
            return positions;
        }
        for _ in 0..self.timer.tick_count(delta) {
            let axis_offset = self.cur as i16 * self.config.direction.i16();
            let offset = self.config.axis.vec2i(axis_offset);
            let position = self.config.initial_position + offset;
            positions.push(position);
            if self.cur == self.end {
                self.active = false;
                self.timer.reset();
                break;
            }
            self.cur = (self.cur as i16 + 1) as usize % N;
        }
        positions
    }

    fn active(&self) -> bool {
        self.active
    }
}
