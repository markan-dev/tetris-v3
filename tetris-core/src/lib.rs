#![no_std]

mod axis;
mod board;
mod const_map;
mod direction;
mod score_computer;
mod tick_timer;
mod vec2i;
mod vec2u;

pub use axis::*;
pub use board::*;
pub use const_map::*;
pub use direction::*;
pub use score_computer::*;
pub use tick_timer::*;
pub use vec2i::*;
pub use vec2u::*;

pub mod block;
pub mod constants;
pub mod game;
pub mod ui;
pub mod utils;

pub extern crate arrayvec;
pub extern crate const_for;
pub extern crate nostd_cow;

#[cfg(test)]
extern crate std;
