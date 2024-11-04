mod r#impl;
mod mock;

pub(crate) use mock::*;
pub(crate) use r#impl::*;

pub trait Bag<T> {
    fn next(&mut self) -> T;
}
