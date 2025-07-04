#![no_std]

mod board;
mod range_for;
mod rect_i;
mod rect_u;
mod score_computer;
mod tick_timer;
mod vec2_i;
mod vec2_u;

pub use board::*;
pub use rect_i::*;
pub use rect_u::*;
pub use score_computer::*;
pub use tick_timer::*;
pub use vec2_i::*;
pub use vec2_u::*;

pub mod block;
pub mod constants;
pub mod features;
pub mod game;
pub mod ui;
pub mod utils;

pub extern crate arrayvec;
pub extern crate nostd_cow;

#[cfg(test)]
extern crate std;
