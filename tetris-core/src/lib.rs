#![cfg_attr(not(test), no_std)]

mod cow;

pub use cow::*;

pub mod app;
pub mod constants;
pub mod features;
pub mod math;
pub mod test;
pub mod time;
pub mod utils;

pub extern crate arrayvec;
pub extern crate enumset;
