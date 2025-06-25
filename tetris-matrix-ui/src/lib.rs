#![no_std]

mod buffer;
mod cache;
mod constants;
mod matrix_display;
mod options;
mod rectangle;

pub use buffer::*;
pub use cache::*;
pub use matrix_display::*;
pub use options::*;
pub use rectangle::*;

pub mod bitmap;
pub mod config;
pub mod r#impl;

#[cfg(any(feature = "console", test))]
extern crate std;

pub extern crate phf;

#[cfg(feature = "console")]
pub extern crate crossterm;
