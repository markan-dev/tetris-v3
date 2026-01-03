#![cfg_attr(not(test), no_std)]

mod matrix_display;
mod matrix_ui;

pub use matrix_display::*;
pub use matrix_ui::*;

pub mod widget;

pub extern crate crossterm;

#[cfg(test)]
extern crate std;
