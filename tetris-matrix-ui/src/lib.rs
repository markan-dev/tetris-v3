#![cfg_attr(not(test), no_std)]
#![feature(const_trait_impl, const_ops, derive_const)]

mod matrix_display;
mod matrix_ui;

pub use matrix_display::*;
pub use matrix_ui::*;

pub mod widgets;

pub extern crate crossterm;

#[cfg(test)]
extern crate std;
