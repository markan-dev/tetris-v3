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

pub mod core;
mod macros;

#[cfg(feature = "matrix-ui")]
pub mod matrix_ui;

#[cfg(feature = "backend")]
pub mod backend;

pub extern crate arrayvec;
