#![no_std]

pub mod game;
pub mod r#impl;
pub mod score_computer;
pub use tetris_core as core;
pub mod constants;

#[cfg(test)]
extern crate std;

#[cfg(test)]
mod test;
