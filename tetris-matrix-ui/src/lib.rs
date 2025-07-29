#![no_std]

mod matrix_display;
mod stateful_widget;
mod ui;
mod widget;

pub use matrix_display::*;
pub use stateful_widget::*;
pub use ui::*;
pub use widget::*;

pub extern crate crossterm;

#[cfg(test)]
extern crate std;
