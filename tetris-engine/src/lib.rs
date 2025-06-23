#![no_std]

mod blocks_bag;
mod board;
mod game_controller;
mod score_computer;
mod tick_timer;
mod vec2i;
mod vec2u;

pub use blocks_bag::*;
pub use board::*;
pub use game_controller::*;
pub use score_computer::*;
pub use tick_timer::*;
pub use vec2i::*;
pub use vec2u::*;

pub mod block;
pub mod constants;
pub mod game;
pub mod r#impl;
pub mod prelude;
pub mod ui;
pub mod utils;

#[cfg(test)]
extern crate std;

#[cfg(test)]
mod test;
