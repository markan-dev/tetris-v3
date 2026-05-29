#![cfg_attr(not(test), no_std)]
#![feature(const_trait_impl, const_ops, derive_const)]

mod app;
mod block_bag;
mod block_queue;
mod board;
mod level_computer;
mod tick_duration_computer;

pub use app::*;
pub use block_bag::*;
pub use block_queue::*;
pub use board::*;
pub use level_computer::*;
pub use tick_duration_computer::*;

pub mod game;
pub mod score_computer;

#[cfg(feature = "matrix-ui")]
pub mod matrix_ui;

#[cfg(test)]
pub(crate) mod mocks;

pub use tetris_core as core;
pub extern crate crossterm;
