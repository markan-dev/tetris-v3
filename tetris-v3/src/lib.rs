#![cfg_attr(not(test), no_std)]
#![feature(
    const_cmp,
    const_clone,
    const_convert,
    const_destruct,
    const_index,
    const_ops,
    const_trait_impl,
    derive_const
)]

mod board;
mod cow;
mod game;
mod macros;

pub use board::*;
pub use cow::*;
pub use game::*;

pub mod block;
pub mod computers;
pub mod constants;
pub mod event_emitter;
pub mod math;
pub mod time;
pub mod ui;

#[cfg(feature = "matrix-ui")]
pub mod matrix_ui;

#[cfg(feature = "backend")]
pub mod backend;

pub extern crate arrayvec;
