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
#![allow(clippy::missing_panics_doc, clippy::missing_errors_doc)]
#![feature(associated_type_defaults)]

pub mod constants;
pub mod core;
pub mod input;
pub mod prelude;
pub mod ui;

#[cfg(test)]
pub mod test;
