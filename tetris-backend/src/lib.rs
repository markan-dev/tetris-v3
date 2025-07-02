#![no_std]

pub mod constants;
pub mod game;
pub mod r#impl;
pub mod score_computer;

pub use tetris_core as core;

#[cfg(test)]
extern crate std;

#[cfg(test)]
mod test;
