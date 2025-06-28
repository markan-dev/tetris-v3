mod config;
mod frames;
mod state;

use core::time::Duration;

pub use config::*;
pub use frames::*;
pub use state::*;
use tetris_core::arrayvec::ArrayVec;

pub mod linear;

pub trait Animation<const N: usize> {
    fn frame_positions(&mut self, delta: Duration) -> ArrayVec<usize, N>;
    fn active(&self) -> bool;
}
