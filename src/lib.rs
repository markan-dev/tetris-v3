#![feature(trait_alias)]
#![deny(clippy::all, clippy::correctness)]
#![warn(
    clippy::suspicious,
    clippy::style,
    clippy::complexity,
    clippy::perf,
    clippy::nursery,
    clippy::cargo,
    clippy::pedantic
)]
#![allow(clippy::missing_panics_doc)]
#![allow(clippy::missing_errors_doc)]

pub mod config;
pub mod core;
pub mod input;
pub mod prelude;
pub mod ui;

#[cfg(test)]
pub mod test;
pub use rand::thread_rng as default_rng;
