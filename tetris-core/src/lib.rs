#![cfg_attr(not(test), no_std)]

mod app;
mod cow;

pub use app::*;
pub use cow::*;

pub mod constants;
pub mod event_emitter;
pub mod features;
pub mod game;
pub mod math;
pub mod test;
pub mod time;
pub mod ui;
pub mod utils;

pub extern crate arrayvec;
pub extern crate enumset;
