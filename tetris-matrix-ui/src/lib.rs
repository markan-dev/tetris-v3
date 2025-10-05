#![cfg_attr(not(test), no_std)]

mod matrix_display;
mod ui;

pub use matrix_display::*;
pub use ui::*;

pub mod widget;

pub extern crate crossterm;

#[cfg(test)]
extern crate std;
