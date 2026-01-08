#![cfg_attr(not(test), no_std)]

mod app;
mod cow;
mod macros;

pub use app::*;
pub use cow::*;

pub mod constants;
pub mod event_emitter;
pub mod game;
pub mod math;
pub mod test;
pub mod time;
pub mod utils;

#[cfg(any(feature = "ui", test))]
pub mod ui;

pub extern crate arrayvec;
pub extern crate enumset;
