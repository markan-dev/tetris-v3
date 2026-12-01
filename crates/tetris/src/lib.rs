#![no_std]
#![feature(
    const_cmp,
    const_clone,
    const_convert,
    const_index,
    const_ops,
    const_trait_impl
)]

pub use tetris_core as core;

mod block_bag;
mod block_queue;
mod board;
mod delta_timer;
mod level_computer;
mod macros;
mod matrix_keyboard;
mod tick_duration_computer;
mod tick_timer;

pub use block_bag::*;
pub use block_queue::*;
pub use board::*;
pub use delta_timer::*;
pub use level_computer::*;
pub use matrix_keyboard::*;
pub use tick_duration_computer::*;
pub use tick_timer::*;

pub mod bitmap;
pub mod config;
pub mod game;
pub mod matrix_ui;
pub mod score_computer;
pub mod widget;

#[cfg(test)]
pub mod mocks;
