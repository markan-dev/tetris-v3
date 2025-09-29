#![cfg_attr(not(test), no_std)]

mod matrix_display;

pub use matrix_display::*;

pub mod r#impl;
pub mod stateful_widget;
pub mod ui;
pub mod widget;

pub extern crate crossterm;

#[cfg(test)]
extern crate std;
