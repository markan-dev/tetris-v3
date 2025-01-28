mod r#impl;

use std::hash::Hash;

pub use r#impl::*;

pub trait InputReader<T>
where
    T: Hash + Eq + Copy,
{
    fn get_char(&mut self) -> Option<T>;
}
