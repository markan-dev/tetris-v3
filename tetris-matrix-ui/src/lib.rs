#![no_std]

mod matrix_display;
mod ui;

pub use matrix_display::*;
pub use ui::*;

pub extern crate crossterm;

#[cfg(test)]
extern crate std;
