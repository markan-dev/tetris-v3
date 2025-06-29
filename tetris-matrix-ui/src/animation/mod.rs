mod state;

pub use config::*;
pub use state::*;

pub mod config;
pub mod linear;

use core::time::Duration;

use tetris_core::Vec2I;
use tetris_core::arrayvec::ArrayVec;

pub trait Animation<const N: usize> {
    fn frame_positions(&mut self, delta: Duration) -> ArrayVec<Vec2I, N>;
    fn active(&self) -> bool;
}
