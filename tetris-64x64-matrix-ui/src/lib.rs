#![no_std]

mod animation;
mod cache;
mod matrix_display;
mod options;
mod ui;

pub use animation::*;
pub use cache::*;
pub use matrix_display::*;
pub use options::*;
pub use ui::*;

pub mod config;
pub mod constants;
pub mod state;

pub extern crate crossterm;

#[cfg(test)]
extern crate std;
