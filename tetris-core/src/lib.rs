#![cfg_attr(not(test), no_std)]
#![feature(
    const_clone,
    const_cmp,
    derive_const,
    const_ops,
    const_trait_impl,
    const_convert
)]

mod board;
mod cow;
mod macros;
mod translate;

pub use board::*;
pub use cow::*;
pub use translate::*;

pub mod block;
pub mod computers;
pub mod constants;
pub mod event_emitter;
pub mod game;
pub mod math;
pub mod time;

#[cfg(feature = "ui")]
pub mod ui;

pub extern crate arrayvec;
pub extern crate enumset;
