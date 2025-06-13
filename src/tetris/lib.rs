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
#![allow(
    clippy::missing_panics_doc,
    clippy::missing_errors_doc,
    clippy::cast_sign_loss,
    clippy::cast_possible_wrap,
    clippy::cast_possible_truncation
)]
// #![no_std]
extern crate std;

pub mod core;
pub mod input;
pub mod prelude;
pub mod ui;

#[cfg(test)]
mod test;
