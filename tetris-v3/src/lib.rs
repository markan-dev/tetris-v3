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
mod game;
mod input_event;
mod input_source;
mod macros;
mod time;
mod timer;

pub use board::*;
pub use game::*;
pub use input_event::*;
pub use input_source::*;
pub use time::*;
pub use timer::*;

pub mod block;
pub mod computer;
pub mod math;
pub mod ui;

#[cfg(feature = "matrix-ui")]
pub mod matrix_ui;

#[cfg(feature = "backend")]
pub mod backend;

pub extern crate arrayvec;
