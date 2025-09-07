#![no_std]

mod matrix_display;
mod stateful_widget;
mod widget;

pub use matrix_display::*;
pub use stateful_widget::*;
pub use widget::*;

pub mod r#impl;
pub extern crate crossterm;

#[cfg(test)]
extern crate std;
