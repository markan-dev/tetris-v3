pub(crate) use console_impl::*;
pub(crate) use mock::*;

mod console_impl;
mod mock;

pub trait Ui {}
