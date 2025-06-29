use core::time::Duration;

use tetris_core::{Axis, Direction, Vec2I};

pub struct LinearAnimationConfig {
    pub frame_duration: Duration,
    pub initial_position: Vec2I,
    pub axis: Axis,
    pub direction: Direction,
}
