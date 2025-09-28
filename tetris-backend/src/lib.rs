#![cfg_attr(not(test), no_std)]

pub mod game;
pub mod r#impl;
pub mod score_computer;

pub use tetris_core as core;
