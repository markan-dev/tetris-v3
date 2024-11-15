use std::hash::Hash;

pub(crate) use r#impl::*;

mod r#impl;

pub trait InputReader<T>
where
    T: Hash + Eq + Copy,
{
    fn get_char(&mut self) -> Option<T>;
}
