mod action;
mod console_impl;
mod mock;

pub(crate) use action::*;
pub(crate) use console_impl::*;
pub(crate) use mock::*;

pub trait Controller {}
